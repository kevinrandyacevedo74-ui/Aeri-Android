//! Only playback timers run without a window. AndroidAppWaker interrupts any
//! wait immediately for an audio event, network result or transport command.
use std::time::Duration;

pub fn wait(deadline: Option<Duration>, playing: bool, timed_segment: bool) -> Option<Duration> {
    let check = match (playing, timed_segment) {
        (true, true) => Some(Duration::from_millis(100)),
        (true, false) => Some(Duration::from_secs(5)),
        (false, _) => None,
    };
    deadline.into_iter().chain(check).min().map(|d| d.max(Duration::from_millis(1)))
}
