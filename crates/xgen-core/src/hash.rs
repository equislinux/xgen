//! Deterministic tree hashing used for `/etc` drift detection.
//!
//! The algorithm mirrors the Bash implementation: list regular files (never
//! following symlinks or crossing filesystems), drop the volatile paths, sort
//! by raw path bytes, feed `sha256sum`-style lines to a final SHA-256.

use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use sha2::{Digest, Sha256};
use walkdir::WalkDir;

use crate::error::Result;
use crate::util;

const EXCLUDED_NAMES: &[&str] = &[
    ".pwd.lock",
    "mtab",
    ".updated",
    "resolv.conf",
    "adjtime",
    "ld.so.cache",
];

pub fn hash_tree(directory: &Path) -> Result<Option<String>> {
    if !directory.is_dir() {
        return Ok(None);
    }

    let mut entries: Vec<(Vec<u8>, String)> = Vec::new();
    for entry in WalkDir::new(directory)
        .follow_links(false)
        .same_file_system(true)
        .into_iter()
        .filter_map(std::result::Result::ok)
    {
        let file_type = entry.file_type();
        if !file_type.is_file() {
            continue;
        }
        let relative = match entry.path().strip_prefix(directory) {
            Ok(path) => path,
            Err(_) => continue,
        };
        if is_excluded(relative) {
            continue;
        }
        let hash = util::file_sha256(entry.path())?;
        entries.push((relative.as_os_str().as_bytes().to_vec(), hash));
    }

    entries.sort_by(|left, right| left.0.cmp(&right.0));
    let mut hasher = Sha256::new();
    for (path, hash) in entries {
        hasher.update(hash.as_bytes());
        hasher.update(b"  ./");
        hasher.update(&path);
        hasher.update(b"\n");
    }
    Ok(Some(util::hex(&hasher.finalize())))
}

fn is_excluded(relative: &Path) -> bool {
    if let Some(name) = relative.file_name() {
        if EXCLUDED_NAMES
            .iter()
            .any(|excluded| OsStr::new(excluded) == name)
        {
            return true;
        }
    }
    let bytes = relative.as_os_str().as_bytes();
    bytes == b"fstab"
        || bytes == b"default/grub"
        || bytes.starts_with(b"pacman.d/gnupg/")
        || bytes.starts_with(b"libvirt/")
}

#[cfg(test)]
#[path = "hash/tests.rs"]
mod tests;
