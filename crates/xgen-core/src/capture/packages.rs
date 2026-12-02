//! Package capture from xpm, pacman or an explicit source file.

use std::collections::HashSet;
use std::ffi::OsString;
use std::fs;
use std::path::Path;

use crate::Engine;
use crate::error::{Result, XgenError};
use crate::util;

pub fn capture_packages(engine: &Engine, output: &Path) -> Result<String> {
    if let Some(source) = &engine.config().packages_file {
        let data = fs::read(source).map_err(|e| XgenError::io_at(source, e))?;
        util::write_atomic(output, &data, 0o644)?;
        return Ok("none".to_string());
    }

    let mut lines: Vec<String> = Vec::new();
    let mut backend = "none";

    if util::command_exists("xpm") {
        if let Ok(result) = util::run_command("xpm", &[OsString::from("query")]) {
            let text = String::from_utf8_lossy(&result.stdout);
            if result.status.success() && !text.trim().is_empty() {
                lines.extend(text.lines().map(ToString::to_string));
                backend = "xpm";
            }
        }
    }

    if backend != "xpm" && util::command_exists("pacman") {
        if let Ok(result) = util::run_command("pacman", &util::os_args(["-Q"])) {
            lines.extend(
                String::from_utf8_lossy(&result.stdout)
                    .lines()
                    .map(ToString::to_string),
            );
            backend = "pacman";
        }
    }

    let mut seen = HashSet::new();
    let mut merged = Vec::new();
    for line in lines {
        let mut fields = line.split_whitespace();
        let Some(name) = fields.next() else {
            continue;
        };
        if seen.insert(name.to_string()) {
            merged.push(line);
        }
    }
    merged.sort_by(|left, right| left.as_bytes().cmp(right.as_bytes()));
    let mut contents = merged.join("\n");
    if !contents.is_empty() {
        contents.push('\n');
    }
    util::write_atomic(output, contents.as_bytes(), 0o644)?;
    Ok(backend.to_string())
}
