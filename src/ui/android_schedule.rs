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

/// Aim for a point of progress per tick on otherwise static pages. This is
/// only a repaint request; touches and animations can always wake us sooner.
pub fn progress_gap(width: f32, length: Option<Duration>, speed: f32) -> Duration {
    let Some(length) = length else { return Duration::from_millis(100) };
    let ms = length.as_secs_f32() * 1000.0 / (width.max(1.0) * speed.max(0.1));
    Duration::from_millis(ms.clamp(100.0, 250.0) as u64)
}
