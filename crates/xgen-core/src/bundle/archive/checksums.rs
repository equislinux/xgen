//! BUNDLE.sha256 generation and verification.

use std::fs;
use std::path::{Path, PathBuf};

use walkdir::WalkDir;

use crate::error::{Result, XgenError};
use crate::util;

pub fn write_checksums(directory: &Path) -> Result<()> {
    let mut entries: Vec<PathBuf> = WalkDir::new(directory)
        .follow_links(false)
        .into_iter()
        .filter_map(std::result::Result::ok)
        .filter(|entry| entry.file_type().is_file())
        .map(|entry| entry.path().to_path_buf())
        .collect();
    entries.sort_by(|left, right| {
        let left = left.strip_prefix(directory).unwrap_or(left);
        let right = right.strip_prefix(directory).unwrap_or(right);
        left.as_os_str()
            .as_encoded_bytes()
            .cmp(right.as_os_str().as_encoded_bytes())
    });
    let mut contents = String::new();
    for path in entries {
        let relative = path
            .strip_prefix(directory)
            .map_err(|_| XgenError::msg("checksum path escaped its root"))?;
        let hash = util::file_sha256(&path)?;
        contents.push_str(&format!("{hash}  ./{}\n", util::path_to_slash(relative)));
    }
    util::write_atomic(&directory.join("BUNDLE.sha256"), contents.as_bytes(), 0o600)
}

pub fn verify_checksums(directory: &Path) -> Result<bool> {
    let file = directory.join("BUNDLE.sha256");
    let contents = match fs::read_to_string(&file) {
        Ok(contents) => contents,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(XgenError::io_at(&file, error)),
    };
    for line in contents.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let Some((hash, path)) = split_checksum_line(line) else {
            return Err(XgenError::msg("malformed BUNDLE.sha256"));
        };
        let Some(relative) = util::safe_relative(path) else {
            return Err(XgenError::msg(format!(
                "unsafe path in BUNDLE.sha256: {path}"
            )));
        };
        let target = directory.join(&relative);
        let actual = util::file_sha256(&target)?;
        if !actual.eq_ignore_ascii_case(hash) {
            return Err(XgenError::msg(format!(
                "checksum mismatch for {}",
                target.display()
            )));
        }
    }
    Ok(true)
}

fn split_checksum_line(line: &str) -> Option<(&str, &str)> {
    if let Some((hash, path)) = line.split_once("  ") {
        return Some((hash.trim(), path.trim()));
    }
    if let Some((hash, path)) = line.split_once(" *") {
        return Some((hash.trim(), path.trim()));
    }
    None
}

#[cfg(test)]
#[path = "tests/checksums.rs"]
mod tests;
