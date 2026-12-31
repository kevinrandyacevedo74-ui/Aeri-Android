//! Lower four bits from Route.java, upper bits identify one connection.
/// Changing the saver preference alone does not invalidate sockets.
pub fn route(snapshot: u64) -> u64 { snapshot & !2 }
/// Only skip optional requests when no transport or validated route is
/// reported. Unvalidated Wi-Fi and cellular connections can still work.
pub fn disconnected(snapshot: u64) -> bool { snapshot & (1 | 4 | 8) == 0 }

/// Automatic repairs can wait for validated Wi-Fi without the saver.
pub fn repair_allowed(snapshot: u64) -> bool { snapshot & 15 == 12 }

#[test]
fn repairs_wait_for_validated_wifi_without_saver() {
    for route in 0..16 {
        assert_eq!(repair_allowed(0x70 | route), route == 12);
    }
}

#[test]
fn optional_work_preserves_wifi_cell_and_validated_vpn() {
    for epoch in [0, 1, 30] {
        for saver in [0, 2] {
            let state = (epoch << 4) | saver;
            assert!(disconnected(state));
            for route in [1, 4, 5, 8, 12] { assert!(!disconnected(state | route)); }
        }
    }
}
pub fn cellular(snapshot: u64) -> bool { snapshot & 1 != 0 }
pub fn audio_only(snapshot: u64) -> bool { snapshot & 2 != 0 }
pub fn permitted(snapshot: u64, permit: u64) -> bool {
    !cellular(snapshot) || (permit != 0 && snapshot >> 4 == permit)
}
pub fn reconnected(old: u64, new: u64) -> bool {
    old != 0 && new & 4 != 0 && (old & 4 == 0 || new >> 4 != old >> 4)
}

#[test]
fn saver_and_consent_are_independent() {
    for epoch in 1..=5 {
        for bits in 0..16 {
            let s = (epoch << 4) | bits;
            assert_eq!(cellular(s), bits & 1 != 0);
            assert_eq!(audio_only(s), bits & 2 != 0);
            assert!(permitted(s, epoch));
            assert_eq!(permitted(s, 0), !cellular(s));
            assert_eq!(permitted(s, epoch + 1), !cellular(s));
        }
    }
}

#[test]
fn retry_after_validation_or_handover_only() {
    assert_eq!(route(28), route(30));
    assert_ne!(route(28), route(37));
    assert_ne!(route(28), route(44));
    assert!(!reconnected(0, 28));
    assert!(!reconnected(28, 30));
    assert!(!reconnected(28, 33));
    assert!(reconnected(33, 37));
    assert!(reconnected(37, 60));
    assert!(!reconnected(60, 60));
}


/// A decoder can return EOF on a broken stream before reporting a network
/// failure. Don't advance as if the whole track had been played.
pub fn premature_end(position: std::time::Duration, duration: Option<std::time::Duration>) -> bool {
    use std::time::Duration;
    match duration {
        Some(d) => position < Duration::from_secs(2) && d > Duration::from_secs(5),
        None => position.is_zero(),
    }
}

#[test]
fn decoder_failure_is_not_a_song_transition() {
    use std::time::Duration as D;
    let song = Some(D::from_secs(190));
    assert!(premature_end(D::ZERO, song));
    assert!(premature_end(D::from_millis(1500), song));
    assert!(!premature_end(D::from_secs(189), song));
    assert!(!premature_end(D::from_secs(1), Some(D::from_secs(1))));
    assert!(premature_end(D::ZERO, None));
    assert!(!premature_end(D::from_secs(24), None));
}

/// Full transfers (no playback reader) and personal sources keep their
/// protocol-specific behavior. HLS segments are usually shorter than ranges.
pub fn playback_window(mobile: bool, playing: bool, own: bool, hls: bool) -> Option<usize> {
    (mobile && playing && !own).then_some(if hls { 4 } else { 3 })
}

/// Forward-only network budget, independent of the in-memory seek cache.
pub fn near_reader(block: usize, readers: &[(u64, usize)], count: usize) -> bool {
    readers.iter().any(|&(_, at)| block >= at && block - at < count)
}

// Android Configuration.UI_MODE_NIGHT_MASK. Undefined falls back to egui.
pub fn system_light(ui_mode: u8) -> Option<bool> {
    match ui_mode & 0x30 {
        0x10 => Some(true),
        0x20 => Some(false),
        _ => None,
    }
}

#[test]
fn follows_android_night_bits_independently_of_device_type() {
    for kind in 0..16 {
        assert_eq!(system_light(0x10 | kind), Some(true));
        assert_eq!(system_light(0x20 | kind), Some(false));
        assert_eq!(system_light(kind), None);
        assert_eq!(system_light(0x30 | kind), None);
    }
}
