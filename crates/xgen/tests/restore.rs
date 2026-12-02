mod common;

use std::fs;

use common::{Fixture, stderr, write};

#[test]
fn restores_package_files_with_safety_and_database_preference() {
    let fixture = Fixture::new();
    fixture.run_ok(&["new", "--reason", "install"]);
    let snapshot = fixture.snapshots.join("0001");
    fs::create_dir_all(snapshot.join("var/lib/pacman/local/foo-2.0-1")).unwrap();
    fs::create_dir_all(snapshot.join("usr/share/foo")).unwrap();
    write(&fixture.root.join("usr/share/foo/app.conf"), "pkg-live\n");
    write(
        &snapshot.join("usr/share/foo/app.conf"),
        "pacman-snapshot\n",
    );
    write(
        &snapshot.join("var/lib/pacman/local/foo-2.0-1/files"),
        "%FILES%\n../../evil\nusr/share/foo/\nusr/share/foo/app.conf\n",
    );

    let output = fixture.run_ok(&[
        "restore",
        "--pkg",
        "foo",
        "--from",
        "0001",
        "--dest",
        fixture.root.to_str().unwrap(),
    ]);
    assert!(stderr(&output).contains("unsafe path"));
    assert_eq!(
        fs::read_to_string(fixture.root.join("usr/share/foo/app.conf")).unwrap(),
        "pacman-snapshot\n"
    );
    assert!(
        fixture
            .root
            .join("usr/share/foo/app.conf.bak.20260101000000")
            .is_file()
    );

    fs::create_dir_all(snapshot.join("var/lib/xpm/local/foo")).unwrap();
    write(&snapshot.join("var/lib/xpm/local/foo/version"), "1.0-1\n");
    write(
        &snapshot.join("var/lib/xpm/local/foo/files"),
        "usr/share/foo/app.conf\n",
    );
    write(&snapshot.join("usr/share/foo/app.conf"), "xpm-snapshot\n");
    write(&fixture.root.join("usr/share/foo/app.conf"), "live-again\n");
    fixture.run_ok(&[
        "restore",
        "--pkg",
        "foo",
        "--from",
        "0001",
        "--dest",
        fixture.root.to_str().unwrap(),
    ]);
    assert_eq!(
        fs::read_to_string(fixture.root.join("usr/share/foo/app.conf")).unwrap(),
        "xpm-snapshot\n"
    );

    write(&snapshot.join("var/lib/xpm/local/foo/version"), "3.0-1\n");
    write(
        &snapshot.join("usr/share/foo/app.conf"),
        "pacman-snapshot\n",
    );
    write(&fixture.root.join("usr/share/foo/app.conf"), "live-again\n");
    fixture.run_ok(&[
        "restore",
        "--pkg",
        "foo",
        "--from",
        "0001",
        "--dest",
        fixture.root.to_str().unwrap(),
    ]);
    assert_eq!(
        fs::read_to_string(fixture.root.join("usr/share/foo/app.conf")).unwrap(),
        "pacman-snapshot\n"
    );
}

#[test]
fn rejects_traversal_and_missing_restore_paths() {
    let fixture = Fixture::new();
    fixture.run_ok(&["new", "--reason", "install"]);
    for path in ["/../etc/passwd", "/etc/../../evil"] {
        let error = fixture.run_err(&[
            "restore",
            path,
            "--from",
            "0001",
            "--dest",
            fixture.scratch_path("evil").to_str().unwrap(),
        ]);
        assert!(stderr(&error).contains("path escapes"));
    }
    let error = fixture.run_err(&[
        "restore",
        "/etc/nope",
        "--from",
        "0001",
        "--dest",
        fixture.scratch_path("nope").to_str().unwrap(),
    ]);
    assert!(stderr(&error).contains("not found in generation"));
    let error = fixture.run_err(&[
        "restore",
        "/etc/app.conf",
        "--from",
        "9999",
        "--dest",
        fixture.scratch_path("nope").to_str().unwrap(),
    ]);
    assert!(stderr(&error).contains("generation 9999 not found"));
    assert!(!fixture.scratch_path("evil").exists());
}
