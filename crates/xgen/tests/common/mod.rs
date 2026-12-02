#![allow(dead_code)]

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Output;

use assert_cmd::Command;
use tempfile::TempDir;

pub struct Fixture {
    pub dir: TempDir,
    pub root: PathBuf,
    pub state: PathBuf,
    pub snapshots: PathBuf,
    pub boot: PathBuf,
    pub packages: PathBuf,
    pub services: PathBuf,
    pub scratch: PathBuf,
}

impl Fixture {
    pub fn new() -> Self {
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.tmp/tests");
        fs::create_dir_all(&base).expect("create test temp root");
        let dir = tempfile::Builder::new()
            .prefix("case-")
            .tempdir_in(&base)
            .expect("create fixture");
        let root = dir.path().join("root");
        let state = dir.path().join("state");
        let snapshots = dir.path().join("snapshots");
        let boot = root.join("boot");
        let scratch = dir.path().join("scratch");
        for path in [
            root.join("etc"),
            root.join("var/lib/pacman"),
            root.join("var/lib/xpm"),
            root.join("home/user/.local/state/x/migrations"),
            root.join("usr/lib/modules/6.9.0-test"),
            boot.join("loader/entries"),
            boot.join("grub"),
            state.clone(),
            snapshots.clone(),
            scratch.clone(),
        ] {
            fs::create_dir_all(path).expect("create fixture directory");
        }
        write(&root.join("etc/hostname"), "testhost\n");
        write(&root.join("etc/app.conf"), "v1\n");
        write(&boot.join("vmlinuz-linux"), "kernel\n");
        write(&boot.join("initramfs-linux.img"), "initrd\n");
        let packages = dir.path().join("packages.tsv");
        write(&packages, "foo 1.0-1\nbar 2.0-1\n");
        let services = dir.path().join("services.txt");
        write(&services, "sshd.service\n");
        Self {
            dir,
            root,
            state,
            snapshots,
            boot,
            packages,
            services,
            scratch,
        }
    }

    pub fn command(&self) -> Command {
        let mut command = Command::cargo_bin("xgen").expect("xgen binary");
        command
            .current_dir(&self.scratch)
            .env("NO_COLOR", "1")
            .env("XGEN_TMPDIR", self.dir.path().join("tmp"))
            .arg("--backend")
            .arg("dir")
            .arg("--root")
            .arg(&self.root)
            .arg("--state")
            .arg(&self.state)
            .arg("--snapshots")
            .arg(&self.snapshots)
            .arg("--boot-dir")
            .arg(&self.boot)
            .arg("--packages-file")
            .arg(&self.packages)
            .arg("--services-file")
            .arg(&self.services)
            .arg("--kernel-release")
            .arg("6.9.0-test")
            .arg("--tooling-version")
            .arg("test")
            .arg("--timestamp")
            .arg("20260101000000")
            .arg("--temp-dir")
            .arg(self.dir.path().join("tmp"));
        fs::create_dir_all(self.dir.path().join("tmp")).expect("create fixture temp dir");
        command
    }

    pub fn command_env(&self, key: &str, value: impl AsRef<std::ffi::OsStr>) -> Command {
        let mut command = self.command();
        command.env(key, value);
        command
    }

    pub fn run(&self, args: &[&str]) -> Output {
        self.command().args(args).output().expect("run xgen")
    }

    pub fn run_ok(&self, args: &[&str]) -> Output {
        let output = self.run(args);
        assert!(
            output.status.success(),
            "xgen {:?} failed\nstdout:\n{}\nstderr:\n{}",
            args,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        output
    }

    pub fn run_ok_os(&self, args: &[OsString]) -> Output {
        let output = self.command().args(args).output().expect("run xgen");
        assert!(
            output.status.success(),
            "xgen failed\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        output
    }

    pub fn run_err(&self, args: &[&str]) -> Output {
        let output = self.run(args);
        assert!(
            !output.status.success(),
            "xgen {:?} unexpectedly succeeded\nstdout:\n{}",
            args,
            String::from_utf8_lossy(&output.stdout)
        );
        output
    }

    pub fn write(&self, relative: &str, contents: &str) {
        write(&self.dir.path().join(relative), contents);
    }

    pub fn read(&self, relative: &str) -> String {
        fs::read_to_string(self.dir.path().join(relative)).expect("read fixture file")
    }

    pub fn generation_dir(&self, id: &str) -> PathBuf {
        self.state.join("generations").join(id)
    }

    pub fn manifest(&self, id: &str) -> serde_json::Value {
        let path = self.generation_dir(id).join("manifest.json");
        serde_json::from_str(&fs::read_to_string(path).expect("read manifest"))
            .expect("parse manifest")
    }

    pub fn add_kernel(&self, pkgbase: &str, release: &str) {
        let modules = self.root.join("usr/lib/modules").join(release);
        fs::create_dir_all(&modules).expect("create modules dir");
        write(&modules.join("pkgbase"), &format!("{pkgbase}\n"));
        write(
            &self.boot.join(format!("vmlinuz-{pkgbase}")),
            &format!("kernel-{pkgbase}\n"),
        );
        write(
            &self.boot.join(format!("initramfs-{pkgbase}.img")),
            &format!("initrd-{pkgbase}\n"),
        );
    }

    pub fn set_running_dirs(&self) {
        fs::write(
            self.boot.join("loader/loader.conf"),
            "default x.conf\ntimeout 5\n",
        )
        .expect("write loader");
    }

    pub fn scratch_path(&self, name: &str) -> PathBuf {
        self.scratch.join(name)
    }
}

pub fn write(path: &Path, contents: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create parent");
    }
    fs::write(path, contents).expect("write fixture file");
}

pub fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

pub fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

pub fn contains(haystack: &str, needle: &str) -> bool {
    haystack.contains(needle)
}
