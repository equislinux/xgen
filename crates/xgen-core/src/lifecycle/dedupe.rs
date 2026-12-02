//! Deduplication and pre-safety rules for automatic generations.

use std::fs;
use std::path::Path;

use crate::Engine;
use crate::capture;
use crate::id::GenerationId;

pub fn reason_dedupes(reason: &str) -> bool {
    matches!(
        reason,
        "pacman" | "xpm" | "setup" | "update" | "pre-update" | "apply"
    ) || reason.ends_with("-pre")
}

pub fn reason_pre_safety(reason: &str) -> bool {
    reason == "pre-update" || reason.ends_with("-pre")
}

pub fn state_unchanged(engine: &Engine, id: &GenerationId, new_directory: &Path) -> bool {
    let current = engine.gen_dir(id);
    if !current.join("packages.tsv").is_file() {
        return false;
    }
    for name in ["packages.tsv", "services.txt", "migrations.txt"] {
        match (
            fs::read(current.join(name)),
            fs::read(new_directory.join(name)),
        ) {
            (Ok(left), Ok(right)) if left == right => {}
            _ => return false,
        }
    }
    let manifest = match engine.manifest(id) {
        Ok(manifest) => manifest,
        Err(_) => return false,
    };
    if manifest.kernel.release != capture::kernel_release(engine) {
        return false;
    }
    let Ok(entries) = fs::read_dir(engine.config().root.join("boot")) else {
        return true;
    };
    for entry in entries.flatten() {
        if !entry.path().is_file() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        if !(name.starts_with("vmlinuz-") || name.starts_with("initramfs-")) {
            continue;
        }
        let stored = current.join("boot").join(&name);
        if fs::read(entry.path()).ok() != fs::read(stored).ok() {
            return false;
        }
    }
    true
}

#[cfg(test)]
#[path = "tests/dedupe.rs"]
mod tests;
