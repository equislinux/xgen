use super::*;

#[test]
fn parses_btrfs_show_fields() {
    let output = b"Name: 0001\n\tUUID: abc-123\n\tSubvolume ID: 256\n";
    assert_eq!(
        parse_show_field(output, "UUID:").as_deref(),
        Some("abc-123")
    );
    assert_eq!(
        parse_show_field(output, "Subvolume ID:").as_deref(),
        Some("256")
    );
    assert_eq!(parse_show_field(output, "Missing:"), None);
}
