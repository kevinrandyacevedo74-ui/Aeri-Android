// The audio player response already contains the H.264 variants. Keep at
// most two short-lived answers (current and preloaded song). Consume once
// so a refresh after a refused media URL always asks YouTube again.
use std::time::{Duration, Instant};
type Key = (String, String, u64, u32);

pub struct Answers<T>(Vec<(Key, Instant, T)>);

impl<T> Answers<T> {
    pub const fn new() -> Self { Self(Vec::new()) }

    pub fn offer(&mut self, key: Key, now: Instant, value: T) {
        self.0.retain(|(k, _, _)| *k != key);
        if self.0.len() == 2 { self.0.remove(0); }
        self.0.push((key, now, value));
    }

    pub fn take(&mut self, key: &Key, now: Instant) -> Option<T> {
        self.0.retain(|(_, t, _)| now.saturating_duration_since(*t) < Duration::from_secs(90));
        let i = self.0.iter().position(|(k, _, _)| k == key)?;
        Some(self.0.remove(i).2)
    }
}

#[test]
fn video_answers_are_single_use_bounded_and_network_specific() {
    let now = Instant::now();
    let key = |id: &str, route| (id.to_owned(), "visitor".to_owned(), route, 0);
    let mut cache = Answers::new();
    cache.offer(key("A", 1), now, 10);
    assert_eq!(cache.take(&key("A", 2), now), None);
    assert_eq!(cache.take(&key("A", 1), now), Some(10));
    assert_eq!(cache.take(&key("A", 1), now), None);
    for name in ["A", "B", "C"] { cache.offer(key(name, 1), now, 20); }
    assert_eq!(cache.take(&key("A", 1), now), None);
    assert_eq!(cache.take(&key("B", 1), now + Duration::from_secs(90)), None);
}
