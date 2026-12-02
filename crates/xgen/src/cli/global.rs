//! Global flag and environment surface.

use std::path::PathBuf;

use clap::Args;

#[derive(Args, Debug, Clone)]
pub struct GlobalArgs {
    /// Tree to snapshot (X_GEN_ROOT)
    #[arg(long, global = true, env = "X_GEN_ROOT", default_value = "/")]
    pub root: PathBuf,

    /// State root (X_GEN_STATE)
    #[arg(long, global = true, env = "X_GEN_STATE", default_value = "/var/lib/x")]
    pub state: PathBuf,

    /// Generation metadata directory (X_GEN_DIR, default STATE/generations)
    #[arg(long = "generations-dir", global = true, env = "X_GEN_DIR")]
    pub generations_dir: Option<PathBuf>,

    /// Default-boot id file (X_GEN_CURRENT, default STATE/current)
    #[arg(long = "current-file", global = true, env = "X_GEN_CURRENT")]
    pub current_file: Option<PathBuf>,

    /// Snapshot store (X_GEN_SNAPSHOTS)
    #[arg(
        long,
        global = true,
        env = "X_GEN_SNAPSHOTS",
        default_value = "/.snapshots"
    )]
    pub snapshots: PathBuf,

    /// In-filesystem path of the snapshot store (X_GEN_SUBVOL_PREFIX)
    #[arg(long = "subvol-prefix", global = true, env = "X_GEN_SUBVOL_PREFIX")]
    pub subvol_prefix: Option<String>,

    /// Backend: auto, btrfs, dir or off (X_GEN_BACKEND)
    #[arg(
        long,
        global = true,
        env = "X_GEN_BACKEND",
        default_value = "auto",
        value_parser = ["auto", "btrfs", "dir", "off"]
    )]
    pub backend: String,

    /// Boot entry management: auto, on or off (X_GEN_BOOT)
    #[arg(
        long,
        global = true,
        env = "X_GEN_BOOT",
        default_value = "auto",
        value_parser = ["auto", "on", "off"]
    )]
    pub boot: String,

    /// Boot/ESP directory (X_GEN_BOOT_DIR)
    #[arg(
        long = "boot-dir",
        global = true,
        env = "X_GEN_BOOT_DIR",
        default_value = "/boot"
    )]
    pub boot_dir: PathBuf,

    /// Generations kept in the boot menu, 0 keeps all (X_GEN_BOOT_KEEP)
    #[arg(
        long = "boot-keep",
        global = true,
        env = "X_GEN_BOOT_KEEP",
        default_value_t = 0
    )]
    pub boot_keep: usize,

    /// Kernel cmdline recorded in manifests (X_GEN_CMDLINE)
    #[arg(long = "cmdline", global = true, env = "X_GEN_CMDLINE")]
    pub cmdline: Option<String>,

    /// Subvolume mounted as the live generation (X_GEN_LIVE_SUBVOL)
    #[arg(long = "live-subvol", global = true, env = "X_GEN_LIVE_SUBVOL")]
    pub live_subvol: Option<String>,

    /// Running generation id override (X_GEN_RUNNING)
    #[arg(long, global = true, env = "X_GEN_RUNNING")]
    pub running: Option<String>,

    /// GPG key used for export signing (X_GEN_SIGN_KEY)
    #[arg(long = "sign-key", global = true, env = "X_GEN_SIGN_KEY")]
    pub sign_key: Option<String>,

    /// Passphrase for encrypted bundles (X_GEN_PASSPHRASE)
    #[arg(long, global = true, env = "X_GEN_PASSPHRASE", hide_env_values = true)]
    pub passphrase: Option<String>,

    /// Generations kept by prune (X_GEN_KEEP)
    #[arg(long, global = true, env = "X_GEN_KEEP", default_value_t = 5)]
    pub keep: usize,

    /// Exclusive btrfs quota limit (X_GEN_QGROUP)
    #[arg(long, global = true, env = "X_GEN_QGROUP")]
    pub qgroup: Option<String>,

    /// Package capture source file (X_GEN_PACKAGES_FILE)
    #[arg(long = "packages-file", global = true, env = "X_GEN_PACKAGES_FILE")]
    pub packages_file: Option<PathBuf>,

    /// Service capture source file (X_GEN_SERVICES_FILE)
    #[arg(long = "services-file", global = true, env = "X_GEN_SERVICES_FILE")]
    pub services_file: Option<PathBuf>,

    /// Installed packages source for plan/apply (X_GEN_SYSTEM_PACKAGES)
    #[arg(long = "system-packages", global = true, env = "X_GEN_SYSTEM_PACKAGES")]
    pub system_packages: Option<PathBuf>,

    /// Enabled services source for plan/apply (X_GEN_SYSTEM_SERVICES)
    #[arg(long = "system-services", global = true, env = "X_GEN_SYSTEM_SERVICES")]
    pub system_services: Option<PathBuf>,

    /// Kernel release override (X_GEN_KERNEL_RELEASE)
    #[arg(long = "kernel-release", global = true, env = "X_GEN_KERNEL_RELEASE")]
    pub kernel_release: Option<String>,

    /// x-scripts version override (X_GEN_TOOLING_VERSION)
    #[arg(long = "tooling-version", global = true, env = "X_GEN_TOOLING_VERSION")]
    pub tooling_version: Option<String>,

    /// User state directory for themes (X_STATE_DIR)
    #[arg(long = "user-state-dir", global = true, env = "X_STATE_DIR")]
    pub user_state_dir: Option<PathBuf>,

    /// x CLI directory for theme application (X_BIN)
    #[arg(long = "x-bin", global = true, env = "X_BIN")]
    pub x_bin: Option<PathBuf>,

    /// Backup timestamp suffix override (X_TS)
    #[arg(long = "timestamp", global = true, env = "X_TS")]
    pub timestamp: Option<String>,

    /// Disable automatic generations (X_GEN_SKIP)
    #[arg(long, global = true, env = "X_GEN_SKIP")]
    pub skip: bool,

    /// Dry-run mode for apply (X_DRY_RUN)
    #[arg(long = "dry-run", global = true, env = "X_DRY_RUN")]
    pub dry_run: bool,

    /// Temporary directory (XGEN_TMPDIR)
    #[arg(long = "temp-dir", global = true, env = "XGEN_TMPDIR")]
    pub temp_dir: Option<PathBuf>,

    /// Package backend: auto, xpm or pacman (X_PKG_BACKEND)
    #[arg(
        long = "pkg-backend",
        global = true,
        env = "X_PKG_BACKEND",
        default_value = "auto",
        value_parser = ["auto", "xpm", "pacman"]
    )]
    pub pkg_backend: String,

    /// xpm database root (X_PKG_XPM_DB)
    #[arg(
        long = "pkg-xpm-db",
        global = true,
        env = "X_PKG_XPM_DB",
        default_value = "/var/lib/xpm"
    )]
    pub pkg_xpm_db: PathBuf,

    /// pacman database root (X_PKG_PACMAN_DB)
    #[arg(
        long = "pkg-pacman-db",
        global = true,
        env = "X_PKG_PACMAN_DB",
        default_value = "/var/lib/pacman"
    )]
    pub pkg_pacman_db: PathBuf,

    /// Pass --no-alpm-hooks to xpm (X_PKG_NO_ALPM_HOOKS)
    #[arg(long = "pkg-no-alpm-hooks", global = true, env = "X_PKG_NO_ALPM_HOOKS")]
    pub pkg_no_alpm_hooks: bool,

    /// Disable colored output (NO_COLOR is also honored)
    #[arg(long = "no-color", global = true)]
    pub no_color: bool,

    #[command(flatten)]
    pub home: HomeGlobalArgs,
}

#[derive(Args, Debug, Clone)]
pub struct HomeGlobalArgs {
    /// Home generation store (X_HGEN_STATE)
    #[arg(long = "home-state", global = true, env = "X_HGEN_STATE")]
    pub home_state: Option<PathBuf>,
    /// Home to capture (X_HGEN_HOME)
    #[arg(long = "home", global = true, env = "X_HGEN_HOME")]
    pub home: Option<PathBuf>,
    /// Space-separated relative paths to capture (X_HGEN_INCLUDE)
    #[arg(long = "include", global = true, env = "X_HGEN_INCLUDE")]
    pub include: Option<String>,
    /// Space-separated directory names to skip (X_HGEN_EXCLUDE)
    #[arg(long = "exclude", global = true, env = "X_HGEN_EXCLUDE")]
    pub exclude: Option<String>,
    /// Home generations kept by prune (X_HGEN_KEEP)
    #[arg(
        long = "home-keep",
        global = true,
        env = "X_HGEN_KEEP",
        default_value_t = 10
    )]
    pub home_keep: usize,
    /// Disable automatic home generations (X_HGEN_SKIP)
    #[arg(long = "home-skip", global = true, env = "X_HGEN_SKIP")]
    pub home_skip: bool,
}
