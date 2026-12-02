//! Export and import dispatch.

use anyhow::{Result, bail};
use xgen_core::Engine;
use xgen_core::bundle::{self, Encryption, ExportOptions, ImportOptions};

use crate::cli::{ExportArgs, ImportArgs};
use crate::output::ConsoleReporter;

use super::parse_id;

pub(super) fn export_command(
    engine: &Engine,
    args: &ExportArgs,
    reporter: &ConsoleReporter,
) -> Result<()> {
    let encryption = if args.encrypt {
        if !args.encrypt_to.is_empty() {
            bail!("--encrypt and --encrypt-to are mutually exclusive");
        }
        Encryption::Symmetric
    } else if args.encrypt_to.is_empty() {
        Encryption::None
    } else {
        Encryption::Recipients
    };
    let options = ExportOptions {
        id: parse_id(&args.id)?,
        output: args.output.clone(),
        with_data: args.with_data,
        sign: args.sign,
        encryption,
        recipients: args.encrypt_to.clone(),
    };
    bundle::export(engine, &options, reporter)?;
    Ok(())
}

pub(super) fn import_command(
    engine: &Engine,
    args: &ImportArgs,
    reporter: &ConsoleReporter,
) -> Result<()> {
    let options = ImportOptions {
        file: args.file.clone(),
        force: args.force,
        allow_metadata_only: args.allow_metadata_only,
    };
    bundle::import(engine, &options, reporter)?;
    Ok(())
}
