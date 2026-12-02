use super::*;

#[test]
fn backups_differing_files() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("source");
    let destination = dir.path().join("destination");
    fs::write(&source, b"new").unwrap();
    fs::write(&destination, b"old").unwrap();
    backup_if_differs(&source, &destination, "stamp").unwrap();
    assert!(!destination.exists());
    assert_eq!(
        fs::read_to_string(format!("{}.bak.stamp", destination.display())).unwrap(),
        "old"
    );
}

#[test]
fn does_not_back_up_identical_files() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("source");
    let destination = dir.path().join("destination");
    fs::write(&source, b"same").unwrap();
    fs::write(&destination, b"same").unwrap();
    backup_if_differs(&source, &destination, "stamp").unwrap();
    assert!(destination.exists());
    assert!(!PathBuf::from(format!("{}.bak.stamp", destination.display())).exists());
}
