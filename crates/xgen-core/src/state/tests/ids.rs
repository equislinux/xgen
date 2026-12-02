use super::*;
use crate::config::Config;

#[test]
fn next_id_accounts_for_snapshots() {
    let dir = tempfile::tempdir().unwrap();
    let config = Config::new(
        dir.path().join("root"),
        dir.path().join("state"),
        dir.path().join("snapshots"),
    );
    fs::create_dir_all(config.generations.join("0007")).unwrap();
    fs::create_dir_all(config.snapshots.join("0012")).unwrap();
    let engine = Engine::new(config);
    assert_eq!(engine.id_next().unwrap().as_str(), "0013");
}
