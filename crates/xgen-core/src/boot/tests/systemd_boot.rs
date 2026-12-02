use super::*;

#[test]
fn sweeps_only_known_generation_entries() {
    let dir = tempfile::tempdir().unwrap();
    let entries = dir.path();
    fs::write(entries.join("x-gen-0001.conf"), b"").unwrap();
    fs::write(entries.join("x-gen-0001-linux-lts.conf"), b"").unwrap();
    fs::write(entries.join("x.conf"), b"").unwrap();
    fs::write(entries.join("other.conf"), b"").unwrap();
    let mut keep = std::collections::HashSet::new();
    keep.insert(GenerationId::parse("0001").unwrap());
    sweep_entries(entries, &keep).unwrap();
    assert!(entries.join("x-gen-0001.conf").exists());
    assert!(entries.join("x-gen-0001-linux-lts.conf").exists());
    assert!(entries.join("x.conf").exists());
    assert!(entries.join("other.conf").exists());

    let mut keep = std::collections::HashSet::new();
    keep.insert(GenerationId::parse("0002").unwrap());
    sweep_entries(entries, &keep).unwrap();
    assert!(!entries.join("x-gen-0001.conf").exists());
    assert!(!entries.join("x-gen-0001-linux-lts.conf").exists());
}
