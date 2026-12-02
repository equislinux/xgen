use super::*;
use crate::Engine;
use crate::config::Config;
use std::path::PathBuf;

#[test]
fn kernel_release_prefers_the_newest_modules_dir() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("root");
    fs::create_dir_all(root.join("usr/lib/modules/6.9.0-test")).unwrap();
    fs::create_dir_all(root.join("usr/lib/modules/6.10.0-test")).unwrap();
    let config = Config::new(root, PathBuf::from("/state"), PathBuf::from("/snaps"));
    let engine = Engine::new(config);
    assert_eq!(kernel_release(&engine), "6.10.0-test");
}
