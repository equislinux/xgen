//! systemd-boot writer: loader entries, loader.conf, x.conf and rescue entry.

use std::fs;
use std::path::Path;

use crate::Reporter;
use crate::error::{Result, XgenError};
use crate::id::GenerationId;
use crate::util;

use super::model::BootPlan;
use super::writer::BootWriter;

pub struct SystemdBoot;

impl BootWriter for SystemdBoot {
    fn name(&self) -> &'static str {
        "systemd-boot"
    }

    fn present(&self, boot_dir: &Path) -> bool {
        boot_dir.join("loader/entries").is_dir()
    }

    fn write(&self, boot_dir: &Path, plan: &BootPlan, reporter: &dyn Reporter) -> Result<()> {
        let entries_dir = boot_dir.join("loader/entries");
        for entry in &plan.entries {
            let path = entries_dir.join(format!("{}.conf", entry.entry_id()));
            let contents = format!(
                "title   {}\nlinux   {}\ninitrd  {}\noptions {}\n",
                entry.title, entry.linux, entry.initrd, entry.cmdline
            );
            util::write_atomic(&path, contents.as_bytes(), 0o644)?;
        }
        sweep_entries(&entries_dir, &plan.keep)?;

        if let Some(default) = &plan.default {
            update_loader_conf(boot_dir, &default.id)?;
            let source = entries_dir.join(format!("{}.conf", default.entry_id()));
            let target = entries_dir.join("x.conf");
            if let Err(error) = fs::copy(&source, &target) {
                reporter.warn(&format!(
                    "could not mirror {} to {}: {error}",
                    source.display(),
                    target.display()
                ));
            }
            let rescue = format!(
                "title   X Linux (rescue)\nlinux   {}\ninitrd  {}\noptions {} systemd.unit=rescue.target\n",
                default.linux, default.initrd, default.cmdline
            );
            util::write_atomic(&entries_dir.join("x-rescue.conf"), rescue.as_bytes(), 0o644)?;
        }
        Ok(())
    }
}

fn sweep_entries(entries_dir: &Path, keep: &std::collections::HashSet<GenerationId>) -> Result<()> {
    let Ok(entries) = fs::read_dir(entries_dir) else {
        return Ok(());
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(rest) = name.strip_prefix("x-gen-") else {
            continue;
        };
        let Some(rest) = rest.strip_suffix(".conf") else {
            continue;
        };
        let id_part = rest.split('-').next().unwrap_or(rest);
        let Ok(id) = GenerationId::parse(id_part) else {
            continue;
        };
        if !keep.contains(&id) {
            fs::remove_file(entry.path()).map_err(|error| XgenError::io_at(entry.path(), error))?;
        }
    }
    Ok(())
}

fn update_loader_conf(boot_dir: &Path, default: &GenerationId) -> Result<()> {
    let path = boot_dir.join("loader/loader.conf");
    if path.is_file() {
        let contents = fs::read_to_string(&path).map_err(|e| XgenError::io_at(&path, e))?;
        let mut lines = Vec::new();
        let mut replaced = false;
        for line in contents.lines() {
            if line.starts_with("default ") {
                lines.push(format!("default x-gen-{default}.conf"));
                replaced = true;
            } else {
                lines.push(line.to_string());
            }
        }
        if !replaced {
            lines.push(format!("default x-gen-{default}.conf"));
        }
        let mut updated = lines.join("\n");
        updated.push('\n');
        util::write_atomic(&path, updated.as_bytes(), 0o644)?;
    } else {
        let contents = format!("default x-gen-{default}.conf\ntimeout 5\nconsole-mode max\n");
        util::write_atomic(&path, contents.as_bytes(), 0o644)?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "tests/systemd_boot.rs"]
mod tests;
