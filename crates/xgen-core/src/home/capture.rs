//! Home capture, listings and include-copy rules.

use std::fs;
use std::path::{Path, PathBuf};

use walkdir::WalkDir;

use crate::Reporter;
use crate::error::{Result, XgenError};
use crate::id::GenerationId;
use crate::manifest::HomeManifest;
use crate::util;

use super::engine::HomeEngine;

impl HomeEngine {
    pub fn new_generation(&self, label: &str, reporter: &dyn Reporter) -> Result<GenerationId> {
        if !self.config().home.is_dir() {
            return Err(XgenError::msg(format!(
                "home not found: {}",
                self.config().home.display()
            )));
        }
        let id = self.id_next()?;
        let directory = self.config().generation_dir(&id);
        if directory.exists() {
            return Err(XgenError::msg(format!(
                "home generation {id} already exists"
            )));
        }
        let files = directory.join("files");
        util::ensure_dir(&files)?;

        let mut count = 0_u64;
        for include in &self.config().include {
            let source = self.config().home.join(include);
            if !source.exists() {
                continue;
            }
            copy_include(&self.config().home, include, &files, &self.config().exclude)?;
            count += 1;
        }
        let listing = self.listing()?;
        util::write_atomic(&directory.join("files.sha256"), listing.as_bytes(), 0o644)?;
        let sha256 = util::bytes_sha256(listing.as_bytes());
        let parent = self.current();
        let manifest = HomeManifest {
            schema: 1,
            id: id.to_string(),
            parent: parent.map(|id| id.to_string()),
            label: label.to_string(),
            created: util::now_rfc3339(),
            home: self.config().home.display().to_string(),
            include: self.config().include.join(" "),
            paths: count,
            sha256,
        };
        let bytes = serde_json::to_vec_pretty(&manifest)?;
        util::write_atomic(&directory.join("manifest.json"), &bytes, 0o644)?;
        self.current_set(&id)?;
        reporter.log(&format!(
            "home generation {id} recorded{}",
            if label.is_empty() {
                String::new()
            } else {
                format!(" (label: {label})")
            }
        ));
        Ok(id)
    }

    pub fn auto_new(&self, label: &str, reporter: &dyn Reporter) -> Result<Option<GenerationId>> {
        if self.config().skip {
            return Ok(None);
        }
        match self.new_generation(label, reporter) {
            Ok(id) => Ok(Some(id)),
            Err(error) => {
                reporter.warn(&format!("home generation ({label}) failed: {error}"));
                Ok(None)
            }
        }
    }

    pub fn listing(&self) -> Result<String> {
        let mut entries: Vec<(String, String)> = Vec::new();
        for include in &self.config().include {
            let source = self.config().home.join(include);
            if !source.exists() {
                continue;
            }
            if source.is_dir() {
                let root = fs::canonicalize(&source).unwrap_or_else(|_| source.clone());
                let mut files = Vec::new();
                for entry in WalkDir::new(&root)
                    .follow_links(false)
                    .min_depth(1)
                    .into_iter()
                    .filter_map(std::result::Result::ok)
                {
                    if !entry.file_type().is_file() {
                        continue;
                    }
                    let relative = entry
                        .path()
                        .strip_prefix(&root)
                        .map_err(|_| XgenError::msg("home listing escaped its root"))?;
                    let display = format!("{include}/{}", util::path_to_slash(relative));
                    if path_excluded(&display, &self.config().exclude) {
                        continue;
                    }
                    files.push((display, entry.path().to_path_buf()));
                }
                files.sort_by(|left, right| left.0.as_bytes().cmp(right.0.as_bytes()));
                for (display, path) in files {
                    entries.push((display, util::file_sha256(&path)?));
                }
            } else {
                if path_excluded(include, &self.config().exclude) {
                    continue;
                }
                entries.push((include.clone(), util::file_sha256(&source)?));
            }
        }
        entries.sort_by(|left, right| {
            left.0
                .as_bytes()
                .cmp(right.0.as_bytes())
                .then_with(|| left.1.as_bytes().cmp(right.1.as_bytes()))
        });
        let mut output = String::new();
        for (path, hash) in entries {
            output.push_str(&format!("{path}\t{hash}\n"));
        }
        Ok(output)
    }
}

fn copy_include(home: &Path, include: &str, destination: &Path, exclude: &[String]) -> Result<()> {
    let source = home.join(include);
    if !source.is_dir() {
        if let Some(parent) = destination.join(include).parent() {
            util::ensure_dir(parent)?;
        }
        util::copy_path(&source, &destination.join(include))?;
        return Ok(());
    }
    let root = fs::canonicalize(&source).unwrap_or_else(|_| source.clone());
    let mut entries: Vec<PathBuf> = WalkDir::new(&root)
        .follow_links(false)
        .min_depth(1)
        .into_iter()
        .filter_map(std::result::Result::ok)
        .map(|entry| entry.path().to_path_buf())
        .collect();
    entries.sort_by(|left, right| {
        let left = left.strip_prefix(&root).unwrap_or(left);
        let right = right.strip_prefix(&root).unwrap_or(right);
        left.as_os_str()
            .as_encoded_bytes()
            .cmp(right.as_os_str().as_encoded_bytes())
    });
    for entry in entries {
        let relative = entry
            .strip_prefix(&root)
            .map_err(|_| XgenError::msg("home include escaped its root"))?;
        let display = format!("{include}/{}", util::path_to_slash(relative));
        if path_excluded(&display, exclude) {
            continue;
        }
        let target = destination.join(include).join(relative);
        let metadata = fs::symlink_metadata(&entry).map_err(|e| XgenError::io_at(&entry, e))?;
        if metadata.is_dir() {
            util::ensure_dir(&target)?;
        } else {
            if let Some(parent) = target.parent() {
                util::ensure_dir(parent)?;
            }
            util::copy_path(&entry, &target)?;
        }
    }
    Ok(())
}

pub(super) fn path_excluded(path: &str, exclude: &[String]) -> bool {
    path.split('/')
        .any(|component| exclude.iter().any(|pattern| component == pattern))
}

#[cfg(test)]
#[path = "tests/capture.rs"]
mod tests;
