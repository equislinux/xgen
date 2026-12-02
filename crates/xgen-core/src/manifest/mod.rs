//! Manifest schemas for system and home generations.

mod home;
mod system;

pub use home::HomeManifest;
pub use system::{ConfigInfo, CountInfo, KernelInfo, Manifest, PackageInfo};
