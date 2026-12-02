//! Command arguments shared by system and home subcommands.

use std::path::PathBuf;

use clap::Args;

#[derive(Args, Debug)]
pub struct StatusArgs {
    /// Emit a single JSON line
    #[arg(long)]
    pub json: bool,
}

#[derive(Args, Debug)]
pub struct DiffArgs {
    pub left: String,
    pub right: String,
}

#[derive(Args, Debug)]
pub struct FileArgs {
    pub file: PathBuf,
}
