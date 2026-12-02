//! Thin, checked wrappers around btrfs-progs grouped by command family.

mod mount;
mod quota;
mod show;
mod snapshot;
mod stream;

pub use mount::{mount_snapshot, unmount};
pub use quota::{filesystem_usage, qgroup_enabled, qgroup_table, quota_enable, quota_limit};
pub use show::{subvolume_id, subvolume_uuid};
pub use snapshot::{create_readonly_snapshot, create_snapshot, delete_subvolume, exists};
pub use stream::{receive, send};

use std::ffi::OsString;
use std::path::Path;

fn arguments<const N: usize>(prefix: [&str; N], path: &Path) -> Vec<OsString> {
    let mut args = prefix
        .iter()
        .map(|value| OsString::from(*value))
        .collect::<Vec<_>>();
    args.push(path.as_os_str().to_os_string());
    args
}
