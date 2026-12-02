//! Host-level captures: hostname, kernel release and tooling version.

use std::fs;

use crate::Engine;
use crate::util;

pub fn kernel_release(engine: &Engine) -> String {
    if let Some(value) = &engine.config().kernel_release {
        return value.clone();
    }
    let running = util::run_command("uname", &util::os_args(["-r"]))
        .ok()
        .filter(|output| output.status.success())
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_string())
        .unwrap_or_default();
    if !running.is_empty()
        && engine
            .config()
            .root
            .join("usr/lib/modules")
            .join(&running)
            .is_dir()
    {
        return running;
    }
    let modules = engine.config().root.join("usr/lib/modules");
    let mut newest: Option<String> = None;
    if let Ok(entries) = fs::read_dir(&modules) {
        for entry in entries.flatten() {
            if !entry.path().is_dir() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            newest = Some(match newest {
                Some(current) if util::version_cmp(&name, &current).is_lt() => current,
                _ => name,
            });
        }
    }
    if let Some(newest) = newest {
        return newest;
    }
    if running.is_empty() {
        "unknown".to_string()
    } else {
        running
    }
}

pub fn tooling_version(engine: &Engine) -> String {
    if let Some(value) = &engine.config().tooling_version {
        return value.clone();
    }
    if util::command_exists("xpm") {
        if let Ok(result) = util::run_command("xpm", &util::os_args(["query", "x-scripts"])) {
            if result.status.success() {
                if let Some(version) = first_field_match(&result.stdout, "x-scripts") {
                    return version;
                }
            }
        }
    }
    if util::command_exists("pacman") {
        if let Ok(result) = util::run_command("pacman", &util::os_args(["-Q", "x-scripts"])) {
            if result.status.success() {
                if let Some(version) = first_field_match(&result.stdout, "x-scripts") {
                    return version;
                }
            }
        }
    }
    "unknown".to_string()
}

fn first_field_match(output: &[u8], name: &str) -> Option<String> {
    let text = String::from_utf8_lossy(output);
    for line in text.lines() {
        let mut fields = line.split_whitespace();
        if fields.next() == Some(name) {
            return fields.next().map(ToString::to_string);
        }
    }
    None
}

pub fn hostname(engine: &Engine) -> String {
    if let Some(value) = util::read_first_line(&engine.config().root.join("etc/hostname")) {
        if !value.is_empty() {
            return value;
        }
    }
    util::run_command("uname", &util::os_args(["-n"]))
        .ok()
        .filter(|output| output.status.success())
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "unknown".to_string())
}

#[cfg(test)]
#[path = "tests/host.rs"]
mod tests;
