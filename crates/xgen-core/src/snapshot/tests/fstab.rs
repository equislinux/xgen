use super::*;

#[test]
fn fstab_root_entry_points_at_the_snapshot() {
    let input = "UUID=fake / btrfs rw,noatime,subvolid=256,subvol=/@ 0 0\n";
    let output = rewrite_fstab(input, "300", "/@snapshots/0002");
    assert!(output.contains("rw,noatime,subvolid=300,subvol=/@snapshots/0002"));
    assert!(!output.contains("subvol=/@,"));
}

#[test]
fn fstab_keeps_non_root_entries() {
    let input = "UUID=home /home btrfs rw,subvol=/@home 0 0\n";
    assert_eq!(rewrite_fstab(input, "300", "/@snapshots/0002"), input);
}

#[test]
fn grub_cmdline_is_replaced_only_on_the_expected_line() {
    let input = "GRUB_TIMEOUT=5\nGRUB_CMDLINE_LINUX=\"old\"\n";
    let output = rewrite_grub(input, "root=UUID=x rw rootflags=subvol=/@snapshots/0002");
    assert!(output.contains("GRUB_TIMEOUT=5"));
    assert!(!output.contains("old"));
    assert!(output.contains("rootflags=subvol=/@snapshots/0002"));
}
