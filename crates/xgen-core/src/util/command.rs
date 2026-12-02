//! Process execution, privilege escalation and command discovery.

use std::ffi::OsString;
use std::fs::{self, File};
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use crate::error::{Result, XgenError};

pub fn is_root() -> bool {
    if let Ok(status) = fs::read_to_string("/proc/self/status") {
        for line in status.lines() {
            if let Some(rest) = line.strip_prefix("Uid:") {
                let mut fields = rest.split_whitespace();
                let _real = fields.next();
                if let Some(effective) = fields.next() {
                    return effective == "0";
                }
            }
        }
    }
    Command::new("id")
        .arg("-u")
        .output()
        .ok()
        .filter(|out| out.status.success())
        .map(|out| String::from_utf8_lossy(&out.stdout).trim() == "0")
        .unwrap_or(false)
}

pub fn command_exists(program: &str) -> bool {
    command_path(program).is_some()
}

pub fn command_path(program: &str) -> Option<PathBuf> {
    let path = Path::new(program);
    if path.components().count() > 1 {
        return is_executable(path).then(|| path.to_path_buf());
    }
    let paths = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&paths) {
        let candidate = dir.join(program);
        if is_executable(&candidate) {
            return Some(candidate);
        }
    }
    None
}

fn is_executable(path: &Path) -> bool {
    let Ok(meta) = fs::metadata(path) else {
        return false;
    };
    meta.is_file() && meta.permissions().mode() & 0o111 != 0
}

pub fn run_command(program: &str, args: &[OsString]) -> Result<Output> {
    Command::new(program)
        .args(args)
        .output()
        .map_err(|e| XgenError::msg(format!("cannot run {program}: {e}")))
}

pub fn run_checked(program: &str, args: &[OsString]) -> Result<Output> {
    let output = run_command(program, args)?;
    if output.status.success() {
        return Ok(output);
    }
    Err(command_error(program, &output))
}

pub fn run_checked_with_stdin(program: &str, args: &[OsString], input: &File) -> Result<Output> {
    let stdin = input
        .try_clone()
        .map_err(|e| XgenError::msg(format!("cannot clone stdin for {program}: {e}")))?;
    let output = Command::new(program)
        .args(args)
        .stdin(Stdio::from(stdin))
        .output()
        .map_err(|e| XgenError::msg(format!("cannot run {program}: {e}")))?;
    if output.status.success() {
        return Ok(output);
    }
    Err(command_error(program, &output))
}

pub fn run_privileged(program: &str, args: &[OsString]) -> Result<Output> {
    if is_root() {
        return run_checked(program, args);
    }
    if command_exists("sudo") {
        let mut full = Vec::with_capacity(args.len() + 1);
        full.push(OsString::from(program));
        full.extend(args.iter().cloned());
        return run_checked("sudo", &full);
    }
    Err(XgenError::msg("cannot elevate privileges (sudo missing)"))
}

pub fn run_privileged_env(
    program: &str,
    args: &[OsString],
    envs: &[(&str, String)],
) -> Result<Output> {
    let mut command = privileged_command(program, args)?;
    for (key, value) in envs {
        command.env(key, value);
    }
    finish(program, command)
}

pub fn run_privileged_with_input(program: &str, args: &[OsString], input: &[u8]) -> Result<Output> {
    let mut command = privileged_command(program, args)?;
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| XgenError::msg(format!("cannot run {program}: {e}")))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(input)
            .map_err(|e| XgenError::msg(format!("cannot write to {program}: {e}")))?;
    }
    let output = child
        .wait_with_output()
        .map_err(|e| XgenError::msg(format!("cannot wait for {program}: {e}")))?;
    if output.status.success() {
        return Ok(output);
    }
    Err(command_error(program, &output))
}

fn privileged_command(program: &str, args: &[OsString]) -> Result<Command> {
    if is_root() {
        let mut command = Command::new(program);
        command.args(args);
        return Ok(command);
    }
    if command_exists("sudo") {
        let mut command = Command::new("sudo");
        command.arg(program).args(args);
        return Ok(command);
    }
    Err(XgenError::msg("cannot elevate privileges (sudo missing)"))
}

fn finish(program: &str, mut command: Command) -> Result<Output> {
    let output = command
        .output()
        .map_err(|e| XgenError::msg(format!("cannot run {program}: {e}")))?;
    if output.status.success() {
        return Ok(output);
    }
    Err(command_error(program, &output))
}

fn command_error(program: &str, output: &Output) -> XgenError {
    let status = match output.status.code() {
        Some(code) => format!("status {code}"),
        None => "terminated by signal".to_string(),
    };
    let stderr = String::from_utf8_lossy(&output.stderr);
    let stderr = stderr.lines().next().unwrap_or("").trim().to_string();
    XgenError::command_failed(program, status, stderr)
}
