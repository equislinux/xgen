//! Directory backend used by tests, WSL and degraded environments.

use std::path::Path;

use crate::error::{Result, XgenError};
use crate::util;

pub fn create_snapshot(source: &Path, destination: &Path) -> Result<()> {
    if source == Path::new("/") {
        return Err(XgenError::msg("dir backend refuses to copy /"));
    }
    util::ensure_dir(destination)?;
    util::copy_tree_contents(source, destination)
}

pub fn delete_snapshot(path: &Path) -> Result<()> {
    util::remove_path(path)
}
