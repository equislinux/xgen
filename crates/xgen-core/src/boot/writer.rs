//! Bootloader writer contract.

use std::path::Path;

use crate::Reporter;
use crate::error::Result;

use super::model::BootPlan;

pub trait BootWriter {
    fn name(&self) -> &'static str;
    fn present(&self, boot_dir: &Path) -> bool;
    fn write(&self, boot_dir: &Path, plan: &BootPlan, reporter: &dyn Reporter) -> Result<()>;
}

/// Active bootloader writers. Add a module and register it here to support a
/// new boot typology without changing the generation engine.
pub fn writers() -> Vec<Box<dyn BootWriter>> {
    vec![
        Box::new(super::systemd_boot::SystemdBoot),
        Box::new(super::grub::Grub),
    ]
}
