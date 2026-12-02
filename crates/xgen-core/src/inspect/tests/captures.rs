use super::*;

#[test]
fn parses_package_captures() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("packages.tsv");
    fs::write(&path, "foo 1.0-1\nbar 2.0-1\n").unwrap();
    let packages = read_packages(&path).unwrap();
    assert_eq!(packages.get("foo").map(String::as_str), Some("1.0-1"));
    assert_eq!(packages.len(), 2);
}

#[test]
fn set_changes_are_stable() {
    let left: BTreeSet<String> = ["a".to_string()].into_iter().collect();
    let right: BTreeSet<String> = ["b".to_string()].into_iter().collect();
    let diff = set_changes(&left, &right, "");
    assert!(diff.contains("+ b"));
    assert!(diff.contains("- a"));
}
