//! Kernel capture, pairing and shared ESP copies.

mod capture;
mod store;
mod table;

pub use capture::capture;
pub use store::{content_id, ensure_esp_copy};
pub use table::{KernelRow, bootable, pick_pair, primary_pkgbase, rows};
