mod common;

use std::fs;

use common::{Fixture, stderr, stdout, write};

#[test]
fn home_generations_capture_exclude_and_restore() {
    let fixture = Fixture::new();
    let home = fixture.scratch_path("home");
    let state = fixture.scratch_path("home-state");
    fs::create_dir_all(home.join(".config/app")).unwrap();
    fs::create_dir_all(home.join(".config/BraveSoftware/Cache")).unwrap();
    write(&home.join(".bashrc"), "alias ll='ls -l'\n");
    write(&home.join(".config/app/app.conf"), "v1\n");
    write(&home.join(".config/BraveSoftware/Cache/junk"), "junk\n");

    let home_args = |args: &[&str]| -> Vec<String> {
        let mut owned = vec![
            "--home".to_string(),
            home.to_string_lossy().into_owned(),
            "--home-state".to_string(),
            state.to_string_lossy().into_owned(),
        ];
        owned.extend(args.iter().map(ToString::to_string));
        owned
    };
    let run_home = |args: &[&str]| {
        let owned = home_args(args);
        let refs: Vec<&str> = owned.iter().map(String::as_str).collect();
        fixture.run_ok(&refs)
    };

    let output = run_home(&["home", "new", "--label", "first"]);
    assert_eq!(stdout(&output).trim(), "0001");
    assert!(state.join("0001/manifest.json").is_file());
    assert!(state.join("0001/files/.config/app/app.conf").is_file());
    assert!(
        !state
            .join("0001/files/.config/BraveSoftware/Cache/junk")
            .exists()
    );
    assert_eq!(
        fs::read_to_string(state.join("current")).unwrap().trim(),
        "0001"
    );

    write(&home.join(".config/app/app.conf"), "v2\n");
    let status = run_home(&["home", "status"]);
    assert!(stdout(&status).contains("drift:"));
    let json = run_home(&["home", "status", "--json"]);
    assert!(stdout(&json).contains("\"drift\":true"));
    assert!(stdout(&json).contains("\"current\":\"0001\""));

    let output = run_home(&["home", "new", "--label", "second"]);
    assert_eq!(stdout(&output).trim(), "0002");
    let diff = run_home(&["home", "diff", "0001", "0002"]);
    assert!(stdout(&diff).contains("~ .config/app/app.conf"));

    run_home(&["home", "restore", ".config/app/app.conf", "--from", "0001"]);
    assert_eq!(
        fs::read_to_string(home.join(".config/app/app.conf")).unwrap(),
        "v1\n"
    );
    assert!(
        home.join(".config/app/app.conf.bak.20260101000000")
            .is_file()
    );

    let destination = fixture.scratch_path("bashrc-copy");
    run_home(&[
        "home",
        "restore",
        &home.join(".bashrc").to_string_lossy(),
        "--from",
        "0001",
        "--dest",
        destination.to_str().unwrap(),
    ]);
    assert!(fs::read_to_string(destination).unwrap().contains("alias"));

    let error = {
        let owned = home_args(&["home", "restore", "../escape", "--from", "0001"]);
        let refs: Vec<&str> = owned.iter().map(String::as_str).collect();
        fixture.run_err(&refs)
    };
    assert!(stderr(&error).contains("path escapes"));

    let dry = run_home(&["--home-keep", "1", "home", "prune", "--dry-run"]);
    assert!(stdout(&dry).contains("would remove home generation 0001"));
    assert!(state.join("0001").is_dir());
    run_home(&["--home-keep", "1", "home", "prune"]);
    assert!(!state.join("0001").exists());
    assert!(state.join("0002").is_dir());

    let list = run_home(&["home", "list"]);
    assert!(stdout(&list).contains("0002 *"));
}

#[test]
fn home_auto_honors_skip() {
    let fixture = Fixture::new();
    let home = fixture.scratch_path("home");
    let state = fixture.scratch_path("home-state");
    fs::create_dir_all(&home).unwrap();
    write(&home.join(".bashrc"), "alias\n");
    let output = fixture.run_ok(&[
        "--home",
        home.to_str().unwrap(),
        "--home-state",
        state.to_str().unwrap(),
        "--home-skip",
        "home",
        "auto",
        "--label",
        "skipped",
    ]);
    assert!(stdout(&output).is_empty());
    assert!(!state.join("0001").exists());

    let output = fixture.run_ok(&[
        "--home",
        home.to_str().unwrap(),
        "--home-state",
        state.to_str().unwrap(),
        "home",
        "auto",
        "--label",
        "auto",
    ]);
    assert_eq!(stdout(&output).trim(), "0001");
    assert!(state.join("0001/manifest.json").is_file());
}

#[test]
fn home_prune_keeps_pinned_generations() {
    let fixture = Fixture::new();
    let home = fixture.scratch_path("home");
    let state = fixture.scratch_path("home-state");
    fs::create_dir_all(&home).unwrap();
    write(&home.join(".bashrc"), "alias\n");
    let args = |items: &[&str]| -> Vec<String> {
        let mut owned = vec![
            "--home".to_string(),
            home.to_string_lossy().into_owned(),
            "--home-state".to_string(),
            state.to_string_lossy().into_owned(),
        ];
        owned.extend(items.iter().map(ToString::to_string));
        owned
    };
    let run = |items: &[&str]| {
        let owned = args(items);
        let refs: Vec<&str> = owned.iter().map(String::as_str).collect();
        fixture.run_ok(&refs)
    };
    run(&["home", "new"]);
    fs::write(state.join("0001/pinned"), b"").unwrap();
    run(&["home", "new"]);
    run(&["--home-keep", "0", "home", "prune"]);
    assert!(state.join("0001").is_dir());
    assert!(state.join("0002").is_dir());
}

#[test]
fn home_diff_reports_no_changes_for_the_same_generation() {
    let fixture = Fixture::new();
    let home = fixture.scratch_path("home");
    let state = fixture.scratch_path("home-state");
    fs::create_dir_all(&home).unwrap();
    write(&home.join(".bashrc"), "alias\n");
    let owned = [
        "--home".to_string(),
        home.to_string_lossy().into_owned(),
        "--home-state".to_string(),
        state.to_string_lossy().into_owned(),
        "home".to_string(),
        "new".to_string(),
    ];
    let refs: Vec<&str> = owned.iter().map(String::as_str).collect();
    fixture.run_ok(&refs);
    let owned = [
        "--home".to_string(),
        home.to_string_lossy().into_owned(),
        "--home-state".to_string(),
        state.to_string_lossy().into_owned(),
        "home".to_string(),
        "diff".to_string(),
        "0001".to_string(),
        "0001".to_string(),
    ];
    let refs: Vec<&str> = owned.iter().map(String::as_str).collect();
    let output = fixture.run_ok(&refs);
    assert!(stdout(&output).contains("(no changes)"));
}
