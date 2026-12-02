//! Mount and unmount helpers.

use std::ffi::OsString;
use std::path::Path;

use crate::error::Result;
use crate::util;

pub fn mount_snapshot(
    device: &str,
    subvolume: &str,
    mountpoint: &Path,
    read_only: bool,
) -> Result<()> {
    let options = if read_only {
        format!("ro,subvol={subvolume}")
    } else {
        format!("subvol={subvolume}")
    };
    let args = vec![
        OsString::from("-o"),
        OsString::from(options),
        OsString::from(device),
        mountpoint.as_os_str().to_os_string(),
    ];
    util::run_checked("mount", &args)?;
    Ok(())
}

pub fn unmount(mountpoint: &Path) -> Result<()> {
    util::run_checked("umount", &[mountpoint.as_os_str().to_os_string()])?;
    Ok(())
}
