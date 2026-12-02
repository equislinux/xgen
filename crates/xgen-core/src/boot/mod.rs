//! Boot entry generation with pluggable bootloader writers.

mod grub;
mod maintenance;
mod model;
mod plan;
mod systemd_boot;
pub mod writer;

pub use model::{BootEntry, BootPlan};

use crate::Engine;
use crate::Reporter;
use crate::config::BootChoice;
use crate::error::Result;
use crate::id::GenerationId;

pub fn enabled(engine: &Engine) -> Result<bool> {
    match engine.config().boot {
        BootChoice::Off => return Ok(false),
        BootChoice::On => return Ok(true),
        BootChoice::Auto => {}
    }
    Ok(engine.backend()? == crate::backend::Backend::Btrfs && engine.config().boot_dir.is_dir())
}

pub fn sync(engine: &Engine, force: Option<&GenerationId>, reporter: &dyn Reporter) -> Result<()> {
    sync_with_running(engine, force, None, reporter)
}

pub fn sync_with_running(
    engine: &Engine,
    force: Option<&GenerationId>,
    running_override: Option<&GenerationId>,
    reporter: &dyn Reporter,
) -> Result<()> {
    if !enabled(engine)? {
        return Ok(());
    }
    let boot_dir = &engine.config().boot_dir;
    let writers = writer::writers();
    let active: Vec<_> = writers
        .iter()
        .filter(|writer| writer.present(boot_dir))
        .collect();
    if active.is_empty() {
        reporter.warn(&format!(
            "no systemd-boot or GRUB layout in {}; skipping entries",
            boot_dir.display()
        ));
        return Ok(());
    }

    if let Some(free) = maintenance::free_kib(boot_dir) {
        if free < 204_800 {
            reporter.warn(&format!(
                "ESP has only {free} KiB free; consider X_GEN_BOOT_KEEP=N or 'x gen prune'"
            ));
        }
    }

    maintenance::prepare(boot_dir)?;
    let Some(plan) = plan::build(engine, force, running_override, reporter)? else {
        return Ok(());
    };
    for writer in active {
        writer.write(boot_dir, &plan, reporter)?;
    }
    maintenance::remove_unused_kernels(boot_dir, &plan.used_kernels)?;
    Ok(())
}
