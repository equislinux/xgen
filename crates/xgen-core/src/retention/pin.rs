//! Pin and unpin markers.

use std::fs;

use crate::Engine;
use crate::Reporter;
use crate::error::{Result, XgenError};
use crate::id::GenerationId;

pub fn pin(engine: &Engine, id: &GenerationId, unpin: bool, reporter: &dyn Reporter) -> Result<()> {
    if !engine.manifest_exists(id) {
        return Err(XgenError::GenerationNotFound(id.to_string()));
    }
    engine.check_state_readable()?;
    let marker = engine.gen_dir(id).join("pinned");
    if unpin {
        match fs::remove_file(&marker) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(XgenError::io_at(&marker, error)),
        }
        reporter.log(&format!("generation {id} unpinned"));
    } else {
        fs::write(&marker, b"").map_err(|e| XgenError::io_at(&marker, e))?;
        reporter.log(&format!("generation {id} pinned (never pruned)"));
    }
    Ok(())
}
