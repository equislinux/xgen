use super::*;

#[test]
fn parses_choices() {
    assert_eq!(
        BackendChoice::from_str("btrfs").unwrap(),
        BackendChoice::Btrfs
    );
    assert!(BackendChoice::from_str("nope").is_err());
    assert_eq!(BootChoice::from_str("off").unwrap(), BootChoice::Off);
    assert_eq!(
        PkgBackendChoice::from_str("xpm").unwrap(),
        PkgBackendChoice::Xpm
    );
}
