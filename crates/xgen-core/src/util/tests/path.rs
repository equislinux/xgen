use super::*;

#[test]
fn safe_relative_rejects_escape() {
    assert!(safe_relative("../etc/passwd").is_none());
    assert!(safe_relative("/../etc/passwd").is_none());
    assert!(safe_relative("/").is_none());
    assert_eq!(
        safe_relative("/etc/hosts").unwrap(),
        PathBuf::from("etc/hosts")
    );
    assert_eq!(
        safe_relative("foo/./bar").unwrap(),
        PathBuf::from("foo/./bar")
    );
}
