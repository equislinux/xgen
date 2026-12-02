//! State directory access grouped by concern.

mod ids;
mod manifests;
mod pointers;
mod running;

use std::fs;
use std::io::ErrorKind;

use crate::Engine;
use crate::config::BackendChoice;
use crate::error::{Result, XgenError};
use crate::util;

impl Engine {
    /// Read commands must fail with an actionable message instead of looking
    /// like an empty state when `/var/lib/x` is root-only.
    pub fn check_state_readable(&self) -> Result<()> {
        let dir = &self.config().generations;
        if !dir.is_dir() {
            return Ok(());
        }
        match fs::read_dir(dir) {
            Ok(_) => Ok(()),
            Err(error) if error.kind() == ErrorKind::PermissionDenied && !util::is_root() => {
                Err(XgenError::StateRootOnly { path: dir.clone() })
            }
            Err(error) => Err(XgenError::io_at(dir, error)),
        }
    }

    pub fn backend_choice(&self) -> BackendChoice {
        self.config().backend
    }
}
