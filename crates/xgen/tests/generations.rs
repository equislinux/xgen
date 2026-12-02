mod common;

use std::fs;
use std::os::unix::fs::PermissionsExt;

use common::{Fixture, stderr, stdout, write};
use serde_json::Value;

#[test]
fn creates_first_generation_and_reports_state() {
    let fixture = Fixture::new();
    write(&fixture.root.join("var/lib/pacman/db.lck"), "");
    write(&fixture.root.join("var/lib/xpm/transaction.lock"), "");

    let output = fixture.run_ok(&["new", "--reason", "install", "--label", "first"]);
    assert_eq!(stdout(&output).trim(), "0001");
    assert!(stderr(&output).contains("generation 0001 recorded"));

    let manifest = fixture.manifest("0001");
    assert_eq!(manifest["schema"], 2);
    assert_eq!(manifest["id"], "0001");
    assert_eq!(manifest["reason"], "install");
    assert_eq!(manifest["label"], "first");
    assert_eq!(manifest["backend"], "dir");
    assert_eq!(manifest["root_subvol"], "/fake/0001");
    assert_eq!(manifest["kernel"]["release"], "6.9.0-test");
    assert_eq!(manifest["packages"]["count"], 2);
    assert_eq!(manifest["services"]["count"], 1);
    assert_eq!(manifest["x_scripts"], "test");

    assert!(fixture.snapshots.join("0001/etc/app.conf").is_file());
    assert!(
        !fixture
            .snapshots
            .join("0001/var/lib/pacman/db.lck")
            .exists()
    );
    assert!(
        !fixture
            .snapshots
            .join("0001/var/lib/xpm/transaction.lock")
            .exists()
    );
    assert!(fixture.root.join("var/lib/pacman/db.lck").exists());
    assert!(fixture.root.join("var/lib/xpm/transaction.lock").exists());
    assert!(
        fixture
            .generation_dir("0001")
            .join("boot/vmlinuz-linux")
            .is_file()
    );
    assert_eq!(
        fs::read_to_string(fixture.state.join("current"))
            .unwrap()
            .trim(),
        "0001"
    );

    let status = fixture.run_ok(&["--running", "0001", "status"]);
    let status = stdout(&status);
    assert!(status.contains("backend:    dir"));
    assert!(status.contains("running:    0001"));
    assert!(status.contains("default:    0001"));

    let json = fixture.run_ok(&["--running", "0001", "status", "--json"]);
    let json: Value = serde_json::from_str(stdout(&json).trim()).unwrap();
    assert_eq!(json["backend"], "dir");
    assert_eq!(json["running"], "0001");
    assert_eq!(json["default"], "0001");
    assert_eq!(json["pending"], Value::Null);
    assert_eq!(json["snapshots"], 1);

    let list = fixture.run_ok(&["--running", "0001", "list"]);
    assert!(stdout(&list).contains("0001 *r"));
}

#[test]
fn second_generation_records_parent_and_default() {
    let fixture = Fixture::new();
    fixture.run_ok(&["new", "--reason", "install", "--label", "first"]);
    write(
        &fixture
            .root
            .join("home/user/.local/state/x/migrations/20260102000000-beta"),
        "",
    );
    let output = fixture.run_ok(&["new", "--reason", "test", "--label", "second"]);
    assert_eq!(stdout(&output).trim(), "0002");
    assert_eq!(fixture.manifest("0002")["parent"], "0001");
    assert_eq!(
        fs::read_to_string(fixture.state.join("current"))
            .unwrap()
            .trim(),
        "0002"
    );
    assert_eq!(fixture.manifest("0002")["migrations"]["count"], 1);
}

#[test]
fn verify_detects_drift_and_status_reports_it() {
    let fixture = Fixture::new();
    fixture.run_ok(&["new", "--reason", "install"]);
    let clean = fixture.run_ok(&["verify", "0001"]);
    assert!(stderr(&clean).contains("live system matches generation 0001"));

    write(&fixture.root.join("etc/app.conf"), "v2\n");
    let dirty = fixture.run_err(&["verify", "0001"]);
    let report = stdout(&dirty);
    assert!(report.contains("live:"));
    assert!(report.contains("(changed)"));
    assert!(stderr(&dirty).contains("difference(s) against generation 0001"));

    let status = fixture.run_ok(&["status"]);
    assert!(stdout(&status).contains("drift:"));
}

#[test]
fn diff_reports_packages_services_migrations_and_etc() {
    let fixture = Fixture::new();
    fs::write(&fixture.packages, "kitty 1.0-1\nfoo 2.0-1\n").unwrap();
    fixture.run_ok(&["new", "--reason", "first"]);
    fs::write(&fixture.packages, "kitty 1.1-1\nbar 3.0-1\n").unwrap();
    fs::write(&fixture.services, "svc-a.service\nsvc-b.service\n").unwrap();
    write(
        &fixture
            .root
            .join("home/user/.local/state/x/migrations/20260102000000-beta"),
        "",
    );
    write(&fixture.root.join("etc/app.conf"), "v2\n");
    fixture.run_ok(&["new", "--reason", "second"]);

    let diff = fixture.run_ok(&["diff", "0001", "0002"]);
    let diff = stdout(&diff);
    assert!(diff.contains("~ kitty 1.0-1 -> 1.1-1"));
    assert!(diff.contains("+ bar 3.0-1"));
    assert!(diff.contains("- foo 2.0-1"));
    assert!(diff.contains("+ svc-b.service"));
    assert!(diff.contains("+ user 20260102000000-beta"));
    assert!(diff.contains("/etc:"));
}

#[test]
fn rollback_creates_safety_and_pending_marker() {
    let fixture = Fixture::new();
    fixture.run_ok(&["new", "--reason", "first"]);
    fixture.run_ok(&["new", "--reason", "second"]);
    fixture.run_ok(&["new", "--reason", "third"]);

    let output = fixture.run_ok(&["--running", "0003", "rollback", "0001"]);
    assert!(stderr(&output).contains("selected as default"));
    assert_eq!(
        fs::read_to_string(fixture.state.join("current"))
            .unwrap()
            .trim(),
        "0001"
    );
    assert_eq!(
        fs::read_to_string(fixture.state.join("pending"))
            .unwrap()
            .trim(),
        "0001"
    );
    assert!(fixture.generation_dir("0001/pinned").is_file());
    assert!(fixture.generation_dir("0004").is_dir());
    let status = fixture.run_ok(&["--running", "0003", "status"]);
    assert!(stdout(&status).contains("pending:    rollback to 0001 on reboot"));

    let output = fixture.run_ok(&["--running", "0001", "rollback", "0001", "--no-safety"]);
    assert!(stderr(&output).contains("already running"));
    assert!(!fixture.state.join("pending").exists());
}

#[test]
fn prune_protects_running_current_and_pinned() {
    let fixture = Fixture::new();
    for _ in 0..4 {
        fixture.run_ok(&["new", "--reason", "manual"]);
    }
    fixture.run_ok(&["pin", "0003"]);
    let dry = fixture.run_ok(&["--running", "0001", "--keep", "1", "prune", "--dry-run"]);
    let dry = stdout(&dry);
    assert!(dry.contains("would remove generation 0002"));
    assert!(!dry.contains("would remove generation 0004"));
    assert!(!dry.contains("would remove generation 0001"));
    assert!(!dry.contains("would remove generation 0003"));
    assert!(fixture.generation_dir("0002").is_dir());

    fixture.run_ok(&["--running", "0001", "--keep", "1", "prune"]);
    assert!(!fixture.generation_dir("0002").exists());
    assert!(!fixture.snapshots.join("0002").exists());
    assert!(fixture.generation_dir("0001").is_dir());
    assert!(fixture.generation_dir("0003").is_dir());
    assert!(fixture.generation_dir("0004").is_dir());
}

#[test]
fn automatic_generations_skip_unchanged_state() {
    let fixture = Fixture::new();
    fixture.run_ok(&["new", "--reason", "install"]);
    let output = fixture.run_ok(&["--running", "0001", "new", "--reason", "setup"]);
    assert_eq!(stdout(&output).trim(), "0001");
    assert!(!fixture.generation_dir("0002").exists());

    let output = fixture.run_ok(&["--running", "0001", "new", "--reason", "xpm-pre"]);
    assert_eq!(stdout(&output).trim(), "0002");
    assert!(fixture.generation_dir("0002").is_dir());
}

#[test]
fn rejects_invalid_generation_ids_everywhere() {
    let fixture = Fixture::new();
    fixture.run_ok(&["new", "--reason", "install"]);
    let commands: &[&[&str]] = &[
        &["export", "../../escape", "--out", "x.tar.gz"],
        &["rollback", "../../escape"],
        &["pin", "../../escape"],
        &["verify", "../../escape"],
        &["diff", "../../escape", "0001"],
        &["restore", "/etc/hostname", "--from", "../../escape"],
        &["restore", "--pkg", "foo", "--from", "../../escape"],
    ];
    for args in commands {
        let output = fixture.run_err(args);
        assert!(
            stderr(&output).contains("invalid generation id"),
            "unexpected error for {args:?}: {}",
            stderr(&output)
        );
    }
}

#[test]
fn root_only_state_reports_a_clear_error() {
    if is_root() {
        return;
    }
    let fixture = Fixture::new();
    fixture.run_ok(&["new", "--reason", "install"]);
    let generations = fixture.state.join("generations");
    fs::set_permissions(&generations, fs::Permissions::from_mode(0o000)).unwrap();
    let output = fixture.run_err(&["list"]);
    fs::set_permissions(&generations, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(stderr(&output).contains("root-only"));
}

fn is_root() -> bool {
    std::process::Command::new("id")
        .arg("-u")
        .output()
        .map(|output| String::from_utf8_lossy(&output.stdout).trim() == "0")
        .unwrap_or(false)
}

#[test]
fn prune_older_than_keeps_young_generations() {
    let fixture = Fixture::new();
    for _ in 0..3 {
        fixture.run_ok(&["new", "--reason", "manual"]);
    }
    let path = fixture.generation_dir("0002").join("manifest.json");
    let mut manifest: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    manifest["created"] = Value::String("2000-01-01T00:00:00Z".to_string());
    fs::write(&path, serde_json::to_vec_pretty(&manifest).unwrap()).unwrap();

    let dry = fixture.run_ok(&[
        "--running",
        "0001",
        "--keep",
        "0",
        "prune",
        "--dry-run",
        "--older-than",
        "7",
    ]);
    let dry = stdout(&dry);
    assert!(dry.contains("would remove generation 0002"));
    assert!(!dry.contains("would remove generation 0003"));

    fixture.run_ok(&[
        "--running",
        "0001",
        "--keep",
        "0",
        "prune",
        "--older-than",
        "7",
    ]);
    assert!(!fixture.generation_dir("0002").exists());
    assert!(fixture.generation_dir("0003").exists());
    assert!(fixture.generation_dir("0001").exists());
}

#[test]
fn quota_status_reports_unavailable_on_dir_backend() {
    let fixture = Fixture::new();
    let output = fixture.run_ok(&["quota", "status"]);
    assert!(stdout(&output).contains("unavailable"));
}
