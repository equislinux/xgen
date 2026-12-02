//! Home engine and state pointers.

use std::fs;

use crate::error::{Result, XgenError};
use crate::id::GenerationId;
use crate::manifest::HomeManifest;
use crate::util;

use super::config::HomeConfig;

pub struct HomeEngine {
    config: HomeConfig,
}

impl HomeEngine {
    pub fn new(config: HomeConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> &HomeConfig {
        &self.config
    }

    pub fn current(&self) -> Option<GenerationId> {
        util::read_first_line(&self.config.state.join("current"))
            .and_then(|value| GenerationId::parse(&value).ok())
    }

    pub fn current_set(&self, id: &GenerationId) -> Result<()> {
        let value = format!("{id}\n");
        util::write_atomic(&self.config.state.join("current"), value.as_bytes(), 0o644)
    }

    pub fn ids(&self) -> Result<Vec<GenerationId>> {
        let entries = match fs::read_dir(&self.config.state) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(XgenError::io_at(&self.config.state, error)),
        };
        let mut ids = Vec::new();
        for entry in entries {
            let entry = entry.map_err(|error| XgenError::io_at(&self.config.state, error))?;
            if !entry.path().is_dir() {
                continue;
            }
            let name = entry.file_name();
            let Some(name) = name.to_str() else {
                continue;
            };
            if let Ok(id) = GenerationId::parse(name) {
                ids.push(id);
            }
        }
        ids.sort();
        Ok(ids)
    }

    pub fn id_next(&self) -> Result<GenerationId> {
        let mut maximum = 0_u128;
        let entries = match fs::read_dir(&self.config.state) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(GenerationId::from_number(1));
            }
            Err(error) => return Err(XgenError::io_at(&self.config.state, error)),
        };
        for entry in entries {
            let entry = entry.map_err(|error| XgenError::io_at(&self.config.state, error))?;
            let name = entry.file_name();
            let Some(name) = name.to_str() else {
                continue;
            };
            if let Ok(id) = GenerationId::parse(name) {
                maximum = maximum.max(id.number());
            }
        }
        let next = maximum
            .checked_add(1)
            .ok_or_else(|| XgenError::msg("home generation id space exhausted"))?;
        Ok(GenerationId::from_number(next))
    }

    pub fn manifest(&self, id: &GenerationId) -> Result<HomeManifest> {
        let path = self.config.generation_dir(id).join("manifest.json");
        let bytes = fs::read(&path).map_err(|e| XgenError::io_at(&path, e))?;
        serde_json::from_slice(&bytes).map_err(XgenError::from)
    }
}
