//! Home subcommands and their arguments.

use std::path::PathBuf;

use clap::{Args, Subcommand};

use super::common::{DiffArgs, StatusArgs};

#[derive(Args, Debug)]
pub struct HomeArgs {
    #[command(subcommand)]
    pub command: HomeCommand,
}

#[derive(Subcommand, Debug)]
pub enum HomeCommand {
    /// Records a home generation (copy of the dotfiles)
    New(HomeNewArgs),
    /// Lists home generations
    List,
    /// Shows the current home generation and drift
    Status(StatusArgs),
    /// Shows differences between two home generations
    Diff(DiffArgs),
    /// Restores a dotfile path from a home generation
    Restore(HomeRestoreArgs),
    /// Removes old home generations
    Prune(HomePruneArgs),
    /// Automatic home generation for provisioning hooks (honors X_HGEN_SKIP)
    Auto(HomeNewArgs),
}

#[derive(Args, Debug)]
pub struct HomeNewArgs {
    #[arg(long, env = "X_HGEN_LABEL")]
    pub label: Option<String>,
}

#[derive(Args, Debug)]
pub struct HomeRestoreArgs {
    pub path: String,
    #[arg(long = "from")]
    pub from: Option<String>,
    #[arg(long = "dest")]
    pub dest: Option<PathBuf>,
}

#[derive(Args, Debug)]
pub struct HomePruneArgs {
    #[arg(long = "dry-run")]
    pub dry_run: bool,
}
