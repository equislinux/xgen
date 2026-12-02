//! Rollback selection and safety generation.

use std::fs;

use crate::Engine;
use crate::Reporter;
use crate::backend::Backend;
use crate::boot;
use crate::error::{Result, XgenError};
use crate::id::GenerationId;
use crate::util;

use super::new::new_generation;
use super::types::{NewOptions, RollbackOutcome};

pub fn rollback(
    engine: &Engine,
    target: &GenerationId,
    no_safety: bool,
    reporter: &dyn Reporter,
) -> Result<RollbackOutcome> {
    let backend = engine.backend()?;
    if backend == Backend::Off {
        return Err(XgenError::Unsupported);
    }
    if backend == Backend::Btrfs && !util::is_root() {
        return Err(XgenError::msg("rollback requires root"));
    }
    if !engine.manifest_exists(target) {
        return Err(XgenError::GenerationNotFound(target.to_string()));
    }
    engine.check_state_readable()?;

    let mut safety = None;
    if !no_safety {
        let outcome = new_generation(engine, &NewOptions::new("pre-rollback", "safety"), reporter)
            .map_err(|error| XgenError::msg(format!("safety generation failed: {error}")))?;
        if outcome.created {
            safety = Some(outcome.id);
        }
    }

    let running = engine.running_id()?;
    let pinned = engine.gen_dir(target).join("pinned");
    util::ensure_dir(
        pinned
            .parent()
            .ok_or_else(|| XgenError::msg("invalid pinned path"))?,
    )?;
    fs::write(&pinned, b"").map_err(|e| XgenError::io_at(&pinned, e))?;

    engine.current_set(target)?;
    boot::sync_with_running(engine, Some(target), None, reporter)?;

    let already_running = running.as_ref() == Some(target);
    if already_running {
        engine.pending_clear()?;
        reporter.log(&format!("generation {target} is already running"));
    } else {
        engine.pending_set(target)?;
        reporter.log(&format!(
            "generation {target} selected as default; reboot to apply"
        ));
    }
    Ok(RollbackOutcome {
        target: target.clone(),
        already_running,
        safety,
    })
}
