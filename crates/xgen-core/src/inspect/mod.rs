//! Read-only inspection: list, status, diff and verify.

mod captures;
mod diff;
mod format;
mod list;
mod status;
mod types;
mod verify;

pub use diff::diff;
pub use list::list;
pub use status::{status, status_json};
pub use types::{StatusJson, VerifyReport};
pub use verify::verify;
