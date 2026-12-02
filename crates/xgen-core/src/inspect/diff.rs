//! `xgen diff`.

use crate::Engine;
use crate::error::{Result, XgenError};
use crate::id::GenerationId;

use super::captures::{read_lines, read_packages, set_changes};
use super::format::nonempty;

pub fn diff(engine: &Engine, left: &GenerationId, right: &GenerationId) -> Result<String> {
    engine.check_state_readable()?;
    if !engine.manifest_exists(left) {
        return Err(XgenError::GenerationNotFound(left.to_string()));
    }
    if !engine.manifest_exists(right) {
        return Err(XgenError::GenerationNotFound(right.to_string()));
    }
    let left_manifest = engine.manifest(left)?;
    let right_manifest = engine.manifest(right)?;
    let left_dir = engine.gen_dir(left);
    let right_dir = engine.gen_dir(right);
    let mut output = format!("generation {left} -> {right}\n\n");

    output.push_str("packages:\n");
    let left_packages = read_packages(&left_dir.join("packages.tsv"));
    let right_packages = read_packages(&right_dir.join("packages.tsv"));
    match (left_packages, right_packages) {
        (Some(left_packages), Some(right_packages)) => {
            let mut added = Vec::new();
            let mut removed = Vec::new();
            let mut updated = Vec::new();
            for (name, version) in &right_packages {
                match left_packages.get(name) {
                    None => added.push(format!("  + {name} {version}")),
                    Some(old) if old != version => {
                        updated.push(format!("  ~ {name} {old} -> {version}"));
                    }
                    Some(_) => {}
                }
            }
            for (name, version) in &left_packages {
                if !right_packages.contains_key(name) {
                    removed.push(format!("  - {name} {version}"));
                }
            }
            added.sort();
            removed.sort();
            updated.sort();
            if added.is_empty() && removed.is_empty() && updated.is_empty() {
                output.push_str("  (no changes)\n");
            } else {
                for line in added.into_iter().chain(removed).chain(updated) {
                    output.push_str(&line);
                    output.push('\n');
                }
            }
        }
        _ => output.push_str("  (not captured)\n"),
    }
    output.push('\n');

    output.push_str("services:\n");
    let left_services = read_lines(&left_dir.join("services.txt"));
    let right_services = read_lines(&right_dir.join("services.txt"));
    match (left_services, right_services) {
        (Some(left_services), Some(right_services)) => {
            output.push_str(&set_changes(&left_services, &right_services, ""));
        }
        _ => output.push_str("  (not captured)\n"),
    }
    output.push('\n');

    output.push_str("migrations:\n");
    let left_migrations = read_lines(&left_dir.join("migrations.txt"));
    let right_migrations = read_lines(&right_dir.join("migrations.txt"));
    match (left_migrations, right_migrations) {
        (Some(left_migrations), Some(right_migrations)) => {
            output.push_str(&set_changes(&left_migrations, &right_migrations, " "));
        }
        _ => output.push_str("  (not captured)\n"),
    }
    output.push('\n');

    output.push_str(&format!(
        "kernel:     {} -> {}\n",
        nonempty(&left_manifest.kernel.release),
        nonempty(&right_manifest.kernel.release)
    ));
    output.push_str(&format!(
        "/etc:       {} -> {}\n",
        nonempty(&left_manifest.configs.etc_sha256),
        nonempty(&right_manifest.configs.etc_sha256)
    ));
    output.push_str(&format!(
        "root:       {} -> {}\n",
        left_manifest.root_subvol, right_manifest.root_subvol
    ));
    Ok(output)
}
