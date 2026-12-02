//! Subvolume creation, deletion and existence checks.

use std::ffi::OsString;
use std::fs;
use std::path::Path;

use crate::error::Result;
use crate::util;

use super::arguments;

pub fn create_snapshot(source: &Path, destination: &Path) -> Result<()> {
    let args = vec![
        OsString::from("subvolume"),
        OsString::from("snapshot"),
        source.as_os_str().to_os_string(),
        destination.as_os_str().to_os_string(),
    ];
    util::run_checked("btrfs", &args)?;
    Ok(())
}

pub fn create_readonly_snapshot(source: &Path, destination: &Path) -> Result<()> {
    let args = vec![
        OsString::from("subvolume"),
        OsString::from("snapshot"),
        OsString::from("-r"),
        source.as_os_str().to_os_string(),
        destination.as_os_str().to_os_string(),
    ];
    util::run_checked("btrfs", &args)?;
    Ok(())
}

pub fn delete_subvolume(path: &Path) -> Result<()> {
    util::run_checked("btrfs", &arguments(["subvolume", "delete"], path))?;
    Ok(())
}

pub fn exists(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok()
}
