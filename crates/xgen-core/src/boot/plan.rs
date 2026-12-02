//! Boot plan computation independent of any bootloader syntax.

use std::collections::HashSet;

use crate::Engine;
use crate::Reporter;
use crate::error::Result;
use crate::id::GenerationId;
use crate::kernel::{self, KernelRow};

use super::model::{BootEntry, BootPlan};

pub fn build(
    engine: &Engine,
    force: Option<&GenerationId>,
    running_override: Option<&GenerationId>,
    reporter: &dyn Reporter,
) -> Result<Option<BootPlan>> {
    let config = engine.config();
    let running = match running_override {
        Some(id) => Some(id.clone()),
        None => engine.running_id()?,
    };
    let current = engine.current().or_else(|| running.clone());
    let Some(current) = current else {
        return Ok(None);
    };
    let ids = engine.generation_ids()?;
    if ids.is_empty() {
        return Ok(None);
    }

    let first_keep = if config.boot_keep > 0 {
        ids.len().saturating_sub(config.boot_keep)
    } else {
        0
    };
    let mut keep = HashSet::new();
    keep.insert(current.clone());
    if let Some(running) = &running {
        keep.insert(running.clone());
    }
    if let Some(force) = force {
        keep.insert(force.clone());
    }
    for (index, id) in ids.iter().enumerate() {
        if index >= first_keep || engine.is_pinned(id) {
            keep.insert(id.clone());
        }
    }

    if let Some(running) = &running {
        if engine.gen_dir(running).is_dir() {
            let _ = kernel::capture(engine, running);
        }
    }

    let mut bootable = Vec::new();
    for id in &ids {
        if !keep.contains(id) {
            continue;
        }
        if running.as_ref() == Some(id) || kernel::bootable(engine, id)? {
            bootable.push(id.clone());
        }
    }
    let mut default_id = bootable.last().cloned();
    for id in &bootable {
        if *id == current {
            default_id = Some(current.clone());
            break;
        }
    }

    let boot_dir = &config.boot_dir;
    let mut entries = Vec::new();
    let mut used_kernels = HashSet::new();
    let mut written_primary = HashSet::new();

    for id in &ids {
        if !keep.contains(id) {
            continue;
        }
        let mut rows = kernel::rows(engine, id)?;
        if rows.is_empty() {
            let pair = if running.as_ref() == Some(id) {
                kernel::pick_pair(boot_dir)
            } else {
                kernel::pick_pair(&engine.gen_dir(id).join("boot"))
            };
            let Some((vmlinuz, initramfs)) = pair else {
                reporter.warn(&format!(
                    "generation {id} has no archived kernel; entry skipped"
                ));
                continue;
            };
            let Some(vmlinuz_name) = vmlinuz.file_name().and_then(|value| value.to_str()) else {
                continue;
            };
            let Some(initramfs_name) = initramfs.file_name().and_then(|value| value.to_str())
            else {
                continue;
            };
            let manifest = engine.manifest(id)?;
            rows.push(KernelRow {
                pkgbase: "default".to_string(),
                release: manifest.kernel.release,
                vmlinuz: vmlinuz_name.to_string(),
                initramfs: initramfs_name.to_string(),
            });
        }

        let mut primary = kernel::primary_pkgbase(engine, id)?;
        if primary.is_empty() {
            if let Some(row) = rows.first() {
                primary = row.pkgbase.clone();
            }
        }

        for row in &rows {
            let suffix = if row.pkgbase == primary {
                String::new()
            } else {
                format!("-{}", row.pkgbase)
            };
            let (linux, initrd) = if running.as_ref() == Some(id) {
                let live_kernel = boot_dir.join(&row.vmlinuz);
                let live_initrd = boot_dir.join(&row.initramfs);
                if !live_kernel.is_file() || !live_initrd.is_file() {
                    reporter.warn(&format!(
                        "generation {id}: {} kernel missing on the ESP; entry skipped",
                        row.pkgbase
                    ));
                    continue;
                }
                (format!("/{}", row.vmlinuz), format!("/{}", row.initramfs))
            } else {
                let archived_kernel = engine.gen_dir(id).join("boot").join(&row.vmlinuz);
                let archived_initrd = engine.gen_dir(id).join("boot").join(&row.initramfs);
                if !archived_kernel.is_file() || !archived_initrd.is_file() {
                    reporter.warn(&format!(
                        "generation {id} has no archived {} kernel; entry skipped",
                        row.pkgbase
                    ));
                    continue;
                }
                let relative = match kernel::ensure_esp_copy(
                    engine,
                    id,
                    &row.pkgbase,
                    &row.vmlinuz,
                    &row.initramfs,
                ) {
                    Ok(relative) => relative,
                    Err(error) => {
                        reporter.warn(&format!("generation {id}: {error}; entry skipped"));
                        continue;
                    }
                };
                if let Some(name) = relative.rsplit('/').next() {
                    used_kernels.insert(name.to_string());
                }
                (
                    format!("/{relative}/{}", row.vmlinuz),
                    format!("/{relative}/{}", row.initramfs),
                )
            };

            let cmdline = engine.cmdline_for_gen(id)?;
            let manifest = engine.manifest(id)?;
            let mut title = format!("X Linux (gen {id}, {})", manifest.reason);
            if !suffix.is_empty() {
                title.push_str(&format!(" [{}]", row.pkgbase));
            }
            title = title.replace('"', "'");

            if suffix.is_empty() {
                written_primary.insert(id.clone());
            }
            entries.push(BootEntry {
                id: id.clone(),
                suffix,
                title,
                linux,
                initrd,
                cmdline,
            });
        }
    }

    if let Some(default) = &default_id {
        if !written_primary.contains(default) {
            default_id = None;
            for id in bootable.iter().rev() {
                if written_primary.contains(id) {
                    default_id = Some(id.clone());
                    break;
                }
            }
        }
    }
    let default = default_id.and_then(|default| {
        entries
            .iter()
            .find(|entry| entry.id == default && entry.suffix.is_empty())
            .cloned()
    });

    Ok(Some(BootPlan {
        entries,
        default,
        keep,
        used_kernels,
    }))
}
