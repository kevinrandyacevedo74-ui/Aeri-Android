//! Run the real Aeri queue, shuffle and model tests without linking a window,
//! the OS sound driver or a network client. Minimal unrelated UI and jam types.
#![allow(dead_code)]
#[path = "../../../src/model.rs"]
mod model;
#[path = "../../../src/ui/list_metrics.rs"]
mod list_metrics;
#[path = "../../../src/android/load_control.rs"]
mod load_control;
mod stability;
#[path = "../../../src/android/song_search.rs"]
mod song_search;
#[path = "../../../src/ui/offline_store.rs"]
mod offline_store;
#[path = "../../../src/android/covers.rs"]
mod covers;
#[path = "../../../src/images/byte_cache.rs"]
mod byte_cache;
#[path = "../../../src/ui/queue.rs"]
mod queue;
#[path = "../../../src/ui/shuffle.rs"]
mod shuffle;
#[path = "../../../vendor/winit/src/platform/android_task.rs"]
mod android_task;
use shuffle::{shuffle, shuffle_to_play};
mod ui { pub(crate) use super::queue; }
mod widgets {
    #[derive(PartialEq)]
    pub enum RowPick { Only, Toggle, Range }
}
mod locale {
    pub struct Locale { pub hl: &'static str }
    pub const ENGLISH: Locale = Locale { hl: "en" };
}
mod jam {
    #[derive(Clone)]
    pub struct QueueEntry { pub id: String }
    impl QueueEntry {
        pub fn new(owner: String, _: Option<String>) -> Self { Self { id: owner } }
    }
}

#[test]
fn queue_steps_without_a_surface_then_resumes_in_place() {
    use std::{cell::RefCell, rc::Rc, collections::HashSet, sync::mpsc};
    use queue::{Queue, Repeat};
    let mut queue = Queue::new(Repeat::All);
    let songs = ["a","hidden","b","c"].map(|id| model::Track { id: id.into(), ..Default::default() });
    assert!(queue.replace(songs.to_vec(), 0, None));
    let hidden = HashSet::from(["hidden".to_owned()]);
    let queue = Rc::new(RefCell::new(queue));
    let owner = queue.clone();
    let (tx, rx) = mpsc::channel();
    android_task::set_poll_task(Some(Box::new(move |_| {
        let mut q = owner.borrow_mut();
        for event in rx.try_iter() {
            match event {
                "finish" | "next" => assert!(q.advance_past(&hidden)),
                "prev" => assert!(q.back_past(&hidden)),
                _ => panic!("unexpected command"),
            }
        }
        None
    })));
    for (action, expected) in [("next","b"),("prev","a"),("finish","b"),("finish","c"),("finish","a")] {
        tx.send(action).unwrap();
        assert_eq!(android_task::before_poll(true), Some(None));
        assert_eq!(queue.borrow().current().unwrap().id, expected);
    }
    android_task::before_poll(false);
    assert_eq!(queue.borrow().current().unwrap().id, "a");
    android_task::set_poll_task(None);
}

#[test]
fn saved_playlist_replays_every_occurrence_after_restart() {
    use queue::{Queue, Repeat};
    use offline_store::Snapshots;
    let scope = ("local".to_owned(), String::new());
    let json = serde_json::json!({"login":"local","channels":{"":{"p":{
        "title":"Test", "tracks":(["a", "b", "a", "c"].map(|id|
            model::Track {id:id.into(), ..Default::default()}))
    }}}});
    let saved: Snapshots = serde_json::from_value(json).unwrap();
    let rows = saved.for_scope(&scope).unwrap()["p"].tracks.clone();
    for start in [0, 2] {
        let mut list = Queue::new(Repeat::Off);
        assert!(list.replace(rows.clone(), start, None));
        for (i, expected) in rows[start..].iter().enumerate() {
            if i > 0 { assert!(list.advance()); }
            assert_eq!(&list.current().unwrap().id, &expected.id);
        }
        assert!(!list.advance());
    }
}

fn downloaded_library() -> (offline_store::Snapshots, (String, String)) {
    let scope = ("owner".to_owned(), "channel".to_owned());
    let mut store = offline_store::Snapshots {login: scope.0.clone(), ..Default::default()};
    for (id, rows) in [("p", ["x","y","x"]), ("q", ["x","z","x"])] {
        assert!(store.remember(&scope, id, offline_store::Playlist {
            title: id.into(), author: "Artist".into(), thumbs: vec![],
            tracks: rows.map(|id| model::Track {id:id.into(), ..Default::default()}).to_vec(),
        }));
    }
    (serde_json::from_slice(&serde_json::to_vec(&store).unwrap()).unwrap(), scope)
}

#[test]
fn normal_library_target_opens_at_selected_row_without_network() {
    let (store, scope) = downloaded_library();
    let ready = |tracks: &[model::Track]| tracks.iter().all(|t| t.id != "z");
    let cards = store.cards(&scope, &[], ready);
    assert_eq!(cards.len(), 1);
    let model::Target::Playlist(id) = &cards[0].target else { panic!("wrong target") };
    assert_eq!(id, "p");
    let rows = &store.available(&scope, id, ready).unwrap().tracks;
    let mut q = queue::Queue::new(queue::Repeat::Off);
    assert!(q.replace(rows.clone(), 1, None));
    assert_eq!(q.current().unwrap().id, "y");
    assert!(q.advance());
    assert_eq!(q.current().unwrap().id, "x");
    assert!(!q.advance());
    assert!(store.available(&scope, "q", ready).is_none());
}

#[test]
fn local_library_respects_sidebar_order_and_account_changes() {
    let (store, scope) = downloaded_library();
    let mut prior = store.cards(&scope, &[], |_| true);
    prior.reverse();
    prior.push(prior[0].clone());
    let cards = store.cards(&scope, &prior, |_| true);
    assert_eq!(cards.iter().map(|c| c.title.as_str()).collect::<Vec<_>>(), ["q","p"]);
    for other in [("owner".into(), "other".into()), ("other".into(), "channel".into())] {
        assert!(store.cards(&other, &prior, |_| true).is_empty());
        assert!(store.available(&other, "p", |_| true).is_none());
    }
    assert!(store.cards(&scope, &prior, |_| false).is_empty());
}

#[test]
fn artist_lines_preserve_all_credits_and_separators() {
    let mut song = model::Track::default();
    assert_eq!(song.artist_line(), "");
    for name in ["Ángel", "次", "", "Grupo 🎵"] {
        song.artists.push(model::Link { name: name.into(), id: None });
        assert_eq!(song.artist_line(), song.artists.iter().map(|a| a.name.as_str()).collect::<Vec<_>>().join(", "));
    }
}
