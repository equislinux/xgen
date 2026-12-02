//! Content-addressed kernel copies shared on the ESP.

use std::fs;

use crate::Engine;
use crate::error::{Result, XgenError};
use crate::id::GenerationId;
use crate::util;

pub fn content_id(
    engine: &Engine,
    id: &GenerationId,
    pkgbase: &str,
    vmlinuz: &str,
    initramfs: &str,
) -> Result<String> {
    let boot = engine.gen_dir(id).join("boot");
    let cache = boot.join(format!("{pkgbase}.id"));
    if let Ok(value) = fs::read_to_string(&cache) {
        let value = value.trim();
        if !value.is_empty() {
            return Ok(value.to_string());
        }
    }
    let kernel_hash = util::file_sha256(&boot.join(vmlinuz))?;
    let initramfs_hash = util::file_sha256(&boot.join(initramfs))?;
    let payload = format!("{kernel_hash}\n{initramfs_hash}\n");
    let digest = util::bytes_sha256(payload.as_bytes());
    let value = digest.chars().take(16).collect::<String>();
    util::write_atomic(&cache, format!("{value}\n").as_bytes(), 0o644)?;
    Ok(value)
}

pub fn ensure_esp_copy(
    engine: &Engine,
    id: &GenerationId,
    pkgbase: &str,
    vmlinuz: &str,
    initramfs: &str,
) -> Result<String> {
    let boot = engine.gen_dir(id).join("boot");
    let source_kernel = boot.join(vmlinuz);
    let source_initramfs = boot.join(initramfs);
    let content_id = content_id(engine, id, pkgbase, vmlinuz, initramfs)?;
    let name = format!("{pkgbase}-{content_id}");
    let destination = engine.config().boot_dir.join("x/kernels").join(&name);
    let relative = format!("x/kernels/{name}");
    if destination.join(vmlinuz).is_file() && destination.join(initramfs).is_file() {
        return Ok(relative);
    }
    let copy_result = (|| -> Result<()> {
        util::ensure_dir(&destination)?;
        util::copy_path(&source_kernel, &destination.join(vmlinuz))?;
        util::copy_path(&source_initramfs, &destination.join(initramfs))?;
        Ok(())
    })();
    if let Err(error) = copy_result {
        let _ = fs::remove_dir_all(&destination);
        return Err(XgenError::msg(format!(
            "cannot copy the {pkgbase} kernel: {error}"
        )));
    }
    Ok(relative)
}
