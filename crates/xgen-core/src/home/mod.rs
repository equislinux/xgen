//! Home generations: versioned copies of user dotfiles.

mod capture;
mod config;
mod engine;
mod inspect;
mod prune;
mod restore;

pub use config::HomeConfig;
pub use engine::HomeEngine;
