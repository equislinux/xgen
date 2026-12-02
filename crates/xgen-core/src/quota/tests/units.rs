use super::*;

#[test]
fn accepts_quota_units() {
    for value in ["1G", "1.5G", "512M", "10GiB", "2Ti", "3", "1.2"] {
        assert!(valid_limit(value), "{value}");
    }
    for value in ["", "G", "1.2.3G", "1g", "1GBx", "1."] {
        assert!(!valid_limit(value), "{value}");
    }
}
