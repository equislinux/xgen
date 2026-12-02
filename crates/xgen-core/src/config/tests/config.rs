use super::*;

#[test]
fn derives_state_paths() {
    let config = Config::new(
        PathBuf::from("/root"),
        PathBuf::from("/state"),
        PathBuf::from("/snaps"),
    );
    assert_eq!(config.generations, PathBuf::from("/state/generations"));
    assert_eq!(config.pending_file(), PathBuf::from("/state/pending"));
}

#[test]
fn strips_optional_btrfs_suffix() {
    assert_eq!(strip_brackets("/dev/sda1[/@]"), "/dev/sda1");
    assert_eq!(strip_brackets("/dev/sda1"), "/dev/sda1");
}
