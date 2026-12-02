use super::*;
use std::fs;

#[test]
fn captures_migrations_from_root_and_homes() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("root");
    fs::create_dir_all(root.join("root/.local/state/x/migrations")).unwrap();
    fs::create_dir_all(root.join("home/alice/.local/state/x/migrations")).unwrap();
    fs::write(
        root.join("root/.local/state/x/migrations/20260101000000-alpha"),
        b"",
    )
    .unwrap();
    fs::write(
        root.join("home/alice/.local/state/x/migrations/20260102000000-beta"),
        b"",
    )
    .unwrap();
    let config =
        crate::config::Config::new(root, dir.path().join("state"), dir.path().join("snaps"));
    let engine = Engine::new(config);
    let output = dir.path().join("migrations.txt");
    capture_migrations(&engine, &output).unwrap();
    let text = fs::read_to_string(output).unwrap();
    assert!(text.contains("root\t20260101000000-alpha"));
    assert!(text.contains("alice\t20260102000000-beta"));
}
