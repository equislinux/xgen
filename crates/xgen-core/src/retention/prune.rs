//! Age/count retention with running/current/pinned protections.

use std::collections::HashSet;

use crate::Engine;
use crate::Reporter;
use crate::backend::Backend;
use crate::boot;
use crate::error::{Result, XgenError};
use crate::util;

use super::delete::delete_generation;
use super::types::PruneOutcome;

pub fn prune(
    engine: &Engine,
    keep: usize,
    dry_run: bool,
    older_days: u64,
    reporter: &dyn Reporter,
) -> Result<PruneOutcome> {
    engine.check_state_readable()?;
    let cutoff = if older_days > 0 {
        Some(util::cutoff_rfc3339(older_days))
    } else {
        None
    };
    let backend = engine.backend()?;
    if backend == Backend::Off {
        return Err(XgenError::Unsupported);
    }
    if backend == Backend::Btrfs && !dry_run && !util::is_root() {
        return Err(XgenError::msg("prune requires root"));
    }

    let running = engine.running_id()?;
    let current = engine.current();
    let ids = engine.generation_ids()?;
    if ids.is_empty() {
        reporter.log("no generations to prune");
        return Ok(PruneOutcome {
            lines: Vec::new(),
            removed: 0,
            dry_run,
        });
    }
    let first_keep = ids.len().saturating_sub(keep);
    let mut protected = HashSet::new();
    if let Some(running) = &running {
        protected.insert(running.clone());
    }
    if let Some(current) = &current {
        protected.insert(current.clone());
    }
    for (index, id) in ids.iter().enumerate() {
        if index >= first_keep || engine.is_pinned(id) {
            protected.insert(id.clone());
        }
        if let Some(cutoff) = &cutoff {
            if let Ok(manifest) = engine.manifest(id) {
                if !manifest.created.is_empty() && manifest.created.as_str() > cutoff.as_str() {
                    protected.insert(id.clone());
                }
            }
        }
    }

    let mut removed = 0;
    let mut lines = Vec::new();
    for id in &ids {
        if protected.contains(id) {
            continue;
        }
        if dry_run {
            lines.push(format!("would remove generation {id}"));
        } else {
            match delete_generation(engine, id) {
                Ok(()) => lines.push(format!("removed generation {id}")),
                Err(error) => {
                    reporter.warn(&format!("could not remove generation {id}: {error}"));
                    continue;
                }
            }
        }
        removed += 1;
    }

    if !dry_run && removed > 0 {
        boot::sync(engine, None, reporter)?;
    }

    if let Some(pending) = engine.pending() {
        if !engine.manifest_exists(&pending) {
            engine.pending_clear()?;
            reporter.warn(&format!(
                "pending rollback target {pending} no longer exists; marker cleared"
            ));
        }
    }

    if dry_run {
        reporter.log(&format!(
            "dry-run: {removed} generation(s) would be removed (keep={keep})"
        ));
    } else {
        reporter.log(&format!(
            "{removed} generation(s) removed (keep={keep}, pinned/running/default kept)"
        ));
    }
    Ok(PruneOutcome {
        lines,
        removed,
        dry_run,
    })
}

#[cfg(test)]
#[path = "tests/prune.rs"]
mod tests;
