//! Backup-before-overwrite file and tree restore helpers.

use std::fs;
use std::path::{Path, PathBuf};

use walkdir::WalkDir;

use crate::error::{Result, XgenError};
use crate::util;

pub fn restore_file(source: &Path, destination: &Path, timestamp: &str) -> Result<()> {
    if let Some(parent) = destination.parent() {
        util::ensure_dir(parent)?;
    }
    backup_if_differs(source, destination, timestamp)?;
    if !destination.exists() {
        util::copy_path(source, destination)?;
    }
    Ok(())
}

pub fn restore_tree(source: &Path, destination: &Path, timestamp: &str) -> Result<()> {
    util::ensure_dir(destination)?;
    let mut entries: Vec<PathBuf> = WalkDir::new(source)
        .min_depth(1)
        .follow_links(false)
        .into_iter()
        .filter_map(std::result::Result::ok)
        .map(|entry| entry.path().to_path_buf())
        .collect();
    entries.sort_by(|left, right| {
        let left = left.strip_prefix(source).unwrap_or(left);
        let right = right.strip_prefix(source).unwrap_or(right);
        left.as_os_str()
            .as_encoded_bytes()
            .cmp(right.as_os_str().as_encoded_bytes())
    });
    for entry in entries {
        let relative = entry.strip_prefix(source).unwrap_or(&entry);
        let target = destination.join(relative);
        if entry.is_dir() {
            util::ensure_dir(&target)?;
        } else {
            restore_file(&entry, &target, timestamp)?;
        }
    }
    Ok(())
}

fn backup_if_differs(source: &Path, destination: &Path, timestamp: &str) -> Result<()> {
    if !destination.exists() {
        return Ok(());
    }
    let identical = fs::read(source)
        .ok()
        .zip(fs::read(destination).ok())
        .is_some_and(|(left, right)| left == right);
    if identical {
        return Ok(());
    }
    let backup = PathBuf::from(format!("{}.bak.{timestamp}", destination.display()));
    fs::rename(destination, &backup).map_err(|e| XgenError::io_at(destination, e))
}

#[cfg(test)]
#[path = "tests/files.rs"]
mod tests;
