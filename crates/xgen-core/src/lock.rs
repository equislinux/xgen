//! Advisory lock for mutating state operations.

use std::fs::{File, OpenOptions};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use fs2::FileExt;

use crate::error::{Result, XgenError};
use crate::util;

pub struct StateLock {
    _file: File,
}

impl StateLock {
    pub fn acquire(state: &Path) -> Result<Self> {
        util::ensure_dir(state)?;
        let path = state.join(".lock");
        let file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(&path)
            .map_err(|e| XgenError::io_at(&path, e))?;
        let _ = file.set_permissions(std::fs::Permissions::from_mode(0o600));
        file.try_lock_exclusive().map_err(|error| {
            XgenError::msg(format!(
                "another xgen operation is running ({error}): {}",
                path.display()
            ))
        })?;
        Ok(Self { _file: file })
    }
}
