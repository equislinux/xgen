use super::*;

#[test]
fn atomic_write_replaces_contents() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("value");
    write_atomic(&path, b"one\n", 0o600).unwrap();
    write_atomic(&path, b"two\n", 0o600).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), "two\n");
    let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600);
}
