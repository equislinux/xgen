//! `xgen-core` - system and home generation engine for X Linux.
//!
//! Operating-system effects stay behind explicit command calls (`btrfs`,
//! `mount`, `tar`, `gpg`, `systemctl`, package managers) while state,
//! validation, manifests, bundles and boot planning are typed Rust code.

pub mod backend;
pub mod boot;
pub mod bundle;
pub mod capture;
pub mod config;
pub mod engine;
pub mod error;
pub mod hash;
pub mod home;
pub mod id;
pub mod inspect;
pub mod kernel;
pub mod lifecycle;
pub mod lock;
pub mod manifest;
pub mod quota;
pub mod reporter;
pub mod restore;
pub mod retention;
pub mod snapshot;
pub mod state;
pub mod system;
pub mod util;

pub use engine::Engine;
pub use reporter::{NoopReporter, Reporter};
