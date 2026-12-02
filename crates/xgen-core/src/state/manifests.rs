//! Manifest, pinned marker and snapshot access.

use crate::Engine;
use crate::error::{Result, XgenError};
use crate::id::GenerationId;
use crate::manifest::Manifest;

impl Engine {
    pub fn manifest(&self, id: &GenerationId) -> Result<Manifest> {
        let path = self.manifest_path(id);
        if !path.is_file() {
            return Err(XgenError::GenerationNotFound(id.to_string()));
        }
        Manifest::read(&path)
    }

    pub fn manifest_exists(&self, id: &GenerationId) -> bool {
        self.manifest_path(id).is_file()
    }

    pub fn is_pinned(&self, id: &GenerationId) -> bool {
        self.gen_dir(id).join("pinned").is_file()
    }

    pub fn snapshot_exists(&self, id: &GenerationId) -> bool {
        Self::path_exists(&self.snapshot_path(id))
    }
}
