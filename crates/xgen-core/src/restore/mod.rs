//! Restore files and packages from a generation snapshot.

mod files;
mod package;

pub use package::restore_pkg;

use std::path::{Path, PathBuf};

use crate::Engine;
use crate::Reporter;
use crate::error::{Result, XgenError};
use crate::id::GenerationId;
use crate::snapshot;
use crate::util;

use files::{restore_file, restore_tree};

pub fn restore(
    engine: &Engine,
    id: &GenerationId,
    requested_path: &str,
    destination: Option<&Path>,
    reporter: &dyn Reporter,
) -> Result<()> {
    engine.check_state_readable()?;
    let Some(relative) = util::safe_relative(requested_path) else {
        return Err(XgenError::msg(format!(
            "path escapes the snapshot: {requested_path}"
        )));
    };
    let relative_display = util::path_to_slash(&relative);
    if relative_display.is_empty() {
        return Err(XgenError::msg("invalid empty path"));
    }
    let destination = destination
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from(format!("/{relative_display}")));

    let snapshot_path = engine.snapshot_path(id);
    if !snapshot_path.is_dir() {
        return Err(XgenError::msg(format!(
            "generation {id} not found ({})",
            snapshot_path.display()
        )));
    }
    let mount = snapshot::mount_snapshot(engine, id)?;
    let root = mount
        .as_ref()
        .map_or_else(|| snapshot_path.clone(), |guard| guard.path().to_path_buf());
    let source = root.join(&relative);
    if !source.exists() {
        return Err(XgenError::msg(format!(
            "{relative_display} not found in generation {id}"
        )));
    }
    let timestamp = engine.config().backup_stamp();
    if source.is_dir() {
        restore_tree(&source, &destination, &timestamp)?;
    } else {
        restore_file(&source, &destination, &timestamp)?;
    }
    reporter.log(&format!(
        "restored {relative_display} from generation {id} -> {}",
        destination.display()
    ));
    Ok(())
}
