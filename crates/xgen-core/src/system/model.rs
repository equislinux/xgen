//! `system.toml` schema.

use std::fs;
use std::path::Path;

use serde::Deserialize;

use crate::error::{Result, XgenError};

#[derive(Clone, Debug, Default, Deserialize)]
pub(super) struct SystemFile {
    #[serde(default)]
    pub system: SystemSection,
    #[serde(default)]
    pub packages: PackagesSection,
    #[serde(default)]
    pub services: ServicesSection,
    #[serde(default)]
    pub theme: ThemeSection,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub(super) struct SystemSection {
    #[serde(default)]
    pub hostname: Option<String>,
    #[serde(default)]
    pub timezone: Option<String>,
    #[serde(default)]
    pub locale: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub(super) struct PackagesSection {
    #[serde(default)]
    pub explicit: Vec<String>,
    #[serde(default)]
    pub prune: bool,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub(super) struct ServicesSection {
    #[serde(default)]
    pub enable: Vec<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub(super) struct ThemeSection {
    #[serde(default)]
    pub name: Option<String>,
}

pub(super) fn load(file: &Path) -> Result<SystemFile> {
    let contents = fs::read_to_string(file).map_err(|e| XgenError::io_at(file, e))?;
    toml::from_str(&contents)
        .map_err(|error| XgenError::msg(format!("invalid system file {}: {error}", file.display())))
}

#[cfg(test)]
#[path = "tests/model.rs"]
mod tests;
