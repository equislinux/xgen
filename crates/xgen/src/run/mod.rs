//! Command dispatch.

mod bundle;
mod config;
mod home;
mod restore;
mod system;

use anyhow::Result;
use std::process::ExitCode;

use crate::cli::{Cli, Command, QuotaCommand};
use crate::output::ConsoleReporter;
use xgen_core::Engine;
use xgen_core::id::GenerationId;
use xgen_core::lock::StateLock;

pub fn run(cli: Cli, reporter: &ConsoleReporter) -> Result<ExitCode> {
    let config = config::build(&cli.globals)?;
    let engine = Engine::new(config);
    match &cli.command {
        Command::Home(args) => home::run(&cli.globals, args, reporter),
        command => {
            let _lock = lock_for(&engine, command)?;
            system::run(&engine, command, reporter)
        }
    }
}

fn parse_id(value: &str) -> Result<GenerationId> {
    Ok(GenerationId::parse(value)?)
}

fn lock_for(engine: &Engine, command: &Command) -> Result<Option<StateLock>> {
    if !engine.supported()? {
        return Ok(None);
    }
    let mutating = match command {
        Command::New(_)
        | Command::Auto(_)
        | Command::Rollback(_)
        | Command::Pin(_)
        | Command::Import(_)
        | Command::Restore(_)
        | Command::Boot => true,
        Command::Prune(args) => !args.dry_run,
        Command::Quota(args) => matches!(args.command, QuotaCommand::Init { .. }),
        _ => false,
    };
    if mutating {
        Ok(Some(StateLock::acquire(&engine.config().state)?))
    } else {
        Ok(None)
    }
}
