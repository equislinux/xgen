//! Shared boot directory maintenance.

use std::collections::HashSet;
use std::fs;
use std::path::Path;

use crate::error::{Result, XgenError};
use crate::util;

pub fn free_kib(path: &Path) -> Option<u64> {
    let output = util::run_command(
        "df",
        &[
            std::ffi::OsString::from("-Pk"),
            path.as_os_str().to_os_string(),
        ],
    )
    .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    text.lines().nth(1)?.split_whitespace().nth(3)?.parse().ok()
}

pub fn prepare(boot_dir: &Path) -> Result<()> {
    util::ensure_dir(&boot_dir.join("x"))?;
    remove_legacy_dirs(boot_dir)
}

fn remove_legacy_dirs(boot_dir: &Path) -> Result<()> {
    let x_dir = boot_dir.join("x");
    let Ok(entries) = fs::read_dir(&x_dir) else {
        return Ok(());
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with("gen-") && entry.path().is_dir() {
            fs::remove_dir_all(entry.path())
                .map_err(|error| XgenError::io_at(entry.path(), error))?;
        }
    }
    Ok(())
}

pub fn remove_unused_kernels(boot_dir: &Path, used: &HashSet<String>) -> Result<()> {
    let kernels = boot_dir.join("x/kernels");
    let Ok(entries) = fs::read_dir(&kernels) else {
        return Ok(());
    };
    for entry in entries.flatten() {
        if !entry.path().is_dir() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        if !used.contains(&name) {
            fs::remove_dir_all(entry.path())
                .map_err(|error| XgenError::io_at(entry.path(), error))?;
        }
    }
    Ok(())
}
