//! GnuPG integration using the system keyring, matching pacman's trust store.

use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::Path;
use std::process::Command;

use tempfile::NamedTempFile;

use crate::Engine;
use crate::error::{Result, XgenError};
use crate::util;

use super::types::Encryption;

pub fn available() -> bool {
    util::command_exists("gpg")
}

pub fn is_openpgp(path: &Path) -> bool {
    let Ok(mut file) = File::open(path) else {
        return false;
    };
    let mut byte = [0_u8; 1];
    let read = file.read(&mut byte).unwrap_or(0);
    read == 1 && (0x80..=0xcf).contains(&byte[0])
}

pub fn decrypt(engine: &Engine, input: &Path, output: &Path) -> Result<()> {
    let mut args = vec![
        "--decrypt".to_string(),
        "--output".to_string(),
        output.to_string_lossy().into_owned(),
        input.to_string_lossy().into_owned(),
    ];
    if engine.config().passphrase.is_some() {
        args.insert(0, "--batch".to_string());
        args.insert(1, "--yes".to_string());
    } else {
        args.insert(0, "--yes".to_string());
    }
    run(engine, &args)
}

pub fn encrypt(
    engine: &Engine,
    input: &Path,
    output: &Path,
    encryption: Encryption,
    recipients: &[String],
    sign_key: Option<&str>,
) -> Result<()> {
    let mut args = vec!["--cipher-algo".to_string(), "AES256".to_string()];
    match encryption {
        Encryption::None => return Err(XgenError::msg("encryption mode is none")),
        Encryption::Symmetric => args.push("--symmetric".to_string()),
        Encryption::Recipients => {
            for recipient in recipients {
                args.push("--recipient".to_string());
                args.push(recipient.clone());
            }
            args.push("--encrypt".to_string());
            args.push("--trust-model".to_string());
            args.push("always".to_string());
        }
    }
    if let Some(key) = sign_key {
        args.push("--sign".to_string());
        args.push("--local-user".to_string());
        args.push(key.to_string());
    }
    args.push("--output".to_string());
    args.push(output.to_string_lossy().into_owned());
    args.push(input.to_string_lossy().into_owned());
    if engine.config().passphrase.is_some() {
        args.insert(0, "--batch".to_string());
        args.insert(1, "--yes".to_string());
    } else {
        args.insert(0, "--yes".to_string());
    }
    run(engine, &args)
}

pub fn sign_detached(engine: &Engine, key: &str, input: &Path, signature: &Path) -> Result<()> {
    if !available() {
        return Err(XgenError::msg("gpg is required for --sign"));
    }
    let args = vec![
        "--batch".to_string(),
        "--yes".to_string(),
        "--local-user".to_string(),
        key.to_string(),
        "--detach-sign".to_string(),
        "--output".to_string(),
        signature.to_string_lossy().into_owned(),
        input.to_string_lossy().into_owned(),
    ];
    run_raw(engine, &args)
}

pub fn verify(engine: &Engine, signature: &Path, input: &Path) -> Result<()> {
    let args = vec![
        "--batch".to_string(),
        "--verify".to_string(),
        signature.to_string_lossy().into_owned(),
        input.to_string_lossy().into_owned(),
    ];
    run_raw(engine, &args)
}

fn run(engine: &Engine, args: &[String]) -> Result<()> {
    let mut command = Command::new("gpg");
    let mut passphrase_file: Option<NamedTempFile> = None;
    if let Some(passphrase) = &engine.config().passphrase {
        let mut temp = NamedTempFile::new_in(engine.config().temp_dir_path())
            .map_err(|e| XgenError::msg(format!("cannot create passphrase file: {e}")))?;
        temp.write_all(passphrase.as_bytes())
            .and_then(|_| temp.write_all(b"\n"))
            .map_err(|e| XgenError::msg(format!("cannot write passphrase file: {e}")))?;
        temp.flush()
            .map_err(|e| XgenError::msg(format!("cannot flush passphrase file: {e}")))?;
        command
            .arg("--pinentry-mode")
            .arg("loopback")
            .arg("--passphrase-file")
            .arg(temp.path());
        passphrase_file = Some(temp);
    }
    command.args(args);
    let output = command
        .output()
        .map_err(|e| XgenError::msg(format!("cannot run gpg: {e}")))?;
    drop(passphrase_file);
    finish("gpg", output)
}

fn run_raw(_engine: &Engine, args: &[String]) -> Result<()> {
    let output = Command::new("gpg")
        .args(args)
        .output()
        .map_err(|e| XgenError::msg(format!("cannot run gpg: {e}")))?;
    finish("gpg", output)
}

fn finish(program: &str, output: std::process::Output) -> Result<()> {
    if output.status.success() {
        return Ok(());
    }
    let status = output.status.code().map_or_else(
        || "terminated by signal".to_string(),
        |code| format!("status {code}"),
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    let stderr = stderr.lines().next().unwrap_or("").trim().to_string();
    Err(XgenError::command_failed(program, status, stderr))
}

pub fn ensure_available() -> Result<()> {
    if available() {
        Ok(())
    } else {
        Err(XgenError::msg("gpg is required to encrypt the bundle"))
    }
}

pub fn remove_quietly(path: &Path) {
    let _ = fs::remove_file(path);
}
