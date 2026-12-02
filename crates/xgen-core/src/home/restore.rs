//! Home path restore with backups.

use std::fs;
use std::path::{Path, PathBuf};

use walkdir::WalkDir;

use crate::Reporter;
use crate::error::{Result, XgenError};
use crate::id::GenerationId;
use crate::util;

use super::engine::HomeEngine;

impl HomeEngine {
    pub fn restore(
        &self,
        requested_path: &str,
        id: Option<&GenerationId>,
        destination: Option<&Path>,
        reporter: &dyn Reporter,
    ) -> Result<()> {
        if requested_path.is_empty() {
            return Err(XgenError::msg(
                "usage: x gen home restore <path> [--from ID] [--dest PATH]",
            ));
        }
        let home_prefix = format!("{}/", self.config().home.display());
        let relative = if requested_path.starts_with(&home_prefix) {
            &requested_path[home_prefix.len()..]
        } else if requested_path.starts_with('/') {
            return Err(XgenError::msg(format!(
                "path must be relative to the home or under it: {requested_path}"
            )));
        } else {
            requested_path
        };
        let Some(relative_path) = util::safe_relative(relative) else {
            return Err(XgenError::msg(format!(
                "path escapes the home: {requested_path}"
            )));
        };
        let relative_display = util::path_to_slash(&relative_path);
        let id = match id {
            Some(id) => id.clone(),
            None => self
                .current()
                .ok_or_else(|| XgenError::msg("no home generation; pass --from ID"))?,
        };
        let source = self
            .config()
            .generation_dir(&id)
            .join("files")
            .join(&relative_path);
        if !source.exists() {
            return Err(XgenError::msg(format!(
                "{relative_display} not found in home generation {id}"
            )));
        }
        let destination = destination
            .map(Path::to_path_buf)
            .unwrap_or_else(|| self.config().home.join(&relative_path));
        let stamp = self.config().backup_stamp();
        if source.is_dir() {
            restore_tree(&source, &destination, &stamp)?;
        } else {
            restore_file(&source, &destination, &stamp)?;
        }
        reporter.log(&format!(
            "restored {relative_display} from home generation {id}"
        ));
        Ok(())
    }
}

fn restore_file(source: &Path, destination: &Path, timestamp: &str) -> Result<()> {
    if let Some(parent) = destination.parent() {
        util::ensure_dir(parent)?;
    }
    backup_if_differs(source, destination, timestamp)?;
    if !destination.exists() {
        util::copy_path(source, destination)?;
    }
    Ok(())
}

fn restore_tree(source: &Path, destination: &Path, timestamp: &str) -> Result<()> {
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
