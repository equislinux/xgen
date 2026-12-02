//! Capture parsing and generation-entry counting shared by inspection.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use crate::Engine;

pub(super) fn read_packages(path: &Path) -> Option<BTreeMap<String, String>> {
    let contents = fs::read_to_string(path).ok()?;
    let mut packages = BTreeMap::new();
    for line in contents.lines() {
        let mut fields = line.split_whitespace();
        let Some(name) = fields.next() else {
            continue;
        };
        let version = fields.next().unwrap_or("").to_string();
        packages.insert(name.to_string(), version);
    }
    Some(packages)
}

pub(super) fn read_lines(path: &Path) -> Option<BTreeSet<String>> {
    let contents = fs::read_to_string(path).ok()?;
    Some(
        contents
            .lines()
            .filter(|line| !line.is_empty())
            .map(ToString::to_string)
            .collect(),
    )
}

pub(super) fn set_changes(
    left: &BTreeSet<String>,
    right: &BTreeSet<String>,
    separator: &str,
) -> String {
    let added = right.difference(left);
    let removed = left.difference(right);
    if added.clone().next().is_none() && removed.clone().next().is_none() {
        return "  (no changes)\n".to_string();
    }
    let mut output = String::new();
    for item in added {
        output.push_str(&format!("  + {}\n", item.replace('\t', separator)));
    }
    for item in removed {
        output.push_str(&format!("  - {}\n", item.replace('\t', separator)));
    }
    output
}

pub(super) fn count_snapshots(engine: &Engine) -> crate::error::Result<u64> {
    let Ok(entries) = fs::read_dir(&engine.config().snapshots) else {
        return Ok(0);
    };
    let mut count = 0;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.as_bytes().first().is_some_and(u8::is_ascii_digit) {
            count += 1;
        }
    }
    Ok(count)
}

pub(super) fn count_entries(engine: &Engine) -> u64 {
    let mut count = 0;
    if let Ok(entries) = fs::read_dir(engine.config().boot_dir.join("loader/entries")) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with("x-gen-") && name.ends_with(".conf") {
                count += 1;
            }
        }
    }
    let grub = engine.config().boot_dir.join("grub/custom.cfg");
    if let Ok(contents) = fs::read_to_string(grub) {
        count += contents
            .lines()
            .filter(|line| line.contains("--id x-gen-"))
            .count() as u64;
    }
    count
}

#[cfg(test)]
#[path = "tests/captures.rs"]
mod tests;
