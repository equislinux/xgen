//! Kernel and initramfs archiving plus `kernels.tsv` capture.

use std::fs;
use std::path::PathBuf;

use crate::Engine;
use crate::error::{Result, XgenError};
use crate::id::GenerationId;
use crate::kernel::KernelRow;
use crate::util;

pub fn capture(engine: &Engine, id: &GenerationId) -> Result<bool> {
    let root_boot = engine.config().root.join("boot");
    let destination = engine.gen_dir(id).join("boot");
    util::ensure_dir(&destination)?;

    if let Ok(entries) = fs::read_dir(&destination) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.ends_with(".id") {
                let _ = fs::remove_file(entry.path());
            }
        }
    }

    let mut copied = false;
    if let Ok(entries) = fs::read_dir(&root_boot) {
        let mut files: Vec<PathBuf> = entries
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.is_file())
            .filter(|path| {
                let name = path
                    .file_name()
                    .and_then(|value| value.to_str())
                    .unwrap_or("");
                name.starts_with("vmlinuz-") || name.starts_with("initramfs-")
            })
            .collect();
        files.sort_by(|left, right| left.as_os_str().cmp(right.as_os_str()));
        for file in files {
            let name = file
                .file_name()
                .ok_or_else(|| XgenError::msg("kernel file without a name"))?;
            util::copy_path(&file, &destination.join(name))?;
            copied = true;
        }
    }

    let modules = engine.config().root.join("usr/lib/modules");
    let mut rows = Vec::new();
    if let Ok(entries) = fs::read_dir(&modules) {
        for entry in entries.flatten() {
            if !entry.path().is_dir() {
                continue;
            }
            let release = entry.file_name().to_string_lossy().into_owned();
            let pkgbase = fs::read_to_string(entry.path().join("pkgbase"))
                .ok()
                .map(|value| value.trim().to_string())
                .unwrap_or_default();
            if pkgbase.is_empty() {
                continue;
            }
            let vmlinuz = format!("vmlinuz-{pkgbase}");
            let initramfs = format!("initramfs-{pkgbase}.img");
            if !engine.config().root.join("boot").join(&vmlinuz).is_file()
                || !engine.config().root.join("boot").join(&initramfs).is_file()
            {
                continue;
            }
            rows.push(KernelRow {
                pkgbase,
                release,
                vmlinuz,
                initramfs,
            });
        }
    }
    rows.sort_by(|left, right| left.release.cmp(&right.release));

    let tsv = destination.join("kernels.tsv");
    if rows.is_empty() {
        let _ = fs::remove_file(tsv);
    } else {
        let mut contents = String::new();
        for row in &rows {
            contents.push_str(&format!(
                "{}\t{}\t{}\t{}\n",
                row.pkgbase, row.release, row.vmlinuz, row.initramfs
            ));
        }
        util::write_atomic(&tsv, contents.as_bytes(), 0o644)?;
    }
    Ok(copied)
}
