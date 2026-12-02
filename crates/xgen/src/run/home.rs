//! Home command dispatch.

use std::process::ExitCode;

use anyhow::{Result, bail};
use xgen_core::home::HomeEngine;
use xgen_core::lock::StateLock;

use crate::cli::{GlobalArgs, HomeArgs, HomeCommand};
use crate::output::ConsoleReporter;

use super::config;
use super::parse_id;

pub(super) fn run(
    globals: &GlobalArgs,
    args: &HomeArgs,
    reporter: &ConsoleReporter,
) -> Result<ExitCode> {
    let config = config::build_home(globals)?;
    let lock_needed = match &args.command {
        HomeCommand::New(_) | HomeCommand::Auto(_) => true,
        HomeCommand::Prune(prune) => !prune.dry_run,
        _ => false,
    };
    let _lock = if lock_needed {
        Some(StateLock::acquire(&config.state)?)
    } else {
        None
    };
    let engine = HomeEngine::new(config);

    match &args.command {
        HomeCommand::New(args) => {
            let label = args.label.clone().unwrap_or_default();
            let id = engine.new_generation(&label, reporter)?;
            println!("{id}");
        }
        HomeCommand::Auto(args) => {
            let label = args.label.clone().unwrap_or_default();
            if let Some(id) = engine.auto_new(&label, reporter)? {
                println!("{id}");
            }
        }
        HomeCommand::List => print!("{}", engine.list()?),
        HomeCommand::Status(args) => {
            if args.json {
                println!("{}", engine.status_json()?);
            } else {
                print!("{}", engine.status()?);
            }
        }
        HomeCommand::Diff(args) => {
            let left = parse_id(&args.left)?;
            let right = parse_id(&args.right)?;
            print!("{}", engine.diff(&left, &right)?);
        }
        HomeCommand::Restore(args) => {
            let id = match &args.from {
                Some(value) => Some(parse_id(value)?),
                None => engine.current(),
            };
            if id.is_none() {
                bail!("no home generation; pass --from ID");
            }
            engine.restore(&args.path, id.as_ref(), args.dest.as_deref(), reporter)?;
        }
        HomeCommand::Prune(args) => {
            engine.prune(engine.config().keep, args.dry_run, reporter)?;
        }
    }
    Ok(ExitCode::SUCCESS)
}
