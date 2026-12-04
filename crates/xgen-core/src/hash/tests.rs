use super::*;
use std::fs;

#[test]
fn hashes_tree_deterministically() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("sub")).unwrap();
    fs::write(dir.path().join("a"), b"a\n").unwrap();
    fs::write(dir.path().join("sub/b"), b"b\n").unwrap();
    let first = hash_tree(dir.path()).unwrap().unwrap();
    let second = hash_tree(dir.path()).unwrap().unwrap();
    assert_eq!(first, second);
    assert_eq!(first.len(), 64);
}

#[test]
fn ignores_volatile_paths() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("stable"), b"stable\n").unwrap();
    let before = hash_tree(dir.path()).unwrap().unwrap();
    fs::write(dir.path().join("resolv.conf"), b"nameserver\n").unwrap();
    fs::write(dir.path().join("fstab"), b"root\n").unwrap();
    fs::create_dir_all(dir.path().join("default")).unwrap();
    fs::write(dir.path().join("default/grub"), b"cmdline\n").unwrap();
    fs::create_dir_all(dir.path().join("pacman.d/gnupg")).unwrap();
    fs::write(dir.path().join("pacman.d/gnupg/keyring"), b"key\n").unwrap();
    assert_eq!(before, hash_tree(dir.path()).unwrap().unwrap());
}

#[test]
fn missing_tree_is_none() {
    assert!(
        hash_tree(Path::new("/definitely/not/here"))
            .unwrap()
            .is_none()
    );
}
