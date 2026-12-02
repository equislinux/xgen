//! Applied-migration marker capture.

use std::fs;
use std::path::Path;

use crate::Engine;
use crate::error::Result;
use crate::util;

pub fn capture_migrations(engine: &Engine, output: &Path) -> Result<()> {
    let root = &engine.config().root;
    let mut homes = Vec::new();
    if root.join("root").is_dir() {
        homes.push((root.join("root"), "root".to_string()));
    }
    if let Ok(entries) = fs::read_dir(root.join("home")) {
        for entry in entries.flatten() {
            if entry.path().is_dir() {
                let user = entry.file_name().to_string_lossy().into_owned();
                homes.push((entry.path(), user));
            }
        }
    }

    let mut lines = Vec::new();
    for (home, user) in homes {
        let marker_dir = home.join(".local/state/x/migrations");
        let Ok(entries) = fs::read_dir(&marker_dir) else {
            continue;
        };
        let mut markers = Vec::new();
        for entry in entries.flatten() {
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            if !file_type.is_file() {
                continue;
            }
            markers.push(entry.file_name().to_string_lossy().into_owned());
        }
        markers.sort_by(|left, right| left.as_bytes().cmp(right.as_bytes()));
        for marker in markers {
            lines.push(format!("{user}\t{marker}"));
        }
    }
    lines.sort_by(|left, right| left.as_bytes().cmp(right.as_bytes()));
    let mut contents = lines.join("\n");
    if !contents.is_empty() {
        contents.push('\n');
    }
    util::write_atomic(output, contents.as_bytes(), 0o644)
}

#[cfg(test)]
#[path = "tests/migrations.rs"]
mod tests;
