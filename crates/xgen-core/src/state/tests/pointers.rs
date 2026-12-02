use super::*;
use std::fs;
use std::path::PathBuf;

#[test]
fn current_ignores_invalid_content() {
    let dir = tempfile::tempdir().unwrap();
    let config = crate::config::Config::new(
        PathBuf::from("/root"),
        dir.path().join("state"),
        dir.path().join("snapshots"),
    );
    fs::create_dir_all(&config.state).unwrap();
    fs::write(&config.current_file, b"../../evil\n").unwrap();
    let engine = Engine::new(config);
    assert!(engine.current().is_none());
}
