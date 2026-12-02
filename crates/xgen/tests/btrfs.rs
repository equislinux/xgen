mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use assert_cmd::Command as XgenCommand;
use common::write;
use tempfile::TempDir;

#[test]
fn btrfs_round_trip() {
    if !is_root()
        || !command_ok("btrfs", &["--version"])
        || !command_ok("mkfs.btrfs", &["--version"])
        || !command_ok("losetup", &["--version"])
    {
        eprintln!("btrfs test skipped (requires root, btrfs-progs and losetup)");
        return;
    }
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.tmp/tests");
    fs::create_dir_all(&base).unwrap();
    let temp = tempfile::Builder::new()
        .prefix("btrfs-")
        .tempdir_in(&base)
        .unwrap();
    let mut sandbox = Sandbox::new(temp);
    sandbox.mount_fixture();
    let top = sandbox.top.clone();

    let root = top.join("@");
    let state = top.join("@xstate");
    let snapshots = top.join("@/.snapshots");
    let boot = root.join("boot");
    write(&root.join("etc/hostname"), "btrfs-host\n");
    write(&root.join("etc/app.conf"), "v1\n");
    write(
        &root.join("etc/fstab"),
        "UUID=fake / btrfs rw,noatime,subvolid=256,subvol=/@ 0 0\n",
    );
    write(
        &root.join("etc/default/grub"),
        "GRUB_CMDLINE_LINUX=\"root=UUID=fake rw rootflags=subvol=/@\"\n",
    );
    write(&root.join("usr/lib/modules/6.9.0-x/pkgbase"), "linux\n");
    write(&boot.join("vmlinuz-linux"), "kernel\n");
    write(&boot.join("initramfs-linux.img"), "initrd\n");
    write(
        &boot.join("loader/loader.conf"),
        "default x.conf\ntimeout 5\n",
    );
    let packages = top.join("packages.tsv");
    write(&packages, "foo 1.0-1\n");
    let services = top.join("services.txt");
    write(&services, "sshd.service\n");
    let temp_dir = top.join("tmp");
    fs::create_dir_all(&temp_dir).unwrap();

    let mk = || {
        base_command(
            &root, &state, &snapshots, &boot, &packages, &services, &temp_dir,
        )
    };

    let output = mk()
        .args(["--live-subvol", "/@", "new", "--reason", "install"])
        .output()
        .unwrap();
    assert_success(&output, "first generation");
    assert!(snapshots.join("0001").is_dir());
    assert!(boot.join("loader/entries/x-gen-0001.conf").is_file());

    let output = mk()
        .arg("--running")
        .arg("0001")
        .args(["new", "--reason", "upgrade"])
        .output()
        .unwrap();
    assert_success(&output, "second generation");
    assert!(snapshots.join("0002").is_dir());
    let manifest = fs::read_to_string(state.join("generations/0002/manifest.json")).unwrap();
    assert!(manifest.contains("\"/@snapshots/0002\""));

    let output = mk()
        .arg("--running")
        .arg("0001")
        .args(["rollback", "0002", "--no-safety"])
        .output()
        .unwrap();
    assert_success(&output, "rollback");
    assert!(state.join("pending").is_file());

    write(&root.join("etc/app.conf"), "v2-live\n");
    let output = mk()
        .args(["restore", "/etc/app.conf", "--from", "0002", "--dest"])
        .arg(root.join("etc/app.conf"))
        .output()
        .unwrap();
    assert_success(&output, "restore");
    assert_eq!(
        fs::read_to_string(root.join("etc/app.conf")).unwrap(),
        "v1\n"
    );

    let bundle = top.join("full.tar.gz");
    let output = mk()
        .args(["export", "0002", "--with-data", "--out"])
        .arg(&bundle)
        .output()
        .unwrap();
    assert_success(&output, "data export");

    let status = Command::new("btrfs")
        .arg("subvolume")
        .arg("delete")
        .arg(snapshots.join("0002"))
        .status()
        .unwrap();
    assert!(status.success());
    fs::remove_dir_all(state.join("generations/0002")).unwrap();

    let output = mk().arg("import").arg(&bundle).output().unwrap();
    assert_success(&output, "data import");
    assert!(snapshots.join("0002").is_dir());
    assert!(state.join("generations/0002/manifest.json").is_file());
    let readonly = Command::new("btrfs")
        .arg("property")
        .arg("get")
        .arg(snapshots.join("0002"))
        .arg("ro")
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&readonly.stdout).contains("ro=false"));

    let output = mk()
        .args(["quota", "init", "--limit", "1G"])
        .output()
        .unwrap();
    assert_success(&output, "quota init");
    sandbox.cleanup();
}

fn base_command(
    root: &Path,
    state: &Path,
    snapshots: &Path,
    boot: &Path,
    packages: &Path,
    services: &Path,
    temp_dir: &Path,
) -> XgenCommand {
    let mut command = XgenCommand::cargo_bin("xgen").unwrap();
    command
        .env("NO_COLOR", "1")
        .env("XGEN_TMPDIR", temp_dir)
        .arg("--backend")
        .arg("btrfs")
        .arg("--root")
        .arg(root)
        .arg("--state")
        .arg(state)
        .arg("--snapshots")
        .arg(snapshots)
        .arg("--boot")
        .arg("on")
        .arg("--boot-dir")
        .arg(boot)
        .arg("--packages-file")
        .arg(packages)
        .arg("--services-file")
        .arg(services)
        .arg("--kernel-release")
        .arg("6.9.0-x")
        .arg("--tooling-version")
        .arg("test")
        .arg("--cmdline")
        .arg("root=UUID=fake rw rootflags=subvol=/@")
        .arg("--temp-dir")
        .arg(temp_dir);
    command
}

fn assert_success(output: &Output, label: &str) {
    assert!(
        output.status.success(),
        "{label} failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

fn command_ok(program: &str, args: &[&str]) -> bool {
    Command::new(program)
        .args(args)
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
}

fn is_root() -> bool {
    Command::new("id")
        .arg("-u")
        .output()
        .map(|output| String::from_utf8_lossy(&output.stdout).trim() == "0")
        .unwrap_or(false)
}

struct Sandbox {
    temp: Option<TempDir>,
    top: PathBuf,
    loop_device: Option<String>,
}

impl Sandbox {
    fn new(temp: TempDir) -> Self {
        Self {
            top: temp.path().join("top"),
            temp: Some(temp),
            loop_device: None,
        }
    }

    fn mount_fixture(&mut self) {
        let image = self.temp.as_ref().unwrap().path().join("disk.img");
        assert!(
            Command::new("truncate")
                .args(["-s", "512M"])
                .arg(&image)
                .status()
                .unwrap()
                .success()
        );
        let output = Command::new("losetup")
            .args(["--find", "--show"])
            .arg(&image)
            .output()
            .unwrap();
        assert!(output.status.success());
        let device = String::from_utf8_lossy(&output.stdout).trim().to_string();
        self.loop_device = Some(device.clone());
        assert!(
            Command::new("mkfs.btrfs")
                .args(["-f", "-q"])
                .arg(&device)
                .status()
                .unwrap()
                .success()
        );
        fs::create_dir_all(&self.top).unwrap();
        assert!(
            Command::new("mount")
                .arg(&device)
                .arg(&self.top)
                .status()
                .unwrap()
                .success()
        );
        for subvolume in ["@", "@home", "@snapshots", "@xstate"] {
            assert!(
                Command::new("btrfs")
                    .arg("subvolume")
                    .arg("create")
                    .arg(self.top.join(subvolume))
                    .status()
                    .unwrap()
                    .success()
            );
        }
        fs::create_dir_all(self.top.join("@/.snapshots")).unwrap();
        fs::create_dir_all(self.top.join("@/home")).unwrap();
        for (subvolume, target) in [("@snapshots", "@/.snapshots"), ("@home", "@/home")] {
            assert!(
                Command::new("mount")
                    .arg("-o")
                    .arg(format!("subvol={subvolume}"))
                    .arg(&device)
                    .arg(self.top.join(target))
                    .status()
                    .unwrap()
                    .success()
            );
        }
    }

    fn cleanup(&mut self) {
        let top = self.top.clone();
        for target in ["@/.snapshots", "@/home", ""] {
            let path = if target.is_empty() {
                top.clone()
            } else {
                top.join(target)
            };
            let _ = Command::new("umount").arg(path).status();
        }
        if let Some(device) = self.loop_device.take() {
            let _ = Command::new("losetup").arg("-d").arg(&device).status();
        }
        self.temp.take();
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        if self.loop_device.is_some() {
            self.cleanup();
        }
    }
}
