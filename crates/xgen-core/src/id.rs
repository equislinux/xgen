//! Generation identifiers.
//!
//! The on-disk format is the zero-padded decimal number allocated by the Bash
//! engine (`0001`, `0002`, ...). Keeping the identifier in a newtype prevents
//! arbitrary strings from ever reaching a path join.

use std::cmp::Ordering;
use std::fmt;

use crate::error::{Result, XgenError};

#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct GenerationId(String);

impl GenerationId {
    pub fn parse(value: &str) -> Result<Self> {
        let valid = value.len() >= 4
            && value.bytes().all(|b| b.is_ascii_digit())
            && value.parse::<u128>().is_ok();
        if !valid {
            return Err(XgenError::InvalidGenerationId(value.to_string()));
        }
        Ok(Self(value.to_string()))
    }

    pub fn from_number(number: u128) -> Self {
        Self(format!("{number:04}"))
    }

    pub fn number(&self) -> u128 {
        self.0.parse().unwrap_or(u128::MAX)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn into_string(self) -> String {
        self.0
    }
}

impl fmt::Display for GenerationId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Ord for GenerationId {
    fn cmp(&self, other: &Self) -> Ordering {
        self.number()
            .cmp(&other.number())
            .then_with(|| self.0.cmp(&other.0))
    }
}

impl PartialOrd for GenerationId {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[cfg(test)]
#[path = "id/tests.rs"]
mod tests;
