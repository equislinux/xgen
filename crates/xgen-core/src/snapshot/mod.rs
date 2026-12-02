//! Snapshot creation, fstab patching and read-only mounts.

mod create;
mod fstab;
mod mount;

pub use create::{create_snapshot, remove_snapshot};
pub use fstab::patch_snapshot_fstab;
pub use mount::{MountGuard, mount_snapshot};
