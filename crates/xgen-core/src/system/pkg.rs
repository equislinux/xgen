//! Package backend selection and transactional operations.

use std::ffi::OsString;

use crate::Engine;
use crate::config::PkgBackendChoice;
use crate::error::{Result, XgenError};
use crate::util;

pub(super) fn pkg_backend(engine: &Engine) -> &'static str {
    match engine.config().pkg_backend {
        PkgBackendChoice::Pacman => {
            if util::command_exists("pacman") {
                "pacman"
            } else {
                "none"
            }
        }
        PkgBackendChoice::Xpm => {
            if util::command_exists("xpm") {
                "xpm"
            } else {
                "none"
            }
        }
        PkgBackendChoice::Auto => {
            if util::command_exists("xpm") && engine.config().pkg_xpm_db.join("local").is_dir() {
                "xpm"
            } else if util::command_exists("pacman") {
                "pacman"
            } else {
                "none"
            }
        }
    }
}

pub(super) fn install_packages(engine: &Engine, packages: &[String]) -> Result<()> {
    match pkg_backend(engine) {
        "xpm" => {
            let mut args: Vec<OsString> = Vec::new();
            if engine.config().pkg_no_alpm_hooks {
                args.push(OsString::from("--no-alpm-hooks"));
            }
            args.extend(util::os_args(["install", "--needed", "--no-confirm"]));
            args.extend(packages.iter().map(OsString::from));
            util::run_privileged_env("xpm", &args, &package_env(engine))?;
            Ok(())
        }
        "pacman" => {
            let mut args = util::os_args(["-S", "--needed", "--noconfirm"]);
            args.extend(packages.iter().map(OsString::from));
            util::run_privileged_env("pacman", &args, &package_env(engine))?;
            Ok(())
        }
        _ => Err(XgenError::msg("no package manager (xpm/pacman) found")),
    }
}

pub(super) fn remove_packages(engine: &Engine, packages: &[String]) -> Result<()> {
    match pkg_backend(engine) {
        "xpm" => {
            let mut args: Vec<OsString> = Vec::new();
            if engine.config().pkg_no_alpm_hooks {
                args.push(OsString::from("--no-alpm-hooks"));
            }
            args.extend(util::os_args([
                "remove",
                "--no-confirm",
                "--recursive",
                "--nosave",
            ]));
            args.extend(packages.iter().map(OsString::from));
            util::run_privileged_env("xpm", &args, &package_env(engine))?;
            Ok(())
        }
        "pacman" => {
            let mut args = util::os_args(["-Rns", "--noconfirm"]);
            args.extend(packages.iter().map(OsString::from));
            util::run_privileged_env("pacman", &args, &package_env(engine))?;
            Ok(())
        }
        _ => Err(XgenError::msg("no package manager (xpm/pacman) found")),
    }
}

fn package_env(engine: &Engine) -> Vec<(&'static str, String)> {
    if engine.config().skip {
        vec![("X_GEN_SKIP", "1".to_string())]
    } else {
        Vec::new()
    }
}
