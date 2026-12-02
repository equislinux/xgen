//! Current system state used by plan and apply.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::Engine;
use crate::capture;
use crate::error::Result;
use crate::util;

pub(super) fn current_hostname(engine: &Engine) -> String {
    util::read_first_line(&engine.config().root.join("etc/hostname")).unwrap_or_default()
}

pub(super) fn current_timezone(engine: &Engine) -> String {
    let path = engine.config().root.join("etc/localtime");
    let Ok(target) = fs::read_link(path) else {
        return String::new();
    };
    let target = target.to_string_lossy();
    target
        .rsplit_once("/zoneinfo/")
        .map_or_else(|| target.to_string(), |(_, rest)| rest.to_string())
}

pub(super) fn current_locale(engine: &Engine) -> String {
    let Ok(contents) = fs::read_to_string(engine.config().root.join("etc/locale.conf")) else {
        return String::new();
    };
    contents
        .lines()
        .find_map(|line| line.strip_prefix("LANG="))
        .map(ToString::to_string)
        .unwrap_or_default()
}

pub(super) fn current_theme(engine: &Engine) -> String {
    let state = engine.config().user_state_dir.clone().unwrap_or_else(|| {
        std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_default()
            .join(".local/state/x")
    });
    util::read_first_line(&state.join("theme")).unwrap_or_default()
}

pub(super) fn installed_packages(engine: &Engine) -> Result<BTreeSet<String>> {
    if let Some(path) = &engine.config().system_packages {
        return Ok(package_names(path));
    }
    let temp = engine.tempdir()?;
    let output = temp.path().join("packages.tsv");
    capture::capture_packages(engine, &output)?;
    Ok(package_names(&output))
}

pub(super) fn enabled_services(engine: &Engine) -> Result<BTreeSet<String>> {
    if let Some(path) = &engine.config().system_services {
        return Ok(service_names(path));
    }
    let temp = engine.tempdir()?;
    let output = temp.path().join("services.txt");
    capture::capture_services(engine, &output)?;
    Ok(service_names(&output))
}

fn package_names(path: &Path) -> BTreeSet<String> {
    fs::read_to_string(path)
        .map(|contents| {
            contents
                .lines()
                .filter_map(|line| line.split_whitespace().next().map(ToString::to_string))
                .collect()
        })
        .unwrap_or_default()
}

fn service_names(path: &Path) -> BTreeSet<String> {
    fs::read_to_string(path)
        .map(|contents| {
            contents
                .lines()
                .filter(|line| !line.is_empty())
                .map(ToString::to_string)
                .collect()
        })
        .unwrap_or_default()
}
