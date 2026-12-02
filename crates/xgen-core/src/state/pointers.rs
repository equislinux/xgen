//! `current` and `pending` state pointers.

use std::fs;
use std::io::ErrorKind;

use crate::Engine;
use crate::error::{Result, XgenError};
use crate::id::GenerationId;
use crate::util;

impl Engine {
    pub fn current(&self) -> Option<GenerationId> {
        util::read_first_line(&self.config().current_file)
            .and_then(|value| GenerationId::parse(&value).ok())
    }

    pub fn current_set(&self, id: &GenerationId) -> Result<()> {
        let value = format!("{id}\n");
        util::write_atomic(&self.config().current_file, value.as_bytes(), 0o644)
    }

    pub fn pending(&self) -> Option<GenerationId> {
        util::read_first_line(&self.config().pending_file())
            .and_then(|value| GenerationId::parse(&value).ok())
    }

    pub fn pending_set(&self, id: &GenerationId) -> Result<()> {
        let value = format!("{id}\n");
        util::write_atomic(&self.config().pending_file(), value.as_bytes(), 0o644)
    }

    pub fn pending_clear(&self) -> Result<()> {
        match fs::remove_file(self.config().pending_file()) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
            Err(error) => Err(XgenError::io_at(self.config().pending_file(), error)),
        }
    }
}

#[cfg(test)]
#[path = "tests/pointers.rs"]
mod tests;
