//! Running generation detection and subvolume/cmdline helpers.

use std::ffi::OsString;
use std::fs;

use crate::Engine;
use crate::backend::Backend;
use crate::error::{Result, XgenError};
use crate::id::GenerationId;
use crate::util;

impl Engine {
    pub fn running_id(&self) -> Result<Option<GenerationId>> {
        if let Some(value) = &self.config().running {
            return GenerationId::parse(value).map(Some);
        }
        let Some(cmdline) = self.read_proc_cmdline() else {
            return Ok(None);
        };
        let Some(subvol) = subvol_from_cmdline(&cmdline) else {
            return Ok(None);
        };
        for id in self.generation_ids()? {
            let manifest = match self.manifest(&id) {
                Ok(manifest) => manifest,
                Err(XgenError::GenerationNotFound(_)) => continue,
                Err(error) => return Err(error),
            };
            if manifest.root_subvol == subvol {
                return Ok(Some(id));
            }
        }
        Ok(None)
    }

    pub fn cmdline(&self) -> String {
        if let Some(value) = &self.config().cmdline {
            return value.clone();
        }
        self.read_proc_cmdline().unwrap_or_default()
    }

    fn read_proc_cmdline(&self) -> Option<String> {
        fs::read_to_string("/proc/cmdline")
            .ok()
            .map(|value| value.trim_end_matches(['\n', '\r']).to_string())
    }

    pub fn subvol_prefix(&self) -> Result<String> {
        if let Some(value) = &self.config().subvol_prefix {
            return Ok(value.clone());
        }
        if self.backend()? == Backend::Btrfs {
            let args = vec![
                OsString::from("-n"),
                OsString::from("-o"),
                OsString::from("FSROOT"),
                OsString::from("-T"),
                self.config().snapshots.as_os_str().to_os_string(),
            ];
            if let Ok(output) = util::run_command("findmnt", &args) {
                if output.status.success() {
                    let text = String::from_utf8_lossy(&output.stdout);
                    let fsroot = text.lines().next().unwrap_or("").trim();
                    if !fsroot.is_empty() && fsroot != "/" {
                        return Ok(fsroot.to_string());
                    }
                }
            }
        }
        Ok(self.config().snapshots.to_string_lossy().into_owned())
    }

    pub fn default_subvol(&self, id: &GenerationId) -> Result<String> {
        if let Some(value) = &self.config().live_subvol {
            return Ok(value.clone());
        }
        if self.backend()? == Backend::Btrfs {
            return Ok(format!("{}/{id}", self.subvol_prefix()?));
        }
        Ok(format!("/fake/{id}"))
    }

    pub fn cmdline_for_gen(&self, id: &GenerationId) -> Result<String> {
        let manifest = self.manifest(id)?;
        let subvol = if manifest.root_subvol.is_empty() {
            self.default_subvol(id)?
        } else {
            manifest.root_subvol.clone()
        };
        let mut tokens: Vec<&str> = manifest
            .cmdline
            .split_whitespace()
            .filter(|token| !token.starts_with("rootflags="))
            .collect();
        if !tokens.contains(&"rw") {
            tokens.push("rw");
        }
        Ok(format!("{} rootflags=subvol={subvol}", tokens.join(" ")))
    }
}

fn subvol_from_cmdline(cmdline: &str) -> Option<String> {
    for token in cmdline.split_whitespace() {
        let Some(flags) = token.strip_prefix("rootflags=") else {
            continue;
        };
        for flag in flags.split(',') {
            if let Some(subvol) = flag.strip_prefix("subvol=") {
                return Some(subvol.to_string());
            }
        }
    }
    None
}

#[cfg(test)]
#[path = "tests/running.rs"]
mod tests;
