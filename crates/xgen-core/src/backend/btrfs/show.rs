//! `btrfs subvolume show` parsing.

use std::path::Path;

use crate::error::Result;
use crate::util;

use super::arguments;

pub fn subvolume_uuid(path: &Path) -> Result<Option<String>> {
    let output = util::run_command("btrfs", &arguments(["subvolume", "show"], path))?;
    if !output.status.success() {
        return Ok(None);
    }
    Ok(parse_show_field(&output.stdout, "UUID:"))
}

pub fn subvolume_id(path: &Path) -> Result<Option<String>> {
    let output = util::run_command("btrfs", &arguments(["subvolume", "show"], path))?;
    if !output.status.success() {
        return Ok(None);
    }
    Ok(parse_show_field(&output.stdout, "Subvolume ID:"))
}

fn parse_show_field(output: &[u8], field: &str) -> Option<String> {
    let text = String::from_utf8_lossy(output);
    for line in text.lines() {
        let trimmed = line.trim_start();
        if let Some(value) = trimmed.strip_prefix(field) {
            let value = value.trim();
            if !value.is_empty() {
                return Some(value.to_string());
            }
        }
    }
    None
}

#[cfg(test)]
#[path = "tests/show.rs"]
mod tests;
