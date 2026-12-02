//! Bootloader-neutral entry and menu model.

use std::collections::HashSet;

use crate::id::GenerationId;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BootEntry {
    pub id: GenerationId,
    /// Empty for the primary kernel; `-<pkgbase>` for secondary kernels.
    pub suffix: String,
    pub title: String,
    pub linux: String,
    pub initrd: String,
    pub cmdline: String,
}

impl BootEntry {
    pub fn entry_id(&self) -> String {
        format!("x-gen-{}{}", self.id, self.suffix)
    }
}

#[derive(Clone, Debug)]
pub struct BootPlan {
    pub entries: Vec<BootEntry>,
    /// Primary entry selected as the loader default, when one was written.
    pub default: Option<BootEntry>,
    pub keep: HashSet<GenerationId>,
    pub used_kernels: HashSet<String>,
}
