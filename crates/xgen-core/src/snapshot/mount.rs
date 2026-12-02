//! Read-only snapshot mounts with guaranteed cleanup.

use std::path::Path;

use crate::Engine;
use crate::backend::{self, Backend};
use crate::error::{Result, XgenError};
use crate::id::GenerationId;
use crate::util;

pub struct MountGuard {
    temp: tempfile::TempDir,
    active: bool,
}

impl MountGuard {
    pub fn path(&self) -> &Path {
        self.temp.path()
    }
}

impl Drop for MountGuard {
    fn drop(&mut self) {
        if !self.active {
            return;
        }
        if let Err(error) = backend::btrfs::unmount(self.temp.path()) {
            eprintln!(
                "[x gen!] could not unmount {} (left at {}): {error}",
                self.temp.path().display(),
                self.temp.path().display()
            );
        }
    }
}

pub fn mount_snapshot(engine: &Engine, id: &GenerationId) -> Result<Option<MountGuard>> {
    if engine.backend()? != Backend::Btrfs {
        return Ok(None);
    }
    if !util::is_root() {
        return Err(XgenError::msg("btrfs restore requires root"));
    }
    let device = engine
        .config()
        .root_device()
        .ok_or_else(|| XgenError::msg("cannot resolve the device of the root tree"))?;
    let temp = engine.tempdir()?;
    let subvolume = format!("{}/{id}", engine.subvol_prefix()?);
    backend::btrfs::mount_snapshot(&device, &subvolume, temp.path(), true)
        .map_err(|error| XgenError::msg(format!("cannot mount snapshot {id}: {error}")))?;
    Ok(Some(MountGuard { temp, active: true }))
}
