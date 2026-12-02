//! Flag/environment to core configuration mapping.

use std::path::PathBuf;

use anyhow::Result;
use xgen_core::config::Config;
use xgen_core::home::HomeConfig;

use crate::cli::{GlobalArgs, HomeGlobalArgs};

pub(super) fn build(globals: &GlobalArgs) -> Result<Config> {
    let mut config = Config::new(
        globals.root.clone(),
        globals.state.clone(),
        globals.snapshots.clone(),
    );
    if let Some(generations) = &globals.generations_dir {
        config.generations = generations.clone();
    }
    if let Some(current) = &globals.current_file {
        config.current_file = current.clone();
    }
    config.subvol_prefix = globals.subvol_prefix.clone();
    config.backend = globals.backend.parse()?;
    config.boot = globals.boot.parse()?;
    config.boot_dir = globals.boot_dir.clone();
    config.boot_keep = globals.boot_keep;
    config.cmdline = globals.cmdline.clone();
    config.live_subvol = globals.live_subvol.clone();
    config.running = globals.running.clone();
    config.sign_key = globals.sign_key.clone();
    config.passphrase = globals.passphrase.clone();
    config.keep = globals.keep;
    config.qgroup = globals.qgroup.clone();
    config.timestamp = globals.timestamp.clone();
    config.packages_file = globals.packages_file.clone();
    config.services_file = globals.services_file.clone();
    config.system_packages = globals.system_packages.clone();
    config.system_services = globals.system_services.clone();
    config.kernel_release = globals.kernel_release.clone();
    config.tooling_version = globals.tooling_version.clone();
    config.user_state_dir = globals.user_state_dir.clone();
    config.x_bin = globals.x_bin.clone();
    config.dry_run = globals.dry_run;
    config.skip = globals.skip;
    config.temp_dir = globals.temp_dir.clone();
    config.pkg_backend = globals.pkg_backend.parse()?;
    config.pkg_xpm_db = globals.pkg_xpm_db.clone();
    config.pkg_pacman_db = globals.pkg_pacman_db.clone();
    config.pkg_no_alpm_hooks = globals.pkg_no_alpm_hooks;
    Ok(config)
}

pub(super) fn build_home(globals: &GlobalArgs) -> Result<HomeConfig> {
    build_home_from(&globals.home, globals)
}

fn build_home_from(home: &HomeGlobalArgs, globals: &GlobalArgs) -> Result<HomeConfig> {
    let home_dir = home
        .home
        .clone()
        .or_else(|| std::env::var_os("HOME").map(PathBuf::from))
        .ok_or_else(|| anyhow::anyhow!("HOME is not set; pass --home"))?;
    let state = home.home_state.clone().unwrap_or_else(|| {
        let data_home = std::env::var_os("XDG_DATA_HOME")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| home_dir.join(".local/share"));
        data_home.join("x/home-gens")
    });
    let mut config = HomeConfig::defaults(home_dir, state);
    if let Some(include) = &home.include {
        config.include = include
            .split_whitespace()
            .map(ToString::to_string)
            .collect();
    }
    if let Some(exclude) = &home.exclude {
        config.exclude = exclude
            .split_whitespace()
            .map(ToString::to_string)
            .collect();
    }
    config.keep = home.home_keep;
    config.timestamp = globals.timestamp.clone();
    config.skip = home.home_skip;
    Ok(config)
}
