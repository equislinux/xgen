use super::*;

#[test]
fn validates_system_values() {
    assert!(valid_hostname("x"));
    assert!(valid_hostname("my-host"));
    assert!(!valid_hostname("-bad"));
    assert!(!valid_hostname("bad host"));
    assert!(valid_timezone("Europe/Madrid"));
    assert!(!valid_timezone("Europe Madrid"));
    assert!(valid_locale("es_ES.UTF-8"));
    assert!(!valid_locale("es ES"));
}
