use protocol::{PROTOCOL_VERSION, is_accepted};

#[test]
fn previous_version_is_accepted_older_is_refused() {
    assert!(is_accepted(3, 3));
    assert!(is_accepted(2, 3));
    assert!(!is_accepted(1, 3));
    assert!(!is_accepted(0, 3));
}

#[test]
fn newer_version_is_refused() {
    assert!(!is_accepted(4, 3));
    assert!(!is_accepted(u16::MAX, PROTOCOL_VERSION));
}
