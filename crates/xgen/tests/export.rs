mod common;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::process::Command;

use common::{Fixture, stderr, stdout, write};

#[test]
fn exports_and_imports_metadata_and_data() {
    let fixture = Fixture::new();
    fixture.run_ok(&["new", "--reason", "install", "--label", "first"]);

    let meta = fixture.scratch_path("meta.tar.gz");
    let output = fixture.run_ok(&["export", "0001", "--out", meta.to_str().unwrap()]);
    assert!(stderr(&output).contains("exported"));
    assert!(meta.is_file());
    let listing = Command::new("tar")
        .args(["-tzf", meta.to_str().unwrap()])
        .output()
        .unwrap();
    let listing = String::from_utf8_lossy(&listing.stdout);
    assert!(listing.contains("./manifest.json"));
    assert!(listing.contains("./BUNDLE.sha256"));
    assert!(!listing.contains("./snapshot"));

    let target = Fixture::new();
    target.run_ok(&["import", meta.to_str().unwrap()]);
    assert!(target.generation_dir("0001/manifest.json").is_file());
    assert!(!target.snapshots.join("0001").exists());

    let full = fixture.scratch_path("full.tar.gz");
    fixture.run_ok(&[
        "export",
        "0001",
        "--with-data",
        "--out",
        full.to_str().unwrap(),
    ]);
    let target = Fixture::new();
    target.run_ok(&["import", full.to_str().unwrap()]);
    assert!(target.snapshots.join("0001/etc/app.conf").is_file());
    let restored = target.scratch_path("restored.conf");
    target.run_ok(&[
        "restore",
        "/etc/app.conf",
        "--from",
        "0001",
        "--dest",
        restored.to_str().unwrap(),
    ]);
    assert_eq!(fs::read_to_string(restored).unwrap(), "v1\n");
}

#[test]
fn duplicate_imports_need_force() {
    let fixture = Fixture::new();
    fixture.run_ok(&["new", "--reason", "install"]);
    let full = fixture.scratch_path("full.tar.gz");
    fixture.run_ok(&[
        "export",
        "0001",
        "--with-data",
        "--out",
        full.to_str().unwrap(),
    ]);
    let target = Fixture::new();
    target.run_ok(&["import", full.to_str().unwrap()]);
    let error = target.run_err(&["import", full.to_str().unwrap()]);
    assert!(stderr(&error).contains("already exists"));
    target.run_ok(&["import", full.to_str().unwrap(), "--force"]);
    assert!(target.snapshots.join("0001/etc/app.conf").is_file());
}

#[test]
fn tampered_bundles_are_rejected() {
    let fixture = Fixture::new();
    fixture.run_ok(&["new", "--reason", "install"]);
    let meta = fixture.scratch_path("meta.tar.gz");
    fixture.run_ok(&["export", "0001", "--out", meta.to_str().unwrap()]);

    let tamper = fixture.scratch_path("tamper");
    fs::create_dir_all(&tamper).unwrap();
    let status = Command::new("tar")
        .args([
            "-xzf",
            meta.to_str().unwrap(),
            "-C",
            tamper.to_str().unwrap(),
        ])
        .status()
        .unwrap();
    assert!(status.success());
    let manifest = tamper.join("manifest.json");
    let mut contents = fs::read_to_string(&manifest).unwrap();
    contents.push_str("tampered\n");
    fs::write(&manifest, contents).unwrap();
    let tampered = fixture.scratch_path("tampered.tar.gz");
    let status = Command::new("tar")
        .args([
            "-czf",
            tampered.to_str().unwrap(),
            "-C",
            tamper.to_str().unwrap(),
            ".",
        ])
        .status()
        .unwrap();
    assert!(status.success());

    let target = Fixture::new();
    let error = target.run_err(&["import", tampered.to_str().unwrap()]);
    assert!(stderr(&error).contains("checksum"));
}

#[test]
fn invalid_bundle_ids_are_rejected_before_touching_state() {
    let fixture = Fixture::new();
    let invalid = fixture.scratch_path("invalid");
    fs::create_dir_all(&invalid).unwrap();
    write(
        &invalid.join("manifest.json"),
        "{\"schema\":2,\"id\":\"../../escape\"}\n",
    );
    let bundle = fixture.scratch_path("invalid.tar.gz");
    let status = Command::new("tar")
        .args([
            "-czf",
            bundle.to_str().unwrap(),
            "-C",
            invalid.to_str().unwrap(),
            "manifest.json",
        ])
        .status()
        .unwrap();
    assert!(status.success());

    let target = Fixture::new();
    let error = target.run_err(&["import", bundle.to_str().unwrap()]);
    assert!(
        stderr(&error).contains("invalid bundle: generation id must contain at least four digits")
    );
    let generations = target.state.join("generations");
    let count = fs::read_dir(&generations)
        .map(|entries| entries.count())
        .unwrap_or(0);
    assert_eq!(count, 0);
    let count = fs::read_dir(&target.snapshots)
        .map(|entries| entries.count())
        .unwrap_or(0);
    assert_eq!(count, 0);
}

#[test]
fn signing_requires_a_key() {
    let fixture = Fixture::new();
    fixture.run_ok(&["new", "--reason", "install"]);
    let output = fixture.run_err(&[
        "export",
        "0001",
        "--out",
        fixture.scratch_path("signed.tar.gz").to_str().unwrap(),
        "--sign",
    ]);
    assert!(stderr(&output).contains("X_GEN_SIGN_KEY is not set"));
}

#[test]
fn symmetric_encryption_round_trips() {
    if !gpg_available() {
        return;
    }
    let fixture = Fixture::new();
    fixture.run_ok(&["new", "--reason", "install"]);
    let bundle = fixture.scratch_path("encrypted.tar.zst.gpg");
    fixture.run_ok(&[
        "--passphrase",
        "s3cret",
        "export",
        "0001",
        "--out",
        bundle.to_str().unwrap(),
        "--encrypt",
    ]);
    assert!(bundle.is_file());

    let target = Fixture::new();
    target.run_ok(&["--passphrase", "s3cret", "import", bundle.to_str().unwrap()]);
    assert!(target.generation_dir("0001/manifest.json").is_file());

    let wrong = Fixture::new();
    let error = wrong.run_err(&["--passphrase", "wrong", "import", bundle.to_str().unwrap()]);
    assert!(stderr(&error).contains("failed to decrypt"));
    assert!(!wrong.generation_dir("0001").exists());
}

#[test]
fn recipient_signing_round_trips() {
    if !gpg_available() {
        return;
    }
    let fixture = Fixture::new();
    let home = fixture.scratch_path("gnupg");
    fs::create_dir_all(&home).unwrap();
    fs::set_permissions(&home, fs::Permissions::from_mode(0o700)).unwrap();
    let status = Command::new("gpg")
        .env("GNUPGHOME", &home)
        .args([
            "--batch",
            "--pinentry-mode",
            "loopback",
            "--passphrase",
            "",
            "--quick-generate-key",
            "x test <x@test.invalid>",
            "default",
            "default",
            "never",
        ])
        .output()
        .unwrap();
    assert!(status.status.success());
    let key = Command::new("gpg")
        .env("GNUPGHOME", &home)
        .args(["--batch", "--with-colons", "--list-keys", "x@test.invalid"])
        .output()
        .unwrap();
    let key = String::from_utf8_lossy(&key.stdout)
        .lines()
        .find(|line| line.starts_with("fpr:"))
        .and_then(|line| line.split(':').nth(9))
        .expect("fingerprint")
        .to_string();

    fixture.run_ok(&["new", "--reason", "install"]);
    let bundle = fixture.scratch_path("recipient.tar.zst.gpg");
    let mut command = fixture.command_env("GNUPGHOME", &home);
    let output = command
        .args([
            "--sign-key",
            &key,
            "export",
            "0001",
            "--out",
            bundle.to_str().unwrap(),
            "--encrypt-to",
            &key,
            "--sign",
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "export failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let target = Fixture::new();
    let mut command = target.command_env("GNUPGHOME", &home);
    let output = command
        .args(["import", bundle.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "import failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(target.generation_dir("0001/manifest.json").is_file());
}

#[test]
fn detached_signatures_are_verified() {
    if !gpg_available() {
        return;
    }
    let fixture = Fixture::new();
    let home = fixture.scratch_path("gnupg");
    fs::create_dir_all(&home).unwrap();
    fs::set_permissions(&home, fs::Permissions::from_mode(0o700)).unwrap();
    let status = Command::new("gpg")
        .env("GNUPGHOME", &home)
        .args([
            "--batch",
            "--pinentry-mode",
            "loopback",
            "--passphrase",
            "",
            "--quick-generate-key",
            "x test <x@test.invalid>",
            "default",
            "default",
            "never",
        ])
        .output()
        .unwrap();
    assert!(status.status.success());
    let key = Command::new("gpg")
        .env("GNUPGHOME", &home)
        .args(["--batch", "--with-colons", "--list-keys", "x@test.invalid"])
        .output()
        .unwrap();
    let key = String::from_utf8_lossy(&key.stdout)
        .lines()
        .find(|line| line.starts_with("fpr:"))
        .and_then(|line| line.split(':').nth(9))
        .expect("fingerprint")
        .to_string();

    fixture.run_ok(&["new", "--reason", "install"]);
    let bundle = fixture.scratch_path("signed.tar.gz");
    let mut command = fixture.command_env("GNUPGHOME", &home);
    let output = command
        .args([
            "--sign-key",
            &key,
            "export",
            "0001",
            "--out",
            bundle.to_str().unwrap(),
            "--sign",
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "signed export failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(fixture.scratch_path("signed.tar.gz.sig").is_file());

    let target = Fixture::new();
    let mut command = target.command_env("GNUPGHOME", &home);
    let output = command
        .args(["import", bundle.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "signed import failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(target.generation_dir("0001/manifest.json").is_file());
    let _ = stdout(&output);
}

fn gpg_available() -> bool {
    Command::new("gpg")
        .arg("--version")
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
}

#[test]
fn imports_plain_tar_bundles() {
    let fixture = Fixture::new();
    fixture.run_ok(&["new", "--reason", "install"]);
    let meta = fixture.scratch_path("meta.tar.gz");
    fixture.run_ok(&["export", "0001", "--out", meta.to_str().unwrap()]);
    let extracted = fixture.scratch_path("plain");
    fs::create_dir_all(&extracted).unwrap();
    assert!(
        Command::new("tar")
            .args([
                "-xzf",
                meta.to_str().unwrap(),
                "-C",
                extracted.to_str().unwrap()
            ])
            .status()
            .unwrap()
            .success()
    );
    let plain = fixture.scratch_path("plain.tar");
    assert!(
        Command::new("tar")
            .args([
                "-cf",
                plain.to_str().unwrap(),
                "-C",
                extracted.to_str().unwrap(),
                "."
            ])
            .status()
            .unwrap()
            .success()
    );
    let target = Fixture::new();
    target.run_ok(&["import", plain.to_str().unwrap()]);
    assert!(target.generation_dir("0001/manifest.json").is_file());
}

#[test]
fn export_defaults_to_the_working_directory() {
    let fixture = Fixture::new();
    fixture.run_ok(&["new", "--reason", "install"]);
    fixture.run_ok(&["export", "0001"]);
    let bundle = fs::read_dir(&fixture.scratch)
        .unwrap()
        .flatten()
        .find(|entry| {
            entry
                .file_name()
                .to_string_lossy()
                .starts_with("x-gen-0001-")
        });
    assert!(bundle.is_some());
}
