//! `xgen verify`.

use crate::Engine;
use crate::capture;
use crate::error::{Result, XgenError};
use crate::hash;
use crate::id::GenerationId;

use super::captures::{read_lines, read_packages};
use super::types::VerifyReport;

pub fn verify(engine: &Engine, id: Option<&GenerationId>) -> Result<VerifyReport> {
    let id = match id {
        Some(id) => id.clone(),
        None => engine
            .current()
            .ok_or_else(|| XgenError::msg("no generation to verify; pass an id"))?,
    };
    if !engine.manifest_exists(&id) {
        return Err(XgenError::GenerationNotFound(id.to_string()));
    }
    engine.check_state_readable()?;
    let temp = engine.tempdir()?;
    let live_packages_path = temp.path().join("packages.tsv");
    let live_services_path = temp.path().join("services.txt");
    let live_migrations_path = temp.path().join("migrations.txt");
    capture::capture_packages(engine, &live_packages_path)?;
    capture::capture_services(engine, &live_services_path)?;
    capture::capture_migrations(engine, &live_migrations_path)?;

    let directory = engine.gen_dir(&id);
    let mut drift = 0_usize;
    let mut output = format!("verifying live system against generation {id}\n\n");

    output.push_str("packages:\n");
    let captured = read_packages(&directory.join("packages.tsv"));
    let live = read_packages(&live_packages_path);
    match (captured, live) {
        (Some(captured), Some(live)) => {
            let mut lines = Vec::new();
            for (name, version) in &live {
                match captured.get(name) {
                    None => lines.push(format!("  + {name} {version}")),
                    Some(old) if old != version => {
                        lines.push(format!("  ~ {name} {old} -> {version}"));
                    }
                    Some(_) => {}
                }
            }
            for (name, version) in &captured {
                if !live.contains_key(name) {
                    lines.push(format!("  - {name} {version}"));
                }
            }
            lines.sort();
            if lines.is_empty() {
                output.push_str("  (match)\n");
            } else {
                drift += lines.len();
                for line in lines {
                    output.push_str(&line);
                    output.push('\n');
                }
            }
        }
        _ => output.push_str("  (not captured)\n"),
    }
    output.push('\n');

    output.push_str("services:\n");
    let captured = read_lines(&directory.join("services.txt"));
    let live = read_lines(&live_services_path);
    match (captured, live) {
        (Some(captured), Some(live)) => {
            let added: Vec<&String> = live.difference(&captured).collect();
            let missing: Vec<&String> = captured.difference(&live).collect();
            if added.is_empty() && missing.is_empty() {
                output.push_str("  (match)\n");
            } else {
                for service in &added {
                    output.push_str(&format!("  + {service}\n"));
                }
                for service in &missing {
                    output.push_str(&format!("  - {service}\n"));
                }
                drift += added.len() + missing.len();
            }
        }
        _ => output.push_str("  (not captured)\n"),
    }
    output.push('\n');

    output.push_str("migrations:\n");
    let captured = read_lines(&directory.join("migrations.txt"));
    let live = read_lines(&live_migrations_path);
    match (captured, live) {
        (Some(captured), Some(live)) => {
            let added: Vec<&String> = live.difference(&captured).collect();
            let missing: Vec<&String> = captured.difference(&live).collect();
            if added.is_empty() && missing.is_empty() {
                output.push_str("  (match)\n");
            } else {
                for migration in &added {
                    output.push_str(&format!("  + {}\n", migration.replace('\t', " ")));
                }
                for migration in &missing {
                    output.push_str(&format!("  - {}\n", migration.replace('\t', " ")));
                }
                drift += added.len() + missing.len();
            }
        }
        _ => output.push_str("  (not captured)\n"),
    }
    output.push('\n');

    let manifest = engine.manifest(&id)?;
    output.push_str(&format!("/etc sha256: {}\n", manifest.configs.etc_sha256));
    if let Some(now) = hash::hash_tree(&engine.config().root.join("etc"))? {
        if !manifest.configs.etc_sha256.is_empty()
            && manifest.configs.etc_sha256 != "n/a"
            && manifest.configs.etc_sha256 != now
        {
            output.push_str(&format!("             live: {now} (changed)\n"));
            drift += 1;
        }
    }
    let now_kernel = capture::kernel_release(engine);
    output.push_str(&format!("kernel:      {}\n", manifest.kernel.release));
    if !manifest.kernel.release.is_empty() && manifest.kernel.release != now_kernel {
        output.push_str(&format!("             live: {now_kernel} (changed)\n"));
        drift += 1;
    }

    Ok(VerifyReport {
        text: output,
        drift,
    })
}
