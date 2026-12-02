//! Filesystem helpers: atomic writes, hashes and copies.

use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use sha2::{Digest, Sha256};
use tempfile::NamedTempFile;

use crate::error::{Result, XgenError};

use super::command::run_checked;

pub fn ensure_dir(path: &Path) -> Result<()> {
    fs::create_dir_all(path).map_err(|e| XgenError::io_at(path, e))
}

pub fn write_atomic(path: &Path, bytes: &[u8], mode: u32) -> Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| XgenError::msg(format!("path has no parent: {path:?}")))?;
    ensure_dir(parent)?;
    let mut temp = NamedTempFile::new_in(parent).map_err(|e| XgenError::io_at(parent, e))?;
    temp.write_all(bytes)
        .map_err(|e| XgenError::io_at(path, e))?;
    temp.as_file()
        .set_permissions(fs::Permissions::from_mode(mode))
        .map_err(|e| XgenError::io_at(path, e))?;
    temp.persist(path)
        .map_err(|e| XgenError::io_at(path, e.error))?;
    Ok(())
}

pub fn read_first_line(path: &Path) -> Option<String> {
    let text = fs::read_to_string(path).ok()?;
    Some(text.lines().next().unwrap_or("").trim_end().to_string())
}

pub fn read_if_exists(path: &Path) -> Option<String> {
    fs::read_to_string(path).ok()
}

pub fn file_sha256(path: &Path) -> Result<String> {
    let mut file = File::open(path).map_err(|e| XgenError::io_at(path, e))?;
    let mut hasher = Sha256::new();
    let mut buffer = [0_u8; 64 * 1024];
    loop {
        let read = file
            .read(&mut buffer)
            .map_err(|e| XgenError::io_at(path, e))?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hex(&hasher.finalize()))
}

pub fn bytes_sha256(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex(&hasher.finalize())
}

pub fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(DIGITS[(byte >> 4) as usize] as char);
        out.push(DIGITS[(byte & 0x0f) as usize] as char);
    }
    out
}

pub fn copy_path(source: &Path, destination: &Path) -> Result<()> {
    let args = vec![
        OsString::from("-a"),
        source.as_os_str().to_os_string(),
        destination.as_os_str().to_os_string(),
    ];
    run_checked("cp", &args)?;
    Ok(())
}

pub fn copy_tree_contents(source: &Path, destination: &Path) -> Result<()> {
    ensure_dir(destination)?;
    let from = source.join(".");
    let args = vec![
        OsString::from("-a"),
        from.as_os_str().to_os_string(),
        destination.as_os_str().to_os_string(),
    ];
    run_checked("cp", &args)?;
    Ok(())
}

pub fn remove_path(path: &Path) -> Result<()> {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return Ok(());
    };
    if meta.file_type().is_dir() {
        fs::remove_dir_all(path).map_err(|e| XgenError::io_at(path, e))
    } else {
        fs::remove_file(path).map_err(|e| XgenError::io_at(path, e))
    }
}

#[cfg(test)]
#[path = "tests/fs.rs"]
mod tests;
