//! Home generation retention.

use crate::Reporter;
use crate::error::Result;
use crate::util;

use super::engine::HomeEngine;

impl HomeEngine {
    pub fn prune(&self, keep: usize, dry_run: bool, reporter: &dyn Reporter) -> Result<usize> {
        let ids = self.ids()?;
        if ids.is_empty() {
            reporter.log("no home generations to prune");
            return Ok(0);
        }
        let first_keep = ids.len().saturating_sub(keep);
        let current = self.current();
        let mut removed = 0_usize;
        for (index, id) in ids.iter().enumerate() {
            if index >= first_keep {
                continue;
            }
            if current.as_ref() == Some(id) {
                continue;
            }
            if self.config().generation_dir(id).join("pinned").is_file() {
                continue;
            }
            if dry_run {
                println!("would remove home generation {id}");
            } else {
                util::remove_path(&self.config().generation_dir(id))?;
                println!("removed home generation {id}");
            }
            removed += 1;
        }
        if dry_run {
            reporter.log(&format!(
                "dry-run: {removed} home generation(s) would be removed (keep={keep})"
            ));
        } else {
            reporter.log(&format!(
                "{removed} home generation(s) removed (keep={keep}, current kept)"
            ));
        }
        Ok(removed)
    }
}
