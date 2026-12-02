use super::*;

#[test]
fn picks_matching_initramfs_and_falls_back() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("vmlinuz-linux"), b"k").unwrap();
    fs::write(dir.path().join("initramfs-linux.img"), b"i").unwrap();
    let (kernel, initramfs) = pick_pair(dir.path()).unwrap();
    assert_eq!(kernel.file_name().unwrap(), "vmlinuz-linux");
    assert_eq!(initramfs.file_name().unwrap(), "initramfs-linux.img");

    fs::remove_file(dir.path().join("initramfs-linux.img")).unwrap();
    fs::write(dir.path().join("initramfs-other.img"), b"o").unwrap();
    let (_, initramfs) = pick_pair(dir.path()).unwrap();
    assert_eq!(initramfs.file_name().unwrap(), "initramfs-other.img");
}
