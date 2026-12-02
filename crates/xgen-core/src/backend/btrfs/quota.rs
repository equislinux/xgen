//! Quota and filesystem usage queries.

use std::ffi::OsString;
use std::path::Path;

use crate::error::Result;
use crate::util;

use super::arguments;

pub fn quota_enable(path: &Path) -> Result<()> {
    util::run_checked("btrfs", &arguments(["quota", "enable"], path))?;
    Ok(())
}

pub fn quota_limit(path: &Path, limit: &str) -> Result<()> {
    let mut args = vec![
        OsString::from("qgroup"),
        OsString::from("limit"),
        OsString::from("-e"),
        OsString::from(limit),
    ];
    args.push(path.as_os_str().to_os_string());
    util::run_checked("btrfs", &args)?;
    Ok(())
}

pub fn qgroup_enabled(path: &Path) -> bool {
    util::run_command("btrfs", &arguments(["qgroup", "show", "-reF"], path))
        .map(|output| output.status.success())
        .unwrap_or(false)
}

pub fn qgroup_table(path: &Path) -> Option<String> {
    let output = util::run_command("btrfs", &arguments(["qgroup", "show", "-eF"], path)).ok()?;
    if !output.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&output.stdout).into_owned())
}

pub fn filesystem_usage(path: &Path) -> Option<String> {
    let output = util::run_command("btrfs", &arguments(["filesystem", "du", "-s"], path)).ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    text.lines()
        .last()
        .and_then(|line| line.split_whitespace().next())
        .map(ToString::to_string)
}
