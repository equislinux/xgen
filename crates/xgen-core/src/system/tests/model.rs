use super::*;

#[test]
fn parses_toml_sections() {
    let file = toml::from_str::<SystemFile>(
        r#"
[system]
hostname = "x"
[packages]
explicit = ["kitty", "foo"]
prune = true
[services]
enable = ["NetworkManager"]
[theme]
name = "x-dark"
"#,
    )
    .unwrap();
    assert_eq!(file.system.hostname.as_deref(), Some("x"));
    assert_eq!(file.packages.explicit, vec!["kitty", "foo"]);
    assert!(file.packages.prune);
    assert_eq!(file.services.enable, vec!["NetworkManager"]);
    assert_eq!(file.theme.name.as_deref(), Some("x-dark"));
}
