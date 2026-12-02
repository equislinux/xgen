//! Generation and snapshot deletion.

use crate::Engine;
use crate::backend::{self, Backend};
use crate::error::{Result, XgenError};
use crate::id::GenerationId;
use crate::util;

pub fn delete_generation(engine: &Engine, id: &GenerationId) -> Result<()> {
    let backend = engine.backend()?;
    let snapshot = engine.snapshot_path(id);
    match backend {
        Backend::Btrfs => {
            if !util::is_root() {
                return Err(XgenError::msg("prune requires root"));
            }
            if backend::btrfs::exists(&snapshot) {
                backend::btrfs::delete_subvolume(&snapshot)?;
            }
        }
        Backend::Dir => {
            if backend::dir::delete_snapshot(&snapshot).is_err() {
                return Err(XgenError::msg(format!(
                    "could not remove snapshot {}",
                    snapshot.display()
                )));
            }
        }
        Backend::Off => return Err(XgenError::Unsupported),
    }
    let directory = engine.gen_dir(id);
    if util::remove_path(&directory).is_err() {
        return Err(XgenError::msg(format!(
            "could not remove generation metadata {}",
            directory.display()
        )));
    }
    Ok(())
}
