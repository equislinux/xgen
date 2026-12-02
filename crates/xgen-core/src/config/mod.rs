//! Runtime configuration.

mod choices;

pub use choices::{BackendChoice, BootChoice, PkgBackendChoice};

use std::fmt;
use std::path::{Path, PathBuf};

use crate::id::GenerationId;
use crate::util;

#[derive(Clone)]
pub struct Config {
    pub root: PathBuf,
    pub state: PathBuf,
    pub generations: PathBuf,
    pub current_file: PathBuf,
    pub snapshots: PathBuf,
    pub subvol_prefix: Option<String>,
    pub backend: BackendChoice,
    pub boot: BootChoice,
    pub boot_dir: PathBuf,
    pub boot_keep: usize,
    pub cmdline: Option<String>,
    pub live_subvol: Option<String>,
    pub running: Option<String>,
    pub sign_key: Option<String>,
    pub passphrase: Option<String>,
    pub keep: usize,
    pub qgroup: Option<String>,
    pub force: bool,
    pub timestamp: Option<String>,
    pub packages_file: Option<PathBuf>,
    pub services_file: Option<PathBuf>,
    pub system_packages: Option<PathBuf>,
    pub system_services: Option<PathBuf>,
    pub kernel_release: Option<String>,
    pub tooling_version: Option<String>,
    pub user_state_dir: Option<PathBuf>,
    pub x_bin: Option<PathBuf>,
    pub dry_run: bool,
    pub skip: bool,
    pub temp_dir: Option<PathBuf>,
    pub pkg_backend: PkgBackendChoice,
    pub pkg_xpm_db: PathBuf,
    pub pkg_pacman_db: PathBuf,
    pub pkg_no_alpm_hooks: bool,
}

impl Config {
    pub fn new(root: PathBuf, state: PathBuf, snapshots: PathBuf) -> Self {
        Self {
            generations: state.join("generations"),
            current_file: state.join("current"),
            root,
            state,
            snapshots,
            subvol_prefix: None,
            backend: BackendChoice::Auto,
            boot: BootChoice::Auto,
            boot_dir: PathBuf::from("/boot"),
            boot_keep: 0,
            cmdline: None,
            live_subvol: None,
            running: None,
            sign_key: None,
            passphrase: None,
            keep: 5,
            qgroup: None,
            force: false,
            timestamp: None,
            packages_file: None,
            services_file: None,
            system_packages: None,
            system_services: None,
            kernel_release: None,
            tooling_version: None,
            user_state_dir: None,
            x_bin: None,
            dry_run: false,
            skip: false,
            temp_dir: None,
            pkg_backend: PkgBackendChoice::Auto,
            pkg_xpm_db: PathBuf::from("/var/lib/xpm"),
            pkg_pacman_db: PathBuf::from("/var/lib/pacman"),
            pkg_no_alpm_hooks: false,
        }
    }

    pub fn pending_file(&self) -> PathBuf {
        self.state.join("pending")
    }

    pub fn gen_dir(&self, id: &GenerationId) -> PathBuf {
        self.generations.join(id.as_str())
    }

    pub fn manifest_path(&self, id: &GenerationId) -> PathBuf {
        self.gen_dir(id).join("manifest.json")
    }

    pub fn snapshot_path(&self, id: &GenerationId) -> PathBuf {
        self.snapshots.join(id.as_str())
    }

    pub fn backup_stamp(&self) -> String {
        self.timestamp
            .clone()
            .unwrap_or_else(util::now_backup_stamp)
    }

    pub fn temp_dir_path(&self) -> PathBuf {
        self.temp_dir.clone().unwrap_or_else(std::env::temp_dir)
    }

    pub fn root_device(&self) -> Option<String> {
        let args = vec![
            std::ffi::OsString::from("-n"),
            std::ffi::OsString::from("-o"),
            std::ffi::OsString::from("SOURCE"),
            std::ffi::OsString::from("-T"),
            self.root.as_os_str().to_os_string(),
        ];
        let output = util::run_command("findmnt", &args).ok()?;
        if !output.status.success() {
            return None;
        }
        let text = String::from_utf8_lossy(&output.stdout);
        let source = text.lines().next()?.trim();
        if source.is_empty() {
            return None;
        }
        Some(strip_brackets(source))
    }
}

impl fmt::Debug for Config {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Config")
            .field("root", &self.root)
            .field("state", &self.state)
            .field("generations", &self.generations)
            .field("current_file", &self.current_file)
            .field("snapshots", &self.snapshots)
            .field("backend", &self.backend)
            .field("boot", &self.boot)
            .field("boot_dir", &self.boot_dir)
            .field("boot_keep", &self.boot_keep)
            .field("running", &self.running)
            .field(
                "passphrase",
                &self.passphrase.as_ref().map(|_| "<redacted>"),
            )
            .field("keep", &self.keep)
            .field("dry_run", &self.dry_run)
            .finish_non_exhaustive()
    }
}

fn strip_brackets(value: &str) -> String {
    match (value.rfind('['), value.ends_with(']')) {
        (Some(index), true) => value[..index].to_string(),
        _ => value.to_string(),
    }
}

pub fn state_defaults() -> (PathBuf, PathBuf) {
    (PathBuf::from("/"), PathBuf::from("/var/lib/x"))
}

pub fn ensure_within(path: &Path, base: &Path) -> bool {
    path.starts_with(base)
}

#[cfg(test)]
#[path = "tests/config.rs"]
mod tests;
