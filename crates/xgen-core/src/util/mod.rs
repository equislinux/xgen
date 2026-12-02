//! Shared filesystem, process, path and formatting helpers.

mod command;
mod fs;
mod path;
mod time;
mod version;

pub use command::{
    command_exists, command_path, is_root, run_checked, run_checked_with_stdin, run_command,
    run_privileged, run_privileged_env, run_privileged_with_input,
};
pub use fs::{
    bytes_sha256, copy_path, copy_tree_contents, ensure_dir, file_sha256, hex, read_first_line,
    read_if_exists, remove_path, write_atomic,
};
pub use path::{path_to_slash, safe_relative};
pub use time::{cutoff_rfc3339, now_backup_stamp, now_rfc3339, today_stamp};
pub use version::version_cmp;

use std::ffi::{OsStr, OsString};

pub fn os_args<I, S>(args: I) -> Vec<OsString>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    args.into_iter()
        .map(|arg| arg.as_ref().to_os_string())
        .collect()
}
