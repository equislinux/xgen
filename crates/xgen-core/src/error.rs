//! Typed errors for the generation engine.
//!
//! Public APIs return [`XgenError`]; the CLI is responsible for rendering the
//! message and choosing an exit code. Messages that mirror the Bash engine keep
//! their historical wording because scripts and documentation match on them.

use std::path::PathBuf;

use thiserror::Error;

pub type Result<T> = std::result::Result<T, XgenError>;

#[derive(Debug, Error)]
pub enum XgenError {
    #[error("invalid generation id '{0}' (expected at least four digits)")]
    InvalidGenerationId(String),

    #[error("generation {0} not found")]
    GenerationNotFound(String),

    #[error("generations are not supported on this system")]
    Unsupported,

    #[error("generation state is root-only ({path:?}); re-run with sudo")]
    StateRootOnly { path: PathBuf },

    #[error("bundle not found: {0:?}")]
    BundleNotFound(PathBuf),

    #[error("invalid bundle: {0}")]
    InvalidBundle(String),

    #[error("{0}")]
    Message(String),

    #[error("I/O error at {path:?}: {source}")]
    IoAt {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error(transparent)]
    Io(#[from] std::io::Error),

    #[error(transparent)]
    Json(#[from] serde_json::Error),

    #[error(transparent)]
    Toml(#[from] toml::de::Error),

    #[error("command failed: {program} ({status}): {stderr}")]
    CommandFailed {
        program: String,
        status: String,
        stderr: String,
    },
}

impl XgenError {
    pub fn msg(message: impl Into<String>) -> Self {
        Self::Message(message.into())
    }

    pub fn io_at(path: impl Into<PathBuf>, source: std::io::Error) -> Self {
        Self::IoAt {
            path: path.into(),
            source,
        }
    }

    pub fn command_failed(
        program: impl Into<String>,
        status: impl Into<String>,
        stderr: impl Into<String>,
    ) -> Self {
        Self::CommandFailed {
            program: program.into(),
            status: status.into(),
            stderr: stderr.into(),
        }
    }
}
