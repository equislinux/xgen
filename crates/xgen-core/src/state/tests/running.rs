use super::*;

#[test]
fn parses_subvolume_from_cmdline() {
    assert_eq!(
        subvol_from_cmdline("root=UUID=x rw rootflags=subvol=/@snapshots/0002").unwrap(),
        "/@snapshots/0002"
    );
    assert_eq!(
        subvol_from_cmdline("rootflags=compress=zstd,subvol=/@").unwrap(),
        "/@"
    );
    assert!(subvol_from_cmdline("quiet splash").is_none());
}
