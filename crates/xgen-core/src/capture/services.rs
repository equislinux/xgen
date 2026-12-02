//! Enabled service capture from systemd or an explicit source file.

use std::fs;
use std::path::Path;

use crate::Engine;
use crate::error::{Result, XgenError};
use crate::util;

pub fn capture_services(engine: &Engine, output: &Path) -> Result<()> {
    if let Some(source) = &engine.config().services_file {
        let data = fs::read(source).map_err(|e| XgenError::io_at(source, e))?;
        util::write_atomic(output, &data, 0o644)?;
        return Ok(());
    }
    let mut units = Vec::new();
    if util::command_exists("systemctl") {
        if let Ok(result) = util::run_command(
            "systemctl",
            &util::os_args([
                "list-unit-files",
                "--state=enabled",
                "--no-legend",
                "--no-pager",
            ]),
        ) {
            for line in String::from_utf8_lossy(&result.stdout).lines() {
                if let Some(unit) = line.split_whitespace().next() {
                    units.push(unit.to_string());
                }
            }
        }
    }
    units.sort_by(|left, right| left.as_bytes().cmp(right.as_bytes()));
    let mut contents = units.join("\n");
    if !contents.is_empty() {
        contents.push('\n');
    }
    util::write_atomic(output, contents.as_bytes(), 0o644)
}
