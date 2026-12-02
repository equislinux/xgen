//! Bundle export.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use crate::Engine;
use crate::Reporter;
use crate::backend::{self, Backend};
use crate::error::{Result, XgenError};
use crate::util;

use super::archive::{self, Compression};
use super::gpg;
use super::types::{Encryption, ExportOptions, ExportOutcome};

pub fn export(
    engine: &Engine,
    options: &ExportOptions,
    reporter: &dyn Reporter,
) -> Result<ExportOutcome> {
    if !engine.manifest_exists(&options.id) {
        return Err(XgenError::GenerationNotFound(options.id.to_string()));
    }
    match options.encryption {
        Encryption::None => {}
        Encryption::Symmetric => {
            if !options.recipients.is_empty() {
                return Err(XgenError::msg(
                    "--encrypt and --encrypt-to are mutually exclusive",
                ));
            }
            gpg::ensure_available()?;
        }
        Encryption::Recipients => {
            if options.recipients.is_empty() {
                return Err(XgenError::msg("--encrypt-to needs at least one key"));
            }
            gpg::ensure_available()?;
        }
    }
    if options.sign && options.encryption != Encryption::None && engine.config().sign_key.is_none()
    {
        return Err(XgenError::msg(
            "X_GEN_SIGN_KEY is not set (required for --sign)",
        ));
    }

    let manifest = engine.manifest(&options.id)?;
    let temp = engine.tempdir()?;
    util::copy_tree_contents(&engine.gen_dir(&options.id), temp.path())?;
    let _ = fs::remove_file(temp.path().join("pinned"));

    let bundle_text = format!(
        "schema=1\nid={}\nhostname={}\ncreated={}\nexported={}\nroot_subvol={}\nwith_data={}\n",
        options.id,
        manifest.hostname,
        manifest.created,
        util::now_rfc3339(),
        manifest.root_subvol,
        if options.with_data { 1 } else { 0 }
    );
    util::write_atomic(
        &temp.path().join("BUNDLE.txt"),
        bundle_text.as_bytes(),
        0o600,
    )?;

    if options.with_data {
        match engine.backend()? {
            Backend::Btrfs => export_btrfs_data(engine, options, temp.path())?,
            Backend::Dir => {
                util::copy_path(
                    &engine.snapshot_path(&options.id),
                    &temp.path().join("snapshot"),
                )?;
            }
            Backend::Off => {
                return Err(XgenError::msg(
                    "cannot export snapshot data: generations are not supported",
                ));
            }
        }
    }

    archive::write_checksums(temp.path())?;

    let use_zstd = util::command_exists("zstd")
        && options.output.as_ref().is_none_or(|path| {
            let name = path.to_string_lossy();
            name.ends_with(".tar.zst") || name.ends_with(".tar.zst.gpg")
        });
    let compression = if use_zstd {
        Compression::Zstd
    } else {
        Compression::Gzip
    };
    let mut output = options.output.clone().unwrap_or_else(|| {
        PathBuf::from(format!(
            "x-gen-{}-{}.{}",
            options.id,
            util::today_stamp(),
            compression.extension()
        ))
    });
    if options.encryption != Encryption::None && !output.to_string_lossy().ends_with(".gpg") {
        output = PathBuf::from(format!("{}.gpg", output.display()));
    }

    let signature = write_output(engine, options, temp.path(), compression, &output, reporter)?;
    reporter.log(&format!(
        "generation {} exported to {}",
        options.id,
        output.display()
    ));
    Ok(ExportOutcome {
        path: output,
        signature,
    })
}

fn export_btrfs_data(
    engine: &Engine,
    options: &ExportOptions,
    temp: &std::path::Path,
) -> Result<()> {
    if !util::is_root() {
        return Err(XgenError::msg("btrfs data export requires root"));
    }
    let readonly = engine
        .config()
        .snapshots
        .join(format!(".export-{}", options.id));
    let _ = backend::btrfs::delete_subvolume(&readonly);
    if backend::btrfs::create_readonly_snapshot(&engine.snapshot_path(&options.id), &readonly)
        .is_err()
    {
        return Err(XgenError::msg(format!(
            "cannot snapshot {} for export",
            options.id
        )));
    }
    let stream = temp.join("snapshot.btrfs");
    if let Err(error) = backend::btrfs::send(&readonly, &stream) {
        let _ = backend::btrfs::delete_subvolume(&readonly);
        return Err(XgenError::msg(format!(
            "btrfs send failed for generation {}: {error}",
            options.id
        )));
    }
    let _ = backend::btrfs::delete_subvolume(&readonly);
    Ok(())
}

fn write_output(
    engine: &Engine,
    options: &ExportOptions,
    temp: &std::path::Path,
    compression: Compression,
    output: &std::path::Path,
    reporter: &dyn Reporter,
) -> Result<Option<PathBuf>> {
    if options.encryption == Encryption::None {
        archive::create_archive(temp, output, compression)?;
        if !options.sign {
            return Ok(None);
        }
        let key = engine
            .config()
            .sign_key
            .as_deref()
            .ok_or_else(|| XgenError::msg("X_GEN_SIGN_KEY is not set (required for --sign)"))?;
        let signature = PathBuf::from(format!("{}.sig", output.display()));
        gpg::sign_detached(engine, key, output, &signature)?;
        let _ = fs::set_permissions(&signature, fs::Permissions::from_mode(0o600));
        reporter.log(&format!("signed bundle: {}", signature.display()));
        return Ok(Some(signature));
    }

    let compressed = temp.join(format!("bundle.{}", compression.extension()));
    archive::create_archive(temp, &compressed, compression)?;
    let sign_key = if options.sign {
        engine.config().sign_key.as_deref()
    } else {
        None
    };
    gpg::encrypt(
        engine,
        &compressed,
        output,
        options.encryption,
        &options.recipients,
        sign_key,
    )?;
    let _ = fs::remove_file(&compressed);
    let _ = fs::set_permissions(output, fs::Permissions::from_mode(0o600));
    match options.encryption {
        Encryption::Symmetric => reporter.log(&format!(
            "encrypted bundle (symmetric, AES256): {}",
            output.display()
        )),
        Encryption::Recipients => reporter.log(&format!(
            "encrypted bundle (recipients: {}): {}",
            options.recipients.join(" "),
            output.display()
        )),
        Encryption::None => {}
    }
    if let Some(key) = sign_key {
        reporter.log(&format!("embedded signature by {key}"));
    }
    Ok(None)
}
