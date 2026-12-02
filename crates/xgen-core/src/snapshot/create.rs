//! Snapshot creation and removal for both backends.

use std::fs;

use crate::Engine;
use crate::backend::{self, Backend};
use crate::error::{Result, XgenError};
use crate::id::GenerationId;
use crate::util;

pub fn create_snapshot(engine: &Engine, id: &GenerationId) -> Result<()> {
    let config = engine.config();
    let backend = engine.backend()?;
    let snapshot = config.snapshot_path(id);
    match backend {
        Backend::Btrfs => {
            if !util::is_root() {
                return Err(XgenError::msg("btrfs snapshots require root"));
            }
            if !config.snapshots.is_dir() {
                return Err(XgenError::msg(format!(
                    "snapshots dir missing: {}",
                    config.snapshots.display()
                )));
            }
            backend::btrfs::create_snapshot(&config.root, &snapshot)?;
            if let Some(uuid) = backend::btrfs::subvolume_uuid(&snapshot)? {
                let path = config.gen_dir(id).join("snapshot.uuid");
                util::write_atomic(&path, format!("{uuid}\n").as_bytes(), 0o644)?;
            }
        }
        Backend::Dir => {
            backend::dir::create_snapshot(&config.root, &snapshot)?;
        }
        Backend::Off => return Err(XgenError::Unsupported),
    }

    // Locks held by the package manager must never be frozen into a bootable
    // generation: booting it would prevent every later transaction.
    let _ = fs::remove_file(snapshot.join("var/lib/pacman/db.lck"));
    let _ = fs::remove_file(snapshot.join("var/lib/xpm/transaction.lock"));
    Ok(())
}

pub fn remove_snapshot(engine: &Engine, id: &GenerationId) -> Result<()> {
    let snapshot = engine.config().snapshot_path(id);
    if !Engine::path_exists(&snapshot) {
        return Ok(());
    }
    match engine.backend()? {
        Backend::Btrfs => backend::btrfs::delete_subvolume(&snapshot),
        Backend::Dir => util::remove_path(&snapshot),
        Backend::Off => Ok(()),
    }
}
