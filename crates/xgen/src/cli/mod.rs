//! CLI definitions.

mod common;
mod global;
mod home;
mod system;

pub use global::{GlobalArgs, HomeGlobalArgs};
pub use home::{HomeArgs, HomeCommand};
pub use system::{
    ApplyArgs, Command, ExportArgs, ImportArgs, PruneArgs, QuotaCommand, RestoreArgs,
};

use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    name = "xgen",
    version,
    about = "System and home generation manager for X Linux",
    subcommand_required = true,
    arg_required_else_help = true
)]
pub struct Cli {
    #[command(flatten)]
    pub globals: GlobalArgs,
    #[command(subcommand)]
    pub command: Command,
}
