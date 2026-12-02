//! Quota initialization and limit assignment.

use crate::Engine;
use crate::Reporter;
use crate::backend::{self, Backend};
use crate::error::{Result, XgenError};
use crate::util;

use super::units::valid_limit;

pub fn init(engine: &Engine, limit: Option<&str>, reporter: &dyn Reporter) -> Result<()> {
    if engine.backend()? != Backend::Btrfs {
        return Err(XgenError::msg("btrfs quotas require the btrfs backend"));
    }
    if !util::is_root() {
        return Err(XgenError::msg("quota init requires root"));
    }
    if !util::command_exists("btrfs") {
        return Err(XgenError::msg("btrfs-progs is required"));
    }
    let snapshots = &engine.config().snapshots;
    if !snapshots.is_dir() {
        return Err(XgenError::msg(format!(
            "snapshots dir missing: {}",
            snapshots.display()
        )));
    }
    if backend::btrfs::quota_enable(snapshots).is_err() {
        return Err(XgenError::msg(format!(
            "could not enable btrfs quotas on {}",
            snapshots.display()
        )));
    }
    if let Some(limit) = limit.filter(|value| !value.is_empty()) {
        if !valid_limit(limit) {
            return Err(XgenError::msg(format!(
                "invalid limit '{limit}' (e.g. 50G)"
            )));
        }
        if backend::btrfs::quota_limit(snapshots, limit).is_err() {
            return Err(XgenError::msg(format!(
                "could not set the limit on {}",
                snapshots.display()
            )));
        }
        reporter.log(&format!(
            "snapshots limited to {limit} (exclusive) in {}",
            snapshots.display()
        ));
    } else {
        reporter.log(&format!(
            "btrfs quotas enabled in {} (set a limit with --limit)",
            snapshots.display()
        ));
    }
    Ok(())
}
