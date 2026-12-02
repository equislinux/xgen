use super::*;
use std::fs;

#[test]
fn prune_keeps_current_and_pinned() {
    let dir = tempfile::tempdir().unwrap();
    let mut config = crate::config::Config::new(
        dir.path().join("root"),
        dir.path().join("state"),
        dir.path().join("snapshots"),
    );
    config.backend = crate::config::BackendChoice::Dir;
    fs::create_dir_all(&config.generations).unwrap();
    let engine = Engine::new(config);
    for id in ["0001", "0002", "0003"] {
        let generation = engine.gen_dir(&crate::id::GenerationId::parse(id).unwrap());
        fs::create_dir_all(&generation).unwrap();
        fs::write(
            generation.join("manifest.json"),
            format!("{{\"schema\":2,\"id\":\"{id}\"}}"),
        )
        .unwrap();
    }
    let reporter = crate::NoopReporter;
    engine
        .current_set(&crate::id::GenerationId::parse("0002").unwrap())
        .unwrap();
    fs::write(
        engine
            .gen_dir(&crate::id::GenerationId::parse("0003").unwrap())
            .join("pinned"),
        b"",
    )
    .unwrap();
    let outcome = prune(&engine, 0, true, 0, &reporter).unwrap();
    assert_eq!(outcome.removed, 1);
    assert!(outcome.lines.iter().any(|line| line.contains("0001")));
}
