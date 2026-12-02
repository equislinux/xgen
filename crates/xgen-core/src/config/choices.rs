//! Backend, boot and package-manager choices.

use std::str::FromStr;

use crate::error::{Result, XgenError};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BackendChoice {
    Auto,
    Btrfs,
    Dir,
    Off,
}

impl BackendChoice {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Btrfs => "btrfs",
            Self::Dir => "dir",
            Self::Off => "off",
        }
    }
}

impl FromStr for BackendChoice {
    type Err = XgenError;

    fn from_str(value: &str) -> Result<Self> {
        match value {
            "auto" => Ok(Self::Auto),
            "btrfs" => Ok(Self::Btrfs),
            "dir" => Ok(Self::Dir),
            "off" => Ok(Self::Off),
            other => Err(XgenError::msg(format!(
                "invalid backend '{other}' (expected auto, btrfs, dir or off)"
            ))),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BootChoice {
    Auto,
    On,
    Off,
}

impl BootChoice {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::On => "on",
            Self::Off => "off",
        }
    }
}

impl FromStr for BootChoice {
    type Err = XgenError;

    fn from_str(value: &str) -> Result<Self> {
        match value {
            "auto" => Ok(Self::Auto),
            "on" => Ok(Self::On),
            "off" => Ok(Self::Off),
            other => Err(XgenError::msg(format!(
                "invalid boot mode '{other}' (expected auto, on or off)"
            ))),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PkgBackendChoice {
    Auto,
    Xpm,
    Pacman,
}

impl PkgBackendChoice {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Xpm => "xpm",
            Self::Pacman => "pacman",
        }
    }
}

impl FromStr for PkgBackendChoice {
    type Err = XgenError;

    fn from_str(value: &str) -> Result<Self> {
        match value {
            "auto" => Ok(Self::Auto),
            "xpm" => Ok(Self::Xpm),
            "pacman" => Ok(Self::Pacman),
            other => Err(XgenError::msg(format!(
                "invalid package backend '{other}' (expected auto, xpm or pacman)"
            ))),
        }
    }
}

#[cfg(test)]
#[path = "tests/choices.rs"]
mod tests;
