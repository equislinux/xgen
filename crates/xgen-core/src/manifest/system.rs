//! Manifest schema 2 for system generations.

use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::{Result, XgenError};
use crate::util;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Manifest {
    #[serde(default)]
    pub schema: u32,
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub parent: Option<String>,
    #[serde(default)]
    pub reason: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub created: String,
    #[serde(default)]
    pub hostname: String,
    #[serde(default)]
    pub backend: String,
    #[serde(default)]
    pub package_backend: String,
    #[serde(default)]
    pub root_subvol: String,
    #[serde(default)]
    pub x_scripts: String,
    #[serde(default)]
    pub kernel: KernelInfo,
    #[serde(default)]
    pub cmdline: String,
    #[serde(default)]
    pub configs: ConfigInfo,
    #[serde(default)]
    pub packages: PackageInfo,
    #[serde(default)]
    pub services: CountInfo,
    #[serde(default)]
    pub migrations: CountInfo,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct KernelInfo {
    #[serde(default)]
    pub release: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ConfigInfo {
    #[serde(default)]
    pub etc_sha256: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct PackageInfo {
    #[serde(default)]
    pub count: u64,
    #[serde(default)]
    pub sha256: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CountInfo {
    #[serde(default)]
    pub count: u64,
}

impl Manifest {
    pub fn read(path: &Path) -> Result<Self> {
        let data = fs::read(path).map_err(|e| XgenError::io_at(path, e))?;
        serde_json::from_slice(&data).map_err(XgenError::from)
    }

    pub fn write(&self, path: &Path) -> Result<()> {
        let mut bytes = serde_json::to_vec_pretty(self)?;
        bytes.push(b'\n');
        util::write_atomic(path, &bytes, 0o644)
    }
}

#[cfg(test)]
#[path = "tests/system.rs"]
mod tests;
