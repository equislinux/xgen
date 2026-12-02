//! Generation id enumeration and allocation.

use std::fs;
use std::io::ErrorKind;

use crate::Engine;
use crate::error::{Result, XgenError};
use crate::id::GenerationId;

impl Engine {
    pub fn generation_ids(&self) -> Result<Vec<GenerationId>> {
        let dir = &self.config().generations;
        let entries = match fs::read_dir(dir) {
            Ok(entries) => entries,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(XgenError::io_at(dir, error)),
        };
        let mut ids = Vec::new();
        for entry in entries {
            let entry = entry.map_err(|error| XgenError::io_at(dir, error))?;
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            if !file_type.is_dir() {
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
        for directory in [&self.config().generations, &self.config().snapshots] {
            let entries = match fs::read_dir(directory) {
                Ok(entries) => entries,
                Err(error) if error.kind() == ErrorKind::NotFound => continue,
                Err(error) => return Err(XgenError::io_at(directory, error)),
            };
            for entry in entries {
                let entry = entry.map_err(|error| XgenError::io_at(directory, error))?;
                let name = entry.file_name();
                let Some(name) = name.to_str() else {
                    continue;
                };
                if let Ok(id) = GenerationId::parse(name) {
                    maximum = maximum.max(id.number());
                }
            }
        }
        let next = maximum
            .checked_add(1)
            .ok_or_else(|| XgenError::msg("generation id space exhausted"))?;
        Ok(GenerationId::from_number(next))
    }
}

#[cfg(test)]
#[path = "tests/ids.rs"]
mod tests;
