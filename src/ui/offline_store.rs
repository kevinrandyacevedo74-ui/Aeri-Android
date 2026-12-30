//! Ordered copies of downloaded playlists. Only the changed playlist allocates
//! a new track array. Background writes share the other arrays with the UI.
use std::{collections::BTreeMap, path::Path, sync::{Arc, Mutex, atomic::{AtomicU64, Ordering}}};
use serde::{Serialize, Deserialize};
use crate::model::{Card, Target, Thumb, Track};

const FILE: &str = "offline-playlists.json";

#[derive(Clone, Default, Serialize, Deserialize)]
pub(crate) struct Snapshots {
    pub(super) login: String,
    pub(super) channels: BTreeMap<String, BTreeMap<String, Arc<Playlist>>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub(super) struct Playlist {
    pub(super) title: String,
    /// Who made it, and its cover: shown offline too (the cover from the thumbnail cache).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub(super) author: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(super) thumbs: Vec<Thumb>,
    pub(super) tracks: Vec<Track>,
}

impl Snapshots {
    pub(super) fn load(dir: &Path, scope: Option<&(String, String)>) -> Self {
        let Some((login, _)) = scope else { return Self::default() };
        std::fs::read(dir.join(FILE)).ok()
            .and_then(|bytes| serde_json::from_slice::<Self>(&bytes).ok())
            .filter(|snapshots| &snapshots.login == login)
            .unwrap_or_else(|| Self { login: login.clone(), ..Self::default() })
    }

    /// Only a complete local copy can stand in for the regular playlist.
    /// Keep occurrences, including repeated tracks, in their original order.
    pub(super) fn available(&self, scope: &(String, String), id: &str,
        all_local: impl FnOnce(&[Track]) -> bool) -> Option<&Playlist> {
        let list = self.for_scope(scope)?.get(id)?;
        (!list.tracks.is_empty() && all_local(&list.tracks)).then_some(list)
    }

    /// Preserve the library's order and artwork when it is cached. A card
    /// created from a download uses the same target as the online card.
    pub(super) fn cards(&self, scope: &(String, String), previous: &[Card],
        all_local: impl Fn(&[Track]) -> bool) -> Vec<Card> {
        let Some(lists) = self.for_scope(scope) else { return Vec::new() };
        let mut remaining: BTreeMap<_, _> = lists.iter()
            .filter(|(_, list)| !list.tracks.is_empty() && all_local(&list.tracks))
            .collect();
        let mut cards = Vec::with_capacity(remaining.len());
        for card in previous {
            if let Target::Playlist(id) = &card.target && remaining.remove(id).is_some() {
                cards.push(card.clone());
            }
        }
        cards.extend(remaining.into_iter().map(|(id, list)| Card {
            title: list.title.clone(),
            subtitle: list.author.clone(),
            thumbs: if list.thumbs.is_empty() {
                list.tracks.iter().find(|t| !t.thumbs.is_empty()).map(|t| t.thumbs.clone()).unwrap_or_default()
            } else { list.thumbs.clone() },
            target: Target::Playlist(id.clone()),
            round: false, links: Vec::new(), album: None,
        }));
        cards
    }

    pub(super) fn remember(&mut self, scope: &(String, String), id: &str, playlist: Playlist) -> bool {
        if self.login != scope.0 || id.is_empty() || playlist.tracks.is_empty() {
            return false;
        }
        let lists = self.channels.entry(scope.1.clone()).or_default();
        if lists.get(id).is_some_and(|p| **p == playlist) {
            return false;
        }
        lists.insert(id.to_owned(), Arc::new(playlist));
        true
    }

    /// As with the Home cache, serialize and replace the whole file off the UI thread.
    /// A write started later always wins, including a sign-out clearing the file.
    pub(super) fn store(&self, dir: &Path) {
        static STARTED: AtomicU64 = AtomicU64::new(0);
        static WRITTEN: Mutex<u64> = Mutex::new(0);
        let path = dir.join(FILE);
        let copy = self.clone();
        let serial = STARTED.fetch_add(1, Ordering::Relaxed) + 1;
        std::thread::spawn(move || {
            let mut written = WRITTEN.lock().unwrap_or_else(|e| e.into_inner());
            if *written > serial || STARTED.load(Ordering::Relaxed) > serial {
                return;
            }
            *written = serial;
            if copy.channels.is_empty() {
                if let Err(e) = std::fs::remove_file(&path)
                    && e.kind() != std::io::ErrorKind::NotFound
                {
                    eprintln!("couldn't remove offline playlist snapshots: {e}");
                }
                return;
            }
            if let Err(e) = copy.write_to(&path) {
                eprintln!("couldn't save offline playlist snapshots: {e}");
            }
        });
    }

    fn write_to(&self, path: &Path) -> std::io::Result<()> {
        use std::io::{BufWriter, Write};
        let tmp = path.with_extension("json.tmp");
        let mut file = BufWriter::new(std::fs::File::create(&tmp)?);
        serde_json::to_writer(&mut file, self)?;
        file.flush()?;
        drop(file);
        std::fs::rename(tmp, path)
    }

    pub(super) fn for_scope(&self, scope: &(String, String)) -> Option<&BTreeMap<String, Arc<Playlist>>> {
        (self.login == scope.0).then(|| self.channels.get(&scope.1)).flatten()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn private_snapshots_are_scoped_to_the_sign_in_and_channel() {
        let snapshots = Snapshots {
            login: "login-1".into(),
            channels: BTreeMap::from([("channel-1".into(), BTreeMap::from([
                ("playlist-1".into(), Arc::new(Playlist { title: "Private".into(), author: String::new(), thumbs: Vec::new(), tracks: Vec::new() })),
            ]))]),
        };
        let bytes = serde_json::to_vec(&snapshots).unwrap();
        let snapshots: Snapshots = serde_json::from_slice(&bytes).unwrap();
        let scope = |login: &str, channel: &str| (login.to_owned(), channel.to_owned());
        assert!(snapshots.for_scope(&scope("login-1", "channel-1")).unwrap().contains_key("playlist-1"));
        assert!(snapshots.for_scope(&scope("login-2", "channel-1")).is_none());
        assert!(snapshots.for_scope(&scope("login-1", "channel-2")).is_none());
    }

    /// Snapshots saved before rows had an owner and a cover still load.
    #[test]
    fn older_snapshots_load_without_an_owner_or_a_cover() {
        let json = r#"{"login":"login-1","channels":{"channel-1":{"playlist-1":{"title":"Private","tracks":[]}}}}"#;
        let snapshots: Snapshots = serde_json::from_str(json).unwrap();
        let playlist = &snapshots.channels["channel-1"]["playlist-1"];
        assert_eq!(playlist.title, "Private");
        assert!(playlist.author.is_empty() && playlist.thumbs.is_empty());
    }

    #[test]
    fn downloaded_order_survives_restart_and_rejected_updates() {
        let dir = std::env::temp_dir().join(format!("aeri-offline-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let guest = ("local".to_owned(), String::new());
        let mut state = Snapshots {login: guest.0.clone(), ..Default::default()};
        let rows = ["x","y","x"].map(|id| Track { id:id.into(), title:format!("Test {id}"), ..Default::default() });
        let mut list = Playlist {title:"Test".into(), author:"A".into(), thumbs: vec![], tracks:rows.to_vec()};
        assert!(state.remember(&guest, "pl", list.clone()));
        assert!(!state.remember(&guest, "pl", list.clone()));
        assert!(!state.remember(&("other".into(),String::new()), "pl", list.clone()));
        list.tracks.clear();
        assert!(!state.remember(&guest, "pl", list));
        state.write_to(&dir.join(FILE)).unwrap();
        let loaded = Snapshots::load(&dir, Some(&guest));
        assert_eq!(loaded.for_scope(&guest).unwrap()["pl"].tracks, rows);
        assert!(Snapshots::load(&dir, Some(&("other".into(),String::new()))).channels.is_empty());
        std::fs::write(dir.join(FILE), b"{").unwrap();
        assert!(Snapshots::load(&dir, Some(&guest)).channels.is_empty());
        std::fs::remove_file(dir.join(FILE)).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
}
