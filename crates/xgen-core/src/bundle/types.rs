//! Bundle options, outcomes and encryption modes.

use std::path::PathBuf;

use crate::id::GenerationId;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Encryption {
    None,
    Symmetric,
    Recipients,
}

#[derive(Clone, Debug)]
pub struct ExportOptions {
    pub id: GenerationId,
    pub output: Option<PathBuf>,
    pub with_data: bool,
    pub sign: bool,
    pub encryption: Encryption,
    pub recipients: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct ExportOutcome {
    pub path: PathBuf,
    pub signature: Option<PathBuf>,
}

#[derive(Clone, Debug)]
pub struct ImportOptions {
    pub file: PathBuf,
    pub force: bool,
    pub allow_metadata_only: bool,
}
