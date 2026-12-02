//! Engine handle shared by every operation module.

use std::path::{Path, PathBuf};

use tempfile::TempDir;

use crate::backend::{self, Backend};
use crate::config::Config;
use crate::error::{Result, XgenError};
use crate::id::GenerationId;
use crate::util;

pub struct Engine {
    config: Config,
}

impl Engine {
    pub fn new(config: Config) -> Self {
        Self { config }
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    pub fn config_mut(&mut self) -> &mut Config {
        &mut self.config
    }

    pub fn into_config(self) -> Config {
        self.config
    }

    pub fn tempdir(&self) -> Result<TempDir> {
        let parent = self.config.temp_dir_path();
        util::ensure_dir(&parent)?;
        tempfile::Builder::new()
            .prefix("xgen-")
            .tempdir_in(&parent)
            .map_err(|error| XgenError::msg(format!("cannot create temp dir: {error}")))
    }

    pub fn backend(&self) -> Result<Backend> {
        backend::resolve(&self.config)
    }

    pub fn supported(&self) -> Result<bool> {
        Ok(self.backend()? != Backend::Off)
    }

    pub fn gen_dir(&self, id: &GenerationId) -> PathBuf {
        self.config.gen_dir(id)
    }

    pub fn manifest_path(&self, id: &GenerationId) -> PathBuf {
        self.config.manifest_path(id)
    }

    pub fn snapshot_path(&self, id: &GenerationId) -> PathBuf {
        self.config.snapshot_path(id)
    }

    pub fn path_exists(path: &Path) -> bool {
        std::fs::symlink_metadata(path).is_ok()
    }
}
