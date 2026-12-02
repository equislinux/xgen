//! Home list, status and diff.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use crate::error::{Result, XgenError};
use crate::id::GenerationId;
use crate::util;

use super::engine::HomeEngine;

impl HomeEngine {
    pub fn list(&self) -> Result<String> {
        let current = self.current();
        let mut output = format!("{:<6} {:<20} {}\n", "ID", "CREATED", "LABEL");
        let ids = self.ids()?;
        if ids.is_empty() {
            output.push_str("no home generations\n");
            return Ok(output);
        }
        for id in ids {
            let manifest = self.manifest(&id).unwrap_or_default();
            let mut display = id.to_string();
            if current.as_ref() == Some(&id) {
                display.push_str(" *");
            }
            output.push_str(&format!(
                "{:<6} {:<20} {}\n",
                display,
                if manifest.created.is_empty() {
                    "?"
                } else {
                    &manifest.created
                },
                manifest.label
            ));
        }
        Ok(output)
    }

    pub fn status(&self) -> Result<String> {
        let mut output = String::new();
        output.push_str(&format!("store:      {}\n", self.config().state.display()));
        output.push_str(&format!("home:       {}\n", self.config().home.display()));
        let Some(current) = self.current() else {
            output.push_str("current:    none\n");
            return Ok(output);
        };
        let manifest = self.manifest(&current)?;
        output.push_str(&format!("current:    {current}\n"));
        output.push_str(&format!("created:    {}\n", manifest.created));
        output.push_str(&format!("label:      {}\n", manifest.label));
        output.push_str(&format!("paths:      {}\n", manifest.paths));
        let now = util::bytes_sha256(self.listing()?.as_bytes());
        if !manifest.sha256.is_empty() && manifest.sha256 != now {
            output.push_str(&format!(
                "drift:      dotfiles changed since generation {current} (x gen home new)\n"
            ));
        }
        Ok(output)
    }

    pub fn status_json(&self) -> Result<String> {
        let current = self.current();
        let (created, label, paths, drift) = if let Some(current) = &current {
            let manifest = self.manifest(current)?;
            let now = util::bytes_sha256(self.listing()?.as_bytes());
            (
                manifest.created,
                manifest.label,
                manifest.paths,
                !manifest.sha256.is_empty() && manifest.sha256 != now,
            )
        } else {
            (String::new(), String::new(), 0, false)
        };
        Ok(serde_json::json!({
            "schema": 1,
            "store": self.config().state.display().to_string(),
            "home": self.config().home.display().to_string(),
            "current": current.map_or_else(String::new, |id| id.to_string()),
            "created": created,
            "label": label,
            "paths": paths,
            "drift": drift,
        })
        .to_string())
    }

    pub fn diff(&self, left: &GenerationId, right: &GenerationId) -> Result<String> {
        self.manifest(left)
            .map_err(|_| XgenError::msg("usage: x gen home diff <id-a> <id-b>"))?;
        self.manifest(right)
            .map_err(|_| XgenError::msg("usage: x gen home diff <id-a> <id-b>"))?;
        let left_files = read_listing(&self.config().generation_dir(left).join("files.sha256"))?;
        let right_files = read_listing(&self.config().generation_dir(right).join("files.sha256"))?;
        let mut output = format!("home generation {left} -> {right}\n\n");
        let mut lines = Vec::new();
        for (path, hash) in &right_files {
            match left_files.get(path) {
                None => lines.push(format!("  + {path}")),
                Some(old) if old != hash => lines.push(format!("  ~ {path}")),
                Some(_) => {}
            }
        }
        for path in left_files.keys() {
            if !right_files.contains_key(path) {
                lines.push(format!("  - {path}"));
            }
        }
        lines.sort();
        if lines.is_empty() {
            output.push_str("  (no changes)\n");
        } else {
            for line in lines {
                output.push_str(&line);
                output.push('\n');
            }
        }
        Ok(output)
    }
}

fn read_listing(path: &Path) -> Result<BTreeMap<String, String>> {
    let contents = fs::read_to_string(path).map_err(|e| XgenError::io_at(path, e))?;
    let mut entries = BTreeMap::new();
    for line in contents.lines() {
        let Some((file, hash)) = line.split_once('\t') else {
            continue;
        };
        entries.insert(file.to_string(), hash.to_string());
    }
    Ok(entries)
}
