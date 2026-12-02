use super::*;

#[test]
fn dedupe_reasons_match_the_bash_engine() {
    for reason in [
        "pacman",
        "xpm",
        "setup",
        "update",
        "pre-update",
        "apply",
        "xpm-pre",
    ] {
        assert!(reason_dedupes(reason), "{reason}");
    }
    assert!(!reason_dedupes("manual"));
    assert!(reason_pre_safety("pacman-pre"));
    assert!(reason_pre_safety("pre-update"));
    assert!(!reason_pre_safety("update"));
}
