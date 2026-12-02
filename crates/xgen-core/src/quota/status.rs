//! Quota status output.

use crate::Engine;
use crate::backend::{self, Backend};
use crate::error::Result;

pub fn status(engine: &Engine) -> Result<String> {
    let backend = engine.backend()?;
    if backend != Backend::Btrfs {
        return Ok(format!(
            "quota:  unavailable (backend: {})\n",
            backend.as_str()
        ));
    }
    let snapshots = &engine.config().snapshots;
    let mut output = String::new();
    output.push_str(&format!("path:   {}\n", snapshots.display()));
    if let Some(usage) = backend::btrfs::filesystem_usage(snapshots) {
        output.push_str(&format!("usage:  {usage}\n"));
    }
    if backend::btrfs::qgroup_enabled(snapshots) {
        output.push_str("qgroups:\n");
        if let Some(table) = backend::btrfs::qgroup_table(snapshots) {
            for line in table.lines() {
                output.push_str(&format!("  {line}\n"));
            }
        }
    } else {
        output.push_str("qgroups: not enabled (run 'x gen quota init')\n");
    }
    Ok(output)
}
