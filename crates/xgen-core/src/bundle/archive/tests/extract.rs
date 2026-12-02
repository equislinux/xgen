use super::*;

#[test]
fn rejects_parent_component_paths() {
    assert!(!safe_archive_path(Path::new("../etc/passwd")));
    assert!(!safe_archive_path(Path::new("/etc/passwd")));
    assert!(safe_archive_path(Path::new("./etc/passwd")));
    assert!(!safe_link_target(Path::new("../outside")));
}
