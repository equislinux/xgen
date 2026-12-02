//! Creation and automatic creation of generations.

use std::fs;

use crate::Engine;
use crate::Reporter;
use crate::backend::Backend;
use crate::boot;
use crate::capture;
use crate::error::{Result, XgenError};
use crate::hash;
use crate::kernel;
use crate::snapshot;
use crate::util;

use super::dedupe::{reason_dedupes, reason_pre_safety, state_unchanged};
use super::manifest::build_manifest;
use super::types::{NewOptions, NewOutcome};

pub fn new_generation(
    engine: &Engine,
    options: &NewOptions,
    reporter: &dyn Reporter,
) -> Result<NewOutcome> {
    let config = engine.config();
    let backend = engine.backend()?;
    if backend == Backend::Off {
        return Err(XgenError::Unsupported);
    }
    if backend == Backend::Btrfs && !util::is_root() {
        return Err(XgenError::msg("generations require root"));
    }

    let id = engine.id_next()?;
    let directory = engine.gen_dir(&id);
    if Engine::path_exists(&directory) || engine.snapshot_exists(&id) {
        return Err(XgenError::msg(format!("generation {id} already exists")));
    }
    util::ensure_dir(&directory)?;

    let package_backend = capture::capture_packages(engine, &directory.join("packages.tsv"))?;
    capture::capture_services(engine, &directory.join("services.txt"))?;
    capture::capture_migrations(engine, &directory.join("migrations.txt"))?;
    if kernel::capture(engine, &id).is_err() {
        reporter.warn("kernel capture incomplete");
    }

    let old_current = engine.current();
    let running = engine.running_id()?;
    let mut dedupe_ok = true;
    if old_current.as_ref() == running.as_ref() && reason_pre_safety(&options.reason) {
        dedupe_ok = false;
    }
    if dedupe_ok
        && !options.force
        && !config.force
        && old_current
            .as_ref()
            .is_some_and(|current| engine.snapshot_exists(current))
        && reason_dedupes(&options.reason)
        && old_current
            .as_ref()
            .is_some_and(|current| state_unchanged(engine, current, &directory))
    {
        let _ = fs::remove_dir_all(&directory);
        let current = old_current.ok_or_else(|| XgenError::msg("current generation missing"))?;
        reporter.log(&format!(
            "no changes since generation {current}; generation ({}) skipped",
            options.reason
        ));
        return Ok(NewOutcome {
            id: current,
            created: false,
        });
    }

    let parent = running.clone().or(old_current.clone());
    let root_subvol = engine.default_subvol(&id)?;
    let manifest = build_manifest(
        engine,
        &id,
        parent.as_ref(),
        options,
        package_backend,
        &root_subvol,
        &directory,
    )?;
    manifest.write(&engine.manifest_path(&id))?;

    if let Err(error) = snapshot::create_snapshot(engine, &id) {
        let _ = snapshot::remove_snapshot(engine, &id);
        let _ = fs::remove_dir_all(&directory);
        return Err(XgenError::msg(format!(
            "snapshot failed for generation {id}: {error}"
        )));
    }

    let prefix = engine.subvol_prefix()?;
    if backend == Backend::Btrfs && root_subvol == format!("{prefix}/{id}") {
        if let Err(error) = snapshot::patch_snapshot_fstab(engine, &id) {
            reporter.warn(&format!("could not patch the snapshot fstab: {error}"));
        }
    }

    let snapshot_etc = engine.snapshot_path(&id).join("etc");
    if let Some(etc_hash) = hash::hash_tree(&snapshot_etc)? {
        let mut manifest = engine.manifest(&id)?;
        manifest.configs.etc_sha256 = etc_hash;
        manifest.write(&engine.manifest_path(&id))?;
    }

    engine.current_set(&id)?;

    let running_now = engine.running_id()?;
    let boot_running = if running_now.is_none() && old_current.is_none() {
        Some(id.clone())
    } else {
        None
    };
    boot::sync_with_running(engine, None, boot_running.as_ref(), reporter)?;
    Ok(NewOutcome { id, created: true })
}

pub fn maybe_new(
    engine: &Engine,
    options: &NewOptions,
    reporter: &dyn Reporter,
) -> Result<Option<NewOutcome>> {
    if engine.config().skip || !engine.supported()? || !util::is_root() {
        return Ok(None);
    }
    match new_generation(engine, options, reporter) {
        Ok(outcome) => Ok(Some(outcome)),
        Err(error) => {
            reporter.warn(&format!(
                "generation ({}) failed; continuing: {error}",
                options.reason
            ));
            Ok(None)
        }
    }
}
