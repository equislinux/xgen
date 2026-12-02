//! Generation creation, automatic deduplication and rollback.

mod dedupe;
mod manifest;
mod new;
mod rollback;
mod types;

pub use new::{maybe_new, new_generation};
pub use rollback::rollback;
pub use types::{NewOptions, NewOutcome, RollbackOutcome};
