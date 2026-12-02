//! `btrfs send` and `btrfs receive` streams.

use std::ffi::OsString;
use std::fs::File;
use std::path::Path;
use std::process::{Command, Stdio};

use crate::error::{Result, XgenError};
use crate::util;

use super::arguments;

pub fn send(snapshot: &Path, output: &Path) -> Result<()> {
    let file = File::create(output).map_err(|e| XgenError::io_at(output, e))?;
    let args = vec![OsString::from("send"), snapshot.as_os_str().to_os_string()];
    let status = Command::new("btrfs")
        .args(args)
        .stdout(Stdio::from(file))
        .status()
        .map_err(|e| XgenError::msg(format!("cannot run btrfs send: {e}")))?;
    if !status.success() {
        return Err(XgenError::msg("btrfs send failed"));
    }
    Ok(())
}

pub fn receive(destination: &Path, stream: &Path) -> Result<()> {
    let input = File::open(stream).map_err(|e| XgenError::io_at(stream, e))?;
    util::run_checked_with_stdin("btrfs", &arguments(["receive"], destination), &input)?;
    Ok(())
}
