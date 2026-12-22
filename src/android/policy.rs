//! Lower four bits from Route.java, upper bits identify one connection.
pub fn cellular(snapshot: u64) -> bool { snapshot & 1 != 0 }
pub fn audio_only(snapshot: u64) -> bool { snapshot & 3 == 3 }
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
            assert_eq!(audio_only(s), bits & 1 != 0 && bits & 2 != 0);
            assert!(permitted(s, epoch));
            assert_eq!(permitted(s, 0), !cellular(s));
            assert_eq!(permitted(s, epoch + 1), !cellular(s));
        }
    }
}

#[test]
fn retry_after_validation_or_handover_only() {
    assert!(!reconnected(0, 28));
    assert!(!reconnected(28, 30));
    assert!(!reconnected(28, 33));
    assert!(reconnected(33, 37));
    assert!(reconnected(37, 60));
    assert!(!reconnected(60, 60));
}
