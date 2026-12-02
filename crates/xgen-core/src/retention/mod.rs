//! Pinning, deletion and retention policy.

mod delete;
mod pin;
mod prune;
mod types;

pub use delete::delete_generation;
pub use pin::pin;
pub use prune::prune;
pub use types::PruneOutcome;
