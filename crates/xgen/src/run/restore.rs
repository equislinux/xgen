//! Restore dispatch.

use anyhow::{Result, bail};
use xgen_core::Engine;
use xgen_core::id::GenerationId;
use xgen_core::restore;

use crate::cli::RestoreArgs;
use crate::output::ConsoleReporter;

use super::parse_id;

pub(super) fn command(
    engine: &Engine,
    args: &RestoreArgs,
    reporter: &ConsoleReporter,
) -> Result<()> {
    match (&args.path, &args.package) {
        (Some(_), Some(_)) => bail!("x gen restore: --pkg does not take a path"),
        (None, None) => bail!("usage: x gen restore <path> [--from ID] [--dest PATH]"),
        (Some(path), None) => {
            let id = restore_id(engine, args.from.as_deref())?;
            restore::restore(engine, &id, path, args.dest.as_deref(), reporter)?;
        }
        (None, Some(package)) => {
            let id = restore_id(engine, args.from.as_deref())?;
            restore::restore_pkg(engine, package, &id, args.dest.as_deref(), reporter)?;
        }
    }
    Ok(())
}

fn restore_id(engine: &Engine, from: Option<&str>) -> Result<GenerationId> {
    match from {
        Some(value) => Ok(parse_id(value)?),
        None => engine
            .current()
            .ok_or_else(|| anyhow::anyhow!("no current generation; pass --from ID")),
    }
}
