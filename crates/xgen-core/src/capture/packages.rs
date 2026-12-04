//! Package capture from xpm, pacman or an explicit source file.

use std::collections::HashSet;
use std::ffi::OsString;
use std::fs;
use std::path::Path;

use crate::Engine;
use crate::config::PkgBackendChoice;
use crate::error::{Result, XgenError};
use crate::util;

pub fn capture_packages(engine: &Engine, output: &Path) -> Result<String> {
    if let Some(source) = &engine.config().packages_file {
        let data = fs::read(source).map_err(|e| XgenError::io_at(source, e))?;
        util::write_atomic(output, &data, 0o644)?;
        return Ok("none".to_string());
    }

    match engine.config().pkg_backend {
        PkgBackendChoice::Pacman => return capture_pacman(output),
        PkgBackendChoice::Xpm => return capture_xpm(output),
        PkgBackendChoice::Auto => {}
    }

    let mut lines: Vec<String> = Vec::new();
    let mut backend = "none";
    if util::command_exists("xpm") {
        let (xpm_lines, ok) = xpm_lines();
        if ok && !xpm_lines.is_empty() {
            lines.extend(xpm_lines);
            backend = "xpm";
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
    write_packages(output, &lines, backend)
}

fn capture_xpm(output: &std::path::Path) -> Result<String> {
    if !util::command_exists("xpm") {
        return write_packages(output, &[], "none");
    }
    let (lines, ok) = xpm_lines();
    write_packages(output, &lines, if ok { "xpm" } else { "none" })
}

fn capture_pacman(output: &std::path::Path) -> Result<String> {
    if !util::command_exists("pacman") {
        return write_packages(output, &[], "none");
    }
    match util::run_command("pacman", &util::os_args(["-Q"])) {
        Ok(result) => {
            let lines = String::from_utf8_lossy(&result.stdout)
                .lines()
                .map(ToString::to_string)
                .collect::<Vec<_>>();
            write_packages(output, &lines, "pacman")
        }
        Err(_) => write_packages(output, &[], "none"),
    }
}

fn xpm_lines() -> (Vec<String>, bool) {
    match util::run_command("xpm", &[OsString::from("query")]) {
        Ok(result) => (
            String::from_utf8_lossy(&result.stdout)
                .lines()
                .map(ToString::to_string)
                .collect(),
            result.status.success(),
        ),
        Err(_) => (Vec::new(), false),
    }
}

fn write_packages(output: &std::path::Path, lines: &[String], backend: &str) -> Result<String> {
    let mut seen = HashSet::new();
    let mut merged = Vec::new();
    for line in lines {
        let mut fields = line.split_whitespace();
        let Some(name) = fields.next() else {
            continue;
        };
        if seen.insert(name.to_string()) {
            merged.push(line.clone());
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
