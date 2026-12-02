//! GRUB writer: `grub/custom.cfg`.

use std::path::Path;

use crate::Reporter;
use crate::error::Result;
use crate::util;

use super::model::BootPlan;
use super::writer::BootWriter;

pub struct Grub;

impl BootWriter for Grub {
    fn name(&self) -> &'static str {
        "grub"
    }

    fn present(&self, boot_dir: &Path) -> bool {
        boot_dir.join("grub").is_dir()
    }

    fn write(&self, boot_dir: &Path, plan: &BootPlan, _reporter: &dyn Reporter) -> Result<()> {
        let mut contents = String::new();
        if let Some(default) = &plan.default {
            contents.push_str(&format!("set default=x-gen-{}\n", default.id));
        }
        for entry in &plan.entries {
            contents.push_str(&format!(
                "\nmenuentry \"{}\" --id {} {{\n    linux {} {}\n    initrd {}\n}}",
                entry.title,
                entry.entry_id(),
                entry.linux,
                entry.cmdline,
                entry.initrd
            ));
        }
        contents.push('\n');
        if let Some(default) = &plan.default {
            contents.push_str(&format!(
                "\nmenuentry \"X Linux (rescue)\" --id x-rescue {{\n    linux {} {} systemd.unit=rescue.target\n    initrd {}\n}}\n",
                default.linux, default.cmdline, default.initrd
            ));
        }
        util::write_atomic(
            &boot_dir.join("grub/custom.cfg"),
            contents.as_bytes(),
            0o644,
        )
    }
}
