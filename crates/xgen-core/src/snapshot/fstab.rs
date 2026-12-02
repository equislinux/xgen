//! Self-consistent fstab and GRUB cmdline patching for btrfs snapshots.

use std::fs;

use crate::Engine;
use crate::backend::{self, Backend};
use crate::error::{Result, XgenError};
use crate::id::GenerationId;
use crate::util;

pub fn patch_snapshot_fstab(engine: &Engine, id: &GenerationId) -> Result<()> {
    if engine.backend()? != Backend::Btrfs {
        return Ok(());
    }
    let config = engine.config();
    let device = config
        .root_device()
        .ok_or_else(|| XgenError::msg("cannot resolve the root device"))?;
    let Some(subvolume_id) = backend::btrfs::subvolume_id(&config.snapshot_path(id))? else {
        return Err(XgenError::msg("cannot resolve the snapshot subvolume id"));
    };
    let subvolume = format!("{}/{id}", engine.subvol_prefix()?);
    let temp = engine.tempdir()?;
    let mountpoint = temp.path().to_path_buf();

    backend::btrfs::mount_snapshot(&device, &subvolume, &mountpoint, false)?;

    let patch_result = (|| -> Result<()> {
        let fstab = mountpoint.join("etc/fstab");
        if fstab.is_file() {
            let contents = fs::read_to_string(&fstab).map_err(|e| XgenError::io_at(&fstab, e))?;
            let rewritten = rewrite_fstab(&contents, &subvolume_id, &subvolume);
            util::write_atomic(&fstab, rewritten.as_bytes(), 0o644)?;
        }
        let grub = mountpoint.join("etc/default/grub");
        if grub.is_file() {
            let cmdline = engine.cmdline_for_gen(id)?;
            let contents = fs::read_to_string(&grub).map_err(|e| XgenError::io_at(&grub, e))?;
            let rewritten = rewrite_grub(&contents, &cmdline);
            util::write_atomic(&grub, rewritten.as_bytes(), 0o644)?;
        }
        Ok(())
    })();

    let unmount = backend::btrfs::unmount(&mountpoint);
    if let Err(error) = unmount {
        eprintln!(
            "[x gen!] could not unmount {} (left at {}): {error}",
            mountpoint.display(),
            mountpoint.display()
        );
    }
    patch_result
}

pub fn rewrite_fstab(contents: &str, subvolume_id: &str, subvolume: &str) -> String {
    let mut output = String::new();
    for line in contents.lines() {
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() >= 4 && fields[1] == "/" && fields[2] == "btrfs" {
            let options: Vec<&str> = fields[3]
                .split(',')
                .filter(|option| {
                    !option.is_empty()
                        && *option != "subvol"
                        && !option.starts_with("subvol=")
                        && *option != "subvolid"
                        && !option.starts_with("subvolid=")
                })
                .collect();
            let mut rebuilt = options.join(",");
            if !rebuilt.is_empty() {
                rebuilt.push(',');
            }
            rebuilt.push_str("subvolid=");
            rebuilt.push_str(subvolume_id);
            rebuilt.push_str(",subvol=");
            rebuilt.push_str(subvolume);
            output.push_str(&fields[..3].join(" "));
            output.push(' ');
            output.push_str(&rebuilt);
            if fields.len() > 4 {
                output.push(' ');
                output.push_str(&fields[4..].join(" "));
            }
        } else {
            output.push_str(line);
        }
        output.push('\n');
    }
    output
}

pub fn rewrite_grub(contents: &str, cmdline: &str) -> String {
    let mut output = String::new();
    for line in contents.lines() {
        if line.starts_with("GRUB_CMDLINE_LINUX=") {
            output.push_str(&format!("GRUB_CMDLINE_LINUX=\"{cmdline}\"\n"));
        } else {
            output.push_str(line);
            output.push('\n');
        }
    }
    output
}

#[cfg(test)]
#[path = "tests/fstab.rs"]
mod tests;
