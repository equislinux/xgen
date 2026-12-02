//! Safe archive extraction with path and symlink validation.

use std::fs::File;
use std::io::Read;
use std::path::{Component, Path};

use flate2::read::GzDecoder;
use tar::Archive;

use crate::error::{Result, XgenError};
use crate::util;

use super::format::{Compression, compression_of};

pub fn extract_archive(input: &Path, destination: &Path) -> Result<()> {
    util::ensure_dir(destination)?;
    let file = File::open(input).map_err(|e| XgenError::io_at(input, e))?;
    let reader: Box<dyn Read> = match compression_of(input) {
        Compression::Zstd => Box::new(
            zstd::Decoder::new(file)
                .map_err(|e| XgenError::msg(format!("cannot read zstd bundle: {e}")))?,
        ),
        Compression::Gzip => Box::new(GzDecoder::new(file)),
        Compression::Tar => Box::new(file),
    };
    let mut archive = Archive::new(reader);
    let entries = archive
        .entries()
        .map_err(|e| XgenError::msg(format!("cannot read bundle: {e}")))?;
    for entry in entries {
        let mut entry = entry.map_err(|e| XgenError::msg(format!("cannot read bundle: {e}")))?;
        let path = entry
            .path()
            .map_err(|e| XgenError::msg(format!("invalid path in bundle: {e}")))?
            .into_owned();
        if !safe_archive_path(&path) {
            return Err(XgenError::msg(format!(
                "unsafe path in bundle: {}",
                path.display()
            )));
        }
        if let Some(target) = entry
            .link_name()
            .map_err(|e| XgenError::msg(format!("invalid link in bundle: {e}")))?
        {
            if !safe_link_target(&target) {
                return Err(XgenError::msg(format!(
                    "unsafe link target in bundle: {}",
                    target.display()
                )));
            }
        }
        let unpacked = entry
            .unpack_in(destination)
            .map_err(|e| XgenError::msg(format!("cannot extract bundle: {e}")))?;
        if !unpacked {
            return Err(XgenError::msg(format!(
                "bundle entry escapes the destination: {}",
                path.display()
            )));
        }
    }
    Ok(())
}

fn safe_archive_path(path: &Path) -> bool {
    if path.is_absolute() {
        return false;
    }
    path.components()
        .all(|component| matches!(component, Component::Normal(_) | Component::CurDir))
}

fn safe_link_target(path: &Path) -> bool {
    if path.is_absolute() {
        return false;
    }
    path.components()
        .all(|component| matches!(component, Component::Normal(_) | Component::CurDir))
}

#[cfg(test)]
#[path = "tests/extract.rs"]
mod tests;
