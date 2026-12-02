//! Portable tar bundles: creation, extraction and checksums.

mod checksums;
mod create;
mod extract;
mod format;

pub use checksums::{verify_checksums, write_checksums};
pub use create::create_archive;
pub use extract::extract_archive;
pub use format::Compression;

#[cfg(test)]
#[path = "tests/archive.rs"]
mod tests;
