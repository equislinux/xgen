//! Read-only kernel tables and legacy pairing.

use std::fs;
use std::path::{Path, PathBuf};

use crate::Engine;
use crate::error::Result;
use crate::id::GenerationId;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct KernelRow {
    pub pkgbase: String,
    pub release: String,
    pub vmlinuz: String,
    pub initramfs: String,
}

pub fn rows(engine: &Engine, id: &GenerationId) -> Result<Vec<KernelRow>> {
    let path = engine.gen_dir(id).join("boot/kernels.tsv");
    let Ok(contents) = fs::read_to_string(&path) else {
        return Ok(Vec::new());
    };
    let mut rows = Vec::new();
    for line in contents.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let fields: Vec<&str> = line.split('\t').collect();
        if fields.len() != 4 {
            continue;
        }
        rows.push(KernelRow {
            pkgbase: fields[0].to_string(),
            release: fields[1].to_string(),
            vmlinuz: fields[2].to_string(),
            initramfs: fields[3].to_string(),
        });
    }
    Ok(rows)
}

pub fn pick_pair(directory: &Path) -> Option<(PathBuf, PathBuf)> {
    let mut kernels = Vec::new();
    let mut initramfs_files = Vec::new();
    for entry in fs::read_dir(directory).ok()?.flatten() {
        let file_type = entry.file_type().ok()?;
        if !file_type.is_file() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with("vmlinuz-") {
            kernels.push(name);
        } else if name.starts_with("initramfs-") && name.ends_with(".img") {
            initramfs_files.push(name);
        }
    }
    kernels.sort_by(|left, right| left.as_bytes().cmp(right.as_bytes()));
    initramfs_files.sort_by(|left, right| left.as_bytes().cmp(right.as_bytes()));
    let kernel = kernels.first()?;
    let name = kernel.strip_prefix("vmlinuz-")?;
    let initramfs = format!("initramfs-{name}.img");
    let initramfs = if initramfs_files
        .iter()
        .any(|candidate| candidate == &initramfs)
    {
        initramfs
    } else {
        initramfs_files.first()?.clone()
    };
    Some((directory.join(kernel), directory.join(initramfs)))
}

pub fn bootable(engine: &Engine, id: &GenerationId) -> Result<bool> {
    if !rows(engine, id)?.is_empty() {
        return Ok(true);
    }
    Ok(pick_pair(&engine.gen_dir(id).join("boot")).is_some())
}

pub fn primary_pkgbase(engine: &Engine, id: &GenerationId) -> Result<String> {
    let release = engine.manifest(id)?.kernel.release;
    if release.is_empty() {
        return Ok(String::new());
    }
    for row in rows(engine, id)? {
        if row.release == release {
            return Ok(row.pkgbase);
        }
    }
    Ok(String::new())
}

#[cfg(test)]
#[path = "tests/table.rs"]
mod tests;
