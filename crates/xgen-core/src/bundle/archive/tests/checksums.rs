use super::*;

#[test]
fn checksums_round_trip() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("manifest.json"), b"{}\n").unwrap();
    write_checksums(dir.path()).unwrap();
    assert!(verify_checksums(dir.path()).unwrap());
    fs::write(dir.path().join("manifest.json"), b"tampered\n").unwrap();
    assert!(verify_checksums(dir.path()).is_err());
}
