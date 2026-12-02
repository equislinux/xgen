use super::*;

#[test]
fn version_sort_prefers_newer_kernel() {
    assert_eq!(version_cmp("6.9.0-test", "6.10.0-test"), Ordering::Less);
    assert_eq!(version_cmp("6.10.0-test", "6.9.0-test"), Ordering::Greater);
    assert_eq!(version_cmp("6.9.0", "6.9.0"), Ordering::Equal);
}
