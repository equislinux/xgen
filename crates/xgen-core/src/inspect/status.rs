//! Text and JSON status.

use crate::Engine;
use crate::backend::{self, Backend};
use crate::error::Result;
use crate::hash;
use crate::id::GenerationId;
use crate::util;

use super::captures::{count_entries, count_snapshots};
use super::types::StatusJson;

pub fn status(engine: &Engine) -> Result<String> {
    engine.check_state_readable()?;
    let backend = engine.backend()?;
    let current = engine.current();
    let running = engine.running_id()?;
    let pending = engine.pending();
    let mut output = String::new();
    output.push_str(&format!("backend:    {}\n", backend.as_str()));
    output.push_str(&format!(
        "running:    {}\n",
        running.as_ref().map_or("unknown", GenerationId::as_str)
    ));
    output.push_str(&format!(
        "default:    {}\n",
        current.as_ref().map_or("none", GenerationId::as_str)
    ));
    if let Some(pending) = &pending {
        if running.as_ref() != Some(pending) {
            output.push_str(&format!("pending:    rollback to {pending} on reboot\n"));
        }
    }
    let Some(current) = current else {
        if backend == Backend::Off {
            output.push_str(&format!(
                "status:     generations unavailable (no btrfs on {})\n",
                engine.config().root.display()
            ));
        }
        return Ok(output);
    };
    let reference = match &running {
        Some(running) if engine.manifest_exists(running) => running.clone(),
        _ => current,
    };
    let manifest = engine.manifest(&reference).unwrap_or_default();
    output.push_str(&format!("created:    {}\n", manifest.created));
    output.push_str(&format!("reason:     {}\n", manifest.reason));
    output.push_str(&format!("label:      {}\n", manifest.label));
    output.push_str(&format!(
        "snapshot:   {}\n",
        engine.snapshot_path(&reference).display()
    ));
    output.push_str(&format!(
        "snapshots:  {} in {}\n",
        count_snapshots(engine)?,
        engine.config().snapshots.display()
    ));
    output.push_str(&format!(
        "entries:    {} in {}\n",
        count_entries(engine),
        engine.config().boot_dir.display()
    ));
    if backend == Backend::Btrfs && util::command_exists("btrfs") {
        if let Some(usage) = backend::btrfs::filesystem_usage(&engine.config().snapshots) {
            output.push_str(&format!("usage:      {usage} in snapshots\n"));
        }
    }
    if let Some(now) = hash::hash_tree(&engine.config().root.join("etc"))? {
        if !manifest.configs.etc_sha256.is_empty()
            && manifest.configs.etc_sha256 != "n/a"
            && manifest.configs.etc_sha256 != now
        {
            output.push_str(&format!(
                "drift:      /etc changed since generation {reference} (x gen new)\n"
            ));
        }
    }
    Ok(output)
}

pub fn status_json(engine: &Engine) -> Result<StatusJson> {
    engine.check_state_readable()?;
    let backend = engine.backend()?;
    let current = engine.current();
    let running = engine.running_id()?;
    let pending = engine.pending();
    let reference = match &running {
        Some(running) if engine.manifest_exists(running) => Some(running.clone()),
        _ => current.clone(),
    };
    let (created, reason, label, snapshot) = if let Some(reference) = &reference {
        let manifest = engine.manifest(reference).unwrap_or_default();
        (
            manifest.created,
            manifest.reason,
            manifest.label,
            engine.snapshot_path(reference).display().to_string(),
        )
    } else {
        (String::new(), String::new(), String::new(), String::new())
    };
    let drift = if let Some(reference) = &reference {
        let manifest = engine.manifest(reference).unwrap_or_default();
        match hash::hash_tree(&engine.config().root.join("etc"))? {
            Some(now) => {
                !manifest.configs.etc_sha256.is_empty()
                    && manifest.configs.etc_sha256 != "n/a"
                    && manifest.configs.etc_sha256 != now
            }
            None => false,
        }
    } else {
        false
    };
    Ok(StatusJson {
        schema: 1,
        backend: backend.as_str().to_string(),
        running: running.map_or_else(String::new, |id| id.to_string()),
        default_id: current.map_or_else(String::new, |id| id.to_string()),
        pending: pending.map(|id| id.to_string()),
        created,
        reason,
        label,
        snapshot,
        snapshots: count_snapshots(engine)?,
        entries: count_entries(engine),
        drift,
    })
}
