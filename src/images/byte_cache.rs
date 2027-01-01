//! Image downloads and memory accounting. A request ticket prevents a forgotten
//! task from replacing a newer request for the same URL.
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

pub(super) enum Entry {
    Pending(u64),
    Ready(Arc<[u8]>, Option<String>),
    Failed(String, Instant),
}

#[derive(Default)]
pub(super) struct ByteCache {
    entries: HashMap<String, Entry>,
    next: u64,
    pending: usize,
    // Failed downloads contain no image bytes and were invisible to the byte budget.
    failures: std::collections::VecDeque<String>,
    bytes: usize,
}

impl ByteCache {
    pub(super) fn get(&self, uri: &str) -> Option<&Entry> {
        self.entries.get(uri)
    }

    pub(super) fn byte_size(&self) -> usize { self.bytes }

    pub(super) fn has_pending(&self) -> bool { self.pending != 0 }

    // A completed ticket wakes the UI. Only still-visible rows will ask again.
    // Reserve a few slots for local covers even when every network slot is busy.
    pub(super) fn has_room(&self, local: bool) -> bool {
        self.pending < if local { 48 } else { 40 }
    }

    pub(super) fn begin(&mut self, uri: &str) -> u64 {
        self.next = self.next.wrapping_add(1);
        self.forget(uri);
        self.entries.insert(uri.to_owned(), Entry::Pending(self.next));
        self.pending += 1;
        self.next
    }

    pub(super) fn wanted(&self, uri: &str, ticket: u64) -> bool {
        matches!(self.get(uri), Some(Entry::Pending(id)) if *id == ticket)
    }

    pub(super) fn finish(&mut self, uri: &str, ticket: u64, entry: Entry, budget: usize) -> bool {
        let Some(slot) = self.entries.get_mut(uri) else { return false };
        if !matches!(slot, Entry::Pending(id) if *id == ticket) {
            return false;
        }
        self.pending -= 1;
        if let Entry::Ready(b, _) = &entry {
            self.bytes += b.len();
        }
        let failed = matches!(entry, Entry::Failed(..));
        *slot = entry;
        if failed {
            if self.failures.len() == 256 && let Some(oldest) = self.failures.pop_front() {
                self.entries.remove(&oldest);
            }
            self.failures.push_back(uri.to_owned());
        }
        if self.bytes > budget {
            // Keep the latest image until it can be uploaded as a texture.
            self.entries.retain(|key, entry| {
                if self.bytes > budget && key != uri && let Entry::Ready(bytes, _) = entry {
                    self.bytes -= bytes.len();
                    return false;
                }
                true
            });
        }
        true
    }

    pub(super) fn forget(&mut self, uri: &str) {
        match self.entries.remove(uri) {
            Some(Entry::Pending(_)) => self.pending -= 1,
            Some(Entry::Ready(bytes, _)) => self.bytes -= bytes.len(),
            Some(Entry::Failed(..)) => self.failures.retain(|name| name != uri),
            None => {}
        }
    }

    pub(super) fn clear(&mut self) {
        self.entries.clear();
        self.failures.clear();
        self.pending = 0;
        self.bytes = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(n: usize) -> Entry { Entry::Ready(vec![0; n].into(), None) }

    #[test]
    fn pending_and_bytes_follow_eviction_failure_and_forget() {
        let mut cache = ByteCache::default();
        let first = cache.begin("first");
        let next = cache.begin("next");
        let missing = cache.begin("missing");
        assert!(cache.finish("first", first, picture(5), 8));
        assert!(cache.finish("next", next, picture(6), 8));
        assert!(cache.get("first").is_none());
        assert_eq!(cache.byte_size(), 6);
        assert!(cache.has_pending());
        assert!(cache.finish("missing", missing, Entry::Failed(String::new(), Instant::now()), 8));
        assert!(!cache.has_pending());
        cache.forget("next");
        cache.forget("next");
        assert_eq!(cache.byte_size(), 0);
        let retry = cache.begin("missing");
        assert!(cache.finish("missing", retry, picture(12), 8));
        assert_eq!(cache.byte_size(), 12);
        cache.clear();
        assert_eq!(cache.byte_size(), 0);
    }

    #[test]
    fn slow_scroll_and_repeated_failures_remain_bounded() {
        let mut cache = ByteCache::default();
        for i in 0..10_000 {
            if cache.has_room(false) { cache.begin(&i.to_string()); }
        }
        assert_eq!(cache.pending, 40);
        for i in 0..100 {
            if cache.has_room(true) { cache.begin(&format!("local{i}")); }
        }
        assert_eq!(cache.pending, 48);
        cache.clear();
        for i in 0..10_000 {
            let uri = i.to_string();
            let ticket = cache.begin(&uri);
            assert!(cache.finish(&uri, ticket, Entry::Failed("offline".into(), Instant::now()), 32));
            assert!(cache.entries.len() <= 256);
        }
        let retry = cache.begin("9744");
        assert!(cache.finish("9744", retry, picture(4), 32));
        for name in ["new", "another"] {
            let ticket = cache.begin(name);
            assert!(cache.finish(name, ticket, Entry::Failed(String::new(), Instant::now()), 32));
        }
        assert!(matches!(cache.get("9744"), Some(Entry::Ready(..))));
        assert_eq!(cache.byte_size(), 4);
        assert!(!cache.has_pending());
        cache.clear();
        assert!(cache.failures.is_empty());
    }

    #[test]
    fn old_result_cannot_replace_a_new_request_or_trigger_a_repaint() {
        let mut cache = ByteCache::default();
        let first = cache.begin("same");
        cache.clear();
        let second = cache.begin("same");
        assert!(!cache.finish("same", first, picture(1), 8));
        assert!(cache.wanted("same", second));
        assert!(cache.finish("same", second, picture(2), 8));
        assert!(!cache.finish("same", second, picture(4), 8));
        assert_eq!(cache.byte_size(), 2);
        let forgotten = cache.begin("forgotten");
        cache.forget("forgotten");
        assert!(!cache.finish("forgotten", forgotten, picture(1), 8));
        assert!(!cache.has_pending());
    }
}
