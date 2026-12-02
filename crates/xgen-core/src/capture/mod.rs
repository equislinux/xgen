//! Capture of system state stored next to each generation manifest.

mod host;
mod migrations;
mod packages;
mod services;

pub use host::{hostname, kernel_release, tooling_version};
pub use migrations::capture_migrations;
pub use packages::capture_packages;
pub use services::capture_services;
