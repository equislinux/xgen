//! Backend selection and operating-system operations.

pub mod btrfs;
pub mod dir;

use std::ffi::OsString;

use crate::config::{BackendChoice, Config};
use crate::error::Result;
use crate::util;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Backend {
    Btrfs,
    Dir,
    Off,
}

impl Backend {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Btrfs => "btrfs",
            Self::Dir => "dir",
            Self::Off => "off",
        }
    }
}

pub fn resolve(config: &Config) -> Result<Backend> {
    match config.backend {
        BackendChoice::Btrfs => Ok(Backend::Btrfs),
        BackendChoice::Dir => Ok(Backend::Dir),
        BackendChoice::Off => Ok(Backend::Off),
        BackendChoice::Auto => {
            if util::command_exists("btrfs") && fs_type(&config.root).as_deref() == Some("btrfs") {
                Ok(Backend::Btrfs)
            } else {
                Ok(Backend::Off)
            }
        }
    }
}

pub fn fs_type(path: &std::path::Path) -> Option<String> {
    let args = vec![
        OsString::from("-f"),
        OsString::from("-c"),
        OsString::from("%T"),
        path.as_os_str().to_os_string(),
    ];
    let output = util::run_command("stat", &args).ok()?;
    if !output.status.success() {
        return None;
    }
    let value = String::from_utf8_lossy(&output.stdout).trim().to_string();
    (!value.is_empty()).then_some(value)
}

#[cfg(test)]
#[path = "tests/backend.rs"]
mod tests;
