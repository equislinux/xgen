//! System command dispatch.

use std::process::ExitCode;

use anyhow::{Result, bail};
use xgen_core::boot;
use xgen_core::inspect;
use xgen_core::lifecycle::{self, NewOptions};
use xgen_core::quota;
use xgen_core::retention;
use xgen_core::system;
use xgen_core::{Engine, Reporter};

use crate::cli::{ApplyArgs, Command, PruneArgs, QuotaCommand};
use crate::output::ConsoleReporter;

use super::{bundle, parse_id, restore};

pub(super) fn run(
    engine: &Engine,
    command: &Command,
    reporter: &ConsoleReporter,
) -> Result<ExitCode> {
    match command {
        Command::New(args) => {
            let options = NewOptions {
                reason: args.reason.clone(),
                label: args.label.clone().unwrap_or_default(),
                force: args.force || engine.config().force,
            };
            let outcome = lifecycle::new_generation(engine, &options, reporter)?;
            println!("{}", outcome.id);
            if outcome.created {
                let label = if options.label.is_empty() {
                    String::new()
                } else {
                    format!(", label: {}", options.label)
                };
                reporter.log(&format!(
                    "generation {} recorded (reason: {}{label})",
                    outcome.id, options.reason
                ));
                if engine.current().as_ref() != Some(&outcome.id) {
                    reporter.log(&format!(
                        "default boot unchanged; use 'xgen rollback {}' to switch",
                        outcome.id
                    ));
                }
            }
        }
        Command::Auto(args) => {
            let options =
                NewOptions::new(args.reason.clone(), args.label.clone().unwrap_or_default());
            if let Some(outcome) = lifecycle::maybe_new(engine, &options, reporter)? {
                if outcome.created {
                    reporter.log(&format!(
                        "generation {} recorded (reason: {})",
                        outcome.id, options.reason
                    ));
                }
                println!("{}", outcome.id);
            }
        }
        Command::List => {
            if !engine.supported()? {
                println!("x gen: generations are not supported on this system (no btrfs)");
            } else {
                print!("{}", inspect::list(engine)?);
            }
        }
        Command::Status(args) => {
            if args.json {
                let status = inspect::status_json(engine)?;
                println!("{}", serde_json::to_string(&status)?);
            } else {
                print!("{}", inspect::status(engine)?);
            }
        }
        Command::Boot => {
            if !boot::enabled(engine)? {
                println!(
                    "x gen boot: boot entries are not managed here (X_GEN_BOOT={}, dir={})",
                    engine.config().boot.as_str(),
                    engine.config().boot_dir.display()
                );
            } else {
                boot::sync(engine, None, reporter)?;
                reporter.log(&format!(
                    "boot entries synced in {}",
                    engine.config().boot_dir.display()
                ));
            }
        }
        Command::Rollback(args) => {
            let target = parse_id(&args.id)?;
            lifecycle::rollback(engine, &target, args.no_safety, reporter)?;
        }
        Command::Diff(args) => {
            let left = parse_id(&args.left)?;
            let right = parse_id(&args.right)?;
            print!("{}", inspect::diff(engine, &left, &right)?);
        }
        Command::Verify(args) => {
            let id = args.id.as_deref().map(parse_id).transpose()?;
            let report = inspect::verify(engine, id.as_ref())?;
            print!("{}", report.text);
            let target = id.map_or_else(|| "current".to_string(), |id| id.to_string());
            if report.drift > 0 {
                reporter.warn(&format!(
                    "{} difference(s) against generation {target}",
                    report.drift
                ));
                return Ok(ExitCode::from(1));
            }
            reporter.log(&format!("live system matches generation {target}"));
        }
        Command::Pin(args) => {
            let id = parse_id(&args.id)?;
            retention::pin(engine, &id, args.unpin, reporter)?;
        }
        Command::Prune(args) => prune(engine, args, reporter)?,
        Command::Restore(args) => restore::command(engine, args, reporter)?,
        Command::Export(args) => bundle::export_command(engine, args, reporter)?,
        Command::Import(args) => bundle::import_command(engine, args, reporter)?,
        Command::Quota(args) => match &args.command {
            QuotaCommand::Init { limit } => {
                let limit = limit
                    .as_deref()
                    .filter(|value| !value.is_empty())
                    .or(engine.config().qgroup.as_deref());
                quota::init(engine, limit, reporter)?;
            }
            QuotaCommand::Status => print!("{}", quota::status(engine)?),
        },
        Command::Plan(args) => print!("{}", system::plan(engine, &args.file)?),
        Command::Apply(args) => apply(engine, args, reporter)?,
        Command::Home(_) => bail!("internal error: home command routed to system dispatch"),
    }
    Ok(ExitCode::SUCCESS)
}

fn prune(engine: &Engine, args: &PruneArgs, reporter: &ConsoleReporter) -> Result<()> {
    let outcome = retention::prune(
        engine,
        engine.config().keep,
        args.dry_run,
        args.older_than,
        reporter,
    )?;
    for line in outcome.lines {
        println!("{line}");
    }
    Ok(())
}

fn apply(engine: &Engine, args: &ApplyArgs, reporter: &ConsoleReporter) -> Result<()> {
    print!(
        "{}",
        system::apply(engine, &args.file, args.dry_run, reporter)?
    );
    Ok(())
}
