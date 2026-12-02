mod common;

use std::fs;

use common::{Fixture, stdout};

#[test]
fn writes_systemd_boot_and_grub_entries() {
    let fixture = Fixture::new();
    fixture.set_running_dirs();
    let output = fixture.run_ok(&[
        "--boot",
        "on",
        "--live-subvol",
        "/@",
        "new",
        "--reason",
        "install",
        "--label",
        "first",
    ]);
    assert_eq!(stdout(&output).trim(), "0001");

    let entry = fs::read_to_string(fixture.boot.join("loader/entries/x-gen-0001.conf")).unwrap();
    assert!(entry.contains("title   X Linux (gen 0001, install)"));
    assert!(entry.contains("linux   /vmlinuz-linux"));
    assert!(entry.contains("initrd  /initramfs-linux.img"));
    assert!(entry.contains("rootflags=subvol=/@"));
    assert!(fixture.boot.join("loader/entries/x.conf").is_file());
    let rescue = fs::read_to_string(fixture.boot.join("loader/entries/x-rescue.conf")).unwrap();
    assert!(rescue.contains("systemd.unit=rescue.target"));

    let loader = fs::read_to_string(fixture.boot.join("loader/loader.conf")).unwrap();
    assert!(loader.contains("default x-gen-0001.conf"));
    let grub = fs::read_to_string(fixture.boot.join("grub/custom.cfg")).unwrap();
    assert!(grub.contains("menuentry \"X Linux (gen 0001, install)\" --id x-gen-0001"));
    assert!(grub.contains("set default=x-gen-0001"));
    assert!(grub.contains("--id x-rescue"));
}

#[test]
fn frozen_generations_use_shared_archived_kernels() {
    let fixture = Fixture::new();
    fixture.set_running_dirs();
    fixture.run_ok(&[
        "--boot",
        "on",
        "--live-subvol",
        "/@",
        "new",
        "--reason",
        "install",
    ]);
    let output = fixture.run_ok(&[
        "--boot",
        "on",
        "--running",
        "0001",
        "new",
        "--reason",
        "upgrade",
    ]);
    assert_eq!(stdout(&output).trim(), "0002");

    let entry = fs::read_to_string(fixture.boot.join("loader/entries/x-gen-0002.conf")).unwrap();
    assert!(entry.contains("/x/kernels/default-"));
    assert!(entry.contains("/vmlinuz-linux"));
    let copies = fs::read_dir(fixture.boot.join("x/kernels"))
        .unwrap()
        .count();
    assert_eq!(copies, 1);
    let loader = fs::read_to_string(fixture.boot.join("loader/loader.conf")).unwrap();
    assert!(loader.contains("default x-gen-0002.conf"));
    let grub = fs::read_to_string(fixture.boot.join("grub/custom.cfg")).unwrap();
    assert!(grub.contains("set default=x-gen-0002"));
}

#[test]
fn multikernel_generations_get_one_entry_per_kernel() {
    let fixture = Fixture::new();
    fixture.set_running_dirs();
    fixture.add_kernel("linux", "6.9.0-test");
    fixture.add_kernel("linux-lts", "6.6.0-test");
    fixture.run_ok(&[
        "--boot",
        "on",
        "--live-subvol",
        "/fake/0001",
        "new",
        "--reason",
        "install",
    ]);
    let kernels = fs::read_to_string(fixture.generation_dir("0001/boot/kernels.tsv")).unwrap();
    assert_eq!(kernels.lines().count(), 2);
    assert!(kernels.contains("linux\t6.9.0-test\tvmlinuz-linux\tinitramfs-linux.img"));
    assert!(kernels.contains("linux-lts\t6.6.0-test\tvmlinuz-linux-lts\tinitramfs-linux-lts.img"));

    let primary = fs::read_to_string(fixture.boot.join("loader/entries/x-gen-0001.conf")).unwrap();
    assert!(primary.contains("linux   /vmlinuz-linux"));
    let lts = fs::read_to_string(
        fixture
            .boot
            .join("loader/entries/x-gen-0001-linux-lts.conf"),
    )
    .unwrap();
    assert!(lts.contains("linux   /vmlinuz-linux-lts"));
    assert!(lts.contains("initrd  /initramfs-linux-lts.img"));

    fixture.run_ok(&[
        "--boot",
        "on",
        "--running",
        "0001",
        "new",
        "--reason",
        "upgrade",
    ]);
    let primary = fs::read_to_string(fixture.boot.join("loader/entries/x-gen-0002.conf")).unwrap();
    assert!(primary.contains("/x/kernels/linux-"));
    let lts = fs::read_to_string(
        fixture
            .boot
            .join("loader/entries/x-gen-0002-linux-lts.conf"),
    )
    .unwrap();
    assert!(lts.contains("/x/kernels/linux-lts-"));
    let grub = fs::read_to_string(fixture.boot.join("grub/custom.cfg")).unwrap();
    assert!(grub.contains("--id x-gen-0002 "));
    assert!(grub.contains("--id x-gen-0002-linux-lts"));
}

#[test]
fn boot_keep_limits_the_menu_but_keeps_running_and_default() {
    let fixture = Fixture::new();
    fixture.set_running_dirs();
    fixture.run_ok(&[
        "--boot",
        "on",
        "--boot-keep",
        "2",
        "--live-subvol",
        "/@",
        "new",
        "--reason",
        "install",
    ]);
    for running in ["0001", "0002", "0003"] {
        fixture.run_ok(&[
            "--boot",
            "on",
            "--boot-keep",
            "2",
            "--running",
            running,
            "new",
            "--reason",
            "manual",
        ]);
    }
    assert!(!fixture.boot.join("loader/entries/x-gen-0001.conf").exists());
    assert!(!fixture.boot.join("loader/entries/x-gen-0002.conf").exists());
    assert!(fixture.boot.join("loader/entries/x-gen-0003.conf").exists());
    assert!(fixture.boot.join("loader/entries/x-gen-0004.conf").exists());
}

#[test]
fn boot_reports_when_not_managed() {
    let fixture = Fixture::new();
    let output = fixture.run_ok(&["boot"]);
    assert!(stdout(&output).contains("not managed"));
    assert!(
        fixture
            .boot
            .join("loader/entries")
            .read_dir()
            .unwrap()
            .next()
            .is_none()
    );
}

#[test]
fn prune_removes_boot_entries() {
    let fixture = Fixture::new();
    fixture.set_running_dirs();
    fixture.run_ok(&[
        "--boot",
        "on",
        "--live-subvol",
        "/@",
        "new",
        "--reason",
        "install",
    ]);
    fixture.run_ok(&[
        "--boot",
        "on",
        "--running",
        "0001",
        "new",
        "--reason",
        "manual",
    ]);
    fixture.run_ok(&[
        "--boot",
        "on",
        "--running",
        "0002",
        "new",
        "--reason",
        "manual",
    ]);
    fixture.run_ok(&["--boot", "on", "--running", "0003", "--keep", "0", "prune"]);
    assert!(!fixture.boot.join("loader/entries/x-gen-0001.conf").exists());
    assert!(fixture.boot.join("loader/entries/x-gen-0003.conf").exists());
}

#[test]
fn grub_only_layout_is_written() {
    let fixture = Fixture::new();
    fixture.set_running_dirs();
    fs::remove_dir_all(fixture.boot.join("loader")).unwrap();
    fixture.run_ok(&[
        "--boot",
        "on",
        "--live-subvol",
        "/@",
        "new",
        "--reason",
        "install",
    ]);
    assert!(fixture.boot.join("grub/custom.cfg").is_file());
    assert!(!fixture.boot.join("loader").exists());
}

#[test]
fn systemd_boot_only_layout_is_written() {
    let fixture = Fixture::new();
    fixture.set_running_dirs();
    fs::remove_dir_all(fixture.boot.join("grub")).unwrap();
    fixture.run_ok(&[
        "--boot",
        "on",
        "--live-subvol",
        "/@",
        "new",
        "--reason",
        "install",
    ]);
    assert!(
        fixture
            .boot
            .join("loader/entries/x-gen-0001.conf")
            .is_file()
    );
    assert!(fixture.boot.join("loader/entries/x-rescue.conf").is_file());
    assert!(!fixture.boot.join("grub/custom.cfg").exists());
}
