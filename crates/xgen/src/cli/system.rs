//! System subcommands and their arguments.

use std::path::PathBuf;

use clap::{Args, Subcommand};

use super::common::{DiffArgs, FileArgs, StatusArgs};
use super::home::HomeArgs;

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Records a generation (snapshot + manifest + boot entry)
    New(NewArgs),
    /// Lists system generations
    List,
    /// Shows running/default generations, pending rollback and drift
    Status(StatusArgs),
    /// Regenerates the per-generation boot entries
    Boot,
    /// Selects a generation as the default boot target
    Rollback(RollbackArgs),
    /// Shows differences between two generations
    Diff(DiffArgs),
    /// Compares the live system against a generation
    Verify(VerifyArgs),
    /// Marks a generation so it is never pruned
    Pin(PinArgs),
    /// Removes old generations (keeps pinned, running and default)
    Prune(PruneArgs),
    /// Restores a path or a package from a snapshot
    Restore(RestoreArgs),
    /// Exports a generation as a portable bundle
    Export(ExportArgs),
    /// Imports a generation bundle
    Import(ImportArgs),
    /// Manages the btrfs quota for snapshots
    Quota(QuotaArgs),
    /// Shows the actions needed to match a system.toml declaration
    Plan(FileArgs),
    /// Applies a system.toml declaration
    Apply(ApplyArgs),
    /// Automatic generation creation for hooks (honors X_GEN_SKIP)
    Auto(AutoArgs),
    /// Home generation commands
    Home(HomeArgs),
}

#[derive(Args, Debug)]
pub struct NewArgs {
    /// Why the generation is created (X_GEN_REASON)
    #[arg(long, env = "X_GEN_REASON", default_value = "manual")]
    pub reason: String,
    /// Free-form label shown by list (X_GEN_LABEL)
    #[arg(long, env = "X_GEN_LABEL")]
    pub label: Option<String>,
    /// Record even when automatic deduplication would skip (X_GEN_FORCE)
    #[arg(long, env = "X_GEN_FORCE")]
    pub force: bool,
}

#[derive(Args, Debug)]
pub struct RollbackArgs {
    pub id: String,
    /// Do not create a pre-rollback safety generation
    #[arg(long = "no-safety")]
    pub no_safety: bool,
}

#[derive(Args, Debug)]
pub struct VerifyArgs {
    pub id: Option<String>,
}

#[derive(Args, Debug)]
pub struct PinArgs {
    pub id: String,
    #[arg(long)]
    pub unpin: bool,
}

#[derive(Args, Debug)]
pub struct PruneArgs {
    /// Also keep generations younger than DAYS days
    #[arg(long = "older-than", default_value_t = 0)]
    pub older_than: u64,
    #[arg(long = "dry-run")]
    pub dry_run: bool,
}

#[derive(Args, Debug)]
pub struct RestoreArgs {
    pub path: Option<String>,
    #[arg(long = "pkg")]
    pub package: Option<String>,
    #[arg(long = "from")]
    pub from: Option<String>,
    #[arg(long = "dest")]
    pub dest: Option<PathBuf>,
}

#[derive(Args, Debug)]
pub struct ExportArgs {
    pub id: String,
    #[arg(long = "out")]
    pub output: Option<PathBuf>,
    #[arg(long = "with-data")]
    pub with_data: bool,
    #[arg(long = "sign")]
    pub sign: bool,
    #[arg(long = "encrypt")]
    pub encrypt: bool,
    /// Encrypt to a recipient key (repeatable)
    #[arg(long = "encrypt-to")]
    pub encrypt_to: Vec<String>,
}

#[derive(Args, Debug)]
pub struct ImportArgs {
    pub file: PathBuf,
    #[arg(long = "force")]
    pub force: bool,
    #[arg(long = "allow-metadata-only")]
    pub allow_metadata_only: bool,
}

#[derive(Args, Debug)]
pub struct QuotaArgs {
    #[command(subcommand)]
    pub command: QuotaCommand,
}

#[derive(Subcommand, Debug)]
pub enum QuotaCommand {
    /// Enables quotas and sets an exclusive limit
    Init {
        #[arg(long)]
        limit: Option<String>,
    },
    /// Shows usage and the qgroup table
    Status,
}

#[derive(Args, Debug)]
pub struct ApplyArgs {
    pub file: PathBuf,
    #[arg(long = "dry-run")]
    pub dry_run: bool,
}

#[derive(Args, Debug)]
pub struct AutoArgs {
    #[arg(long, env = "X_GEN_REASON", default_value = "auto")]
    pub reason: String,
    #[arg(long, env = "X_GEN_LABEL")]
    pub label: Option<String>,
}
