use super::*;

#[test]
fn excludes_nested_cache_directories() {
    let exclude = vec!["Cache".to_string(), "logs".to_string()];
    assert!(path_excluded(".config/BraveSoftware/Cache/junk", &exclude));
    assert!(path_excluded(".config/app/logs/output.txt", &exclude));
    assert!(!path_excluded(".config/app/config.toml", &exclude));
}
