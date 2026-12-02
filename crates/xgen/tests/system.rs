mod common;

use std::fs;
use std::os::unix::fs::symlink;

use common::{Fixture, stdout, write};

#[test]
fn plans_and_dry_runs_system_toml() {
    let fixture = Fixture::new();
    write(&fixture.root.join("etc/hostname"), "old-host\n");
    write(&fixture.root.join("etc/locale.conf"), "LANG=en_US.UTF-8\n");
    fs::create_dir_all(fixture.root.join("etc")).unwrap();
    symlink(
        "/usr/share/zoneinfo/UTC",
        fixture.root.join("etc/localtime"),
    )
    .unwrap();
    let installed = fixture.scratch_path("installed.tsv");
    write(&installed, "foo 1.0-1\nbar 2.0-1\n");
    let enabled = fixture.scratch_path("enabled.txt");
    write(&enabled, "sshd.service\n");
    let user_state = fixture.scratch_path("user-state");
    fs::create_dir_all(&user_state).unwrap();

    let system = fixture.scratch_path("system.toml");
    write(
        &system,
        r#"
[system]
hostname = "new-host"
timezone = "Europe/Madrid"
locale = "es_ES.UTF-8"

[packages]
explicit = [
    "kitty",
    "foo",
]

[services]
enable = ["sshd.service", "NetworkManager"]

[theme]
name = "x-dark"
"#,
    );
    let installed_s = installed.to_string_lossy().into_owned();
    let enabled_s = enabled.to_string_lossy().into_owned();
    let user_state_s = user_state.to_string_lossy().into_owned();
    let system_s = system.to_string_lossy().into_owned();
    let output = fixture.run_ok(&[
        "--system-packages",
        &installed_s,
        "--system-services",
        &enabled_s,
        "--user-state-dir",
        &user_state_s,
        "plan",
        &system_s,
    ]);
    let plan = stdout(&output);
    assert!(plan.contains("plan for"));
    assert!(plan.contains("set hostname: old-host -> new-host"));
    assert!(plan.contains("set timezone: UTC -> Europe/Madrid"));
    assert!(plan.contains("set locale: en_US.UTF-8 -> es_ES.UTF-8"));
    assert!(plan.contains("install package: kitty"));
    assert!(!plan.contains("remove package"));
    assert!(plan.contains("outside the declaration"));
    assert!(plan.contains("enable service: NetworkManager"));
    assert!(!plan.contains("enable service: sshd.service"));
    assert!(plan.contains("set theme: none -> x-dark"));
    assert!(plan.contains("plan: nothing applied"));

    let output = fixture.run_ok(&[
        "--system-packages",
        &installed_s,
        "--system-services",
        &enabled_s,
        "--user-state-dir",
        &user_state_s,
        "apply",
        &system_s,
        "--dry-run",
    ]);
    assert!(stdout(&output).contains("apply: dry-run, nothing executed"));
    assert_eq!(
        fs::read_to_string(fixture.root.join("etc/hostname")).unwrap(),
        "old-host\n"
    );

    let prune = fixture.scratch_path("prune.toml");
    write(
        &prune,
        "[packages]\nexplicit = [\"kitty\", \"foo\"]\nprune = true\n",
    );
    let prune_s = prune.to_string_lossy().into_owned();
    let output = fixture.run_ok(&[
        "--system-packages",
        &installed_s,
        "--system-services",
        &enabled_s,
        "plan",
        &prune_s,
    ]);
    assert!(stdout(&output).contains("remove package: bar"));
}
