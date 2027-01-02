//! Summaries belong to an opened collection, never to an allocation address.
//! Editing or replacing the collection invalidates both the summary and any
//! search memo keyed by its revision, even if length and song IDs are unchanged.
use crate::model::Track;
use std::sync::{OnceLock, atomic::{AtomicU64, Ordering}};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Summary {
    pub revision: u64,
    pub seconds: u64,
    pub longest: Option<u32>,
    pub explicit: usize,
    pub plays: bool,
}

#[derive(Default)]
pub(super) struct Metrics(OnceLock<Summary>);

impl Metrics {
    pub fn invalidate(&mut self) {
        self.0.take();
    }

    pub fn get(&self, tracks: &[Track]) -> Summary {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        *self.0.get_or_init(|| {
            let mut stats = Summary { revision: NEXT.fetch_add(1, Ordering::Relaxed), ..Default::default() };
            for track in tracks {
                stats.seconds += u64::from(track.duration.unwrap_or_default());
                stats.longest = stats.longest.max(track.duration);
                stats.plays |= track.plays.is_some();
                stats.explicit += usize::from(track.explicit);
            }
            stats
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summaries_survive_scroll_but_not_edits_or_reloads() {
        let mut cache = Metrics::default();
        let mut tracks = vec![Track::default(); 10_000];
        tracks[1].duration = Some(60);
        tracks[2].duration = Some(36_001);
        tracks[3].explicit = true;
        tracks[4].plays = Some(0);
        let first = cache.get(&tracks);
        assert_eq!(first.seconds, 36_061);
        assert_eq!(first.longest, Some(36_001));
        assert!(first.plays);
        assert_eq!(first.explicit, 1);
        for _ in 0..1_000 { assert_eq!(cache.get(&tracks), first); }
        tracks[1].title = "New name".into();
        cache.invalidate();
        let edited = cache.get(&tracks);
        assert_ne!(edited.revision, first.revision);
        let reloaded = Metrics::default().get(&tracks);
        assert_ne!(reloaded.revision, edited.revision);
        cache.invalidate();
        tracks.truncate(2);
        assert_eq!(cache.get(&tracks).seconds, 60);
        assert_eq!(cache.get(&tracks).explicit, 0);
        assert!(!cache.get(&tracks).plays);
    }

    #[test]
    fn unknown_durations_are_distinct_from_zero() {
        let mut cache = Metrics::default();
        assert_eq!(cache.get(&[]).longest, None);
        cache.invalidate();
        let mut tracks = vec![Track::default()];
        assert_eq!(cache.get(&tracks).longest, None);
        tracks[0].duration = Some(0);
        cache.invalidate();
        assert_eq!(cache.get(&tracks).longest, Some(0));
    }
}
