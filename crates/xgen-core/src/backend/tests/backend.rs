use super::*;
use std::path::PathBuf;

#[test]
fn explicit_backends_do_not_probe() {
    let mut config = Config::new(
        PathBuf::from("/does/not/exist"),
        PathBuf::from("/state"),
        PathBuf::from("/snapshots"),
    );
    config.backend = BackendChoice::Dir;
    assert_eq!(resolve(&config).unwrap(), Backend::Dir);
    config.backend = BackendChoice::Off;
    assert_eq!(resolve(&config).unwrap(), Backend::Off);
    config.backend = BackendChoice::Btrfs;
    assert_eq!(resolve(&config).unwrap(), Backend::Btrfs);
}
