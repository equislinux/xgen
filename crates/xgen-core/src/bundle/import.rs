//! Bundle import and data policy.

use std::fs;
use std::path::{Path, PathBuf};

use crate::Engine;
use crate::Reporter;
use crate::backend::{self, Backend};
use crate::error::{Result, XgenError};
use crate::id::GenerationId;
use crate::manifest::Manifest;
use crate::util;

use super::archive;
use super::gpg;
use super::types::ImportOptions;

pub fn import(
    engine: &Engine,
    options: &ImportOptions,
    reporter: &dyn Reporter,
) -> Result<GenerationId> {
    if !options.file.is_file() {
        return Err(XgenError::BundleNotFound(options.file.clone()));
    }
    engine.check_state_readable()?;
    let temp = engine.tempdir()?;
    let mut decrypted = false;
    let work = if gpg::is_openpgp(&options.file) {
        if !gpg::available() {
            return Err(XgenError::msg(format!(
                "gpg is required to decrypt {}",
                options.file.display()
            )));
        }
        let work = temp.path().join("decrypted");
        if let Err(error) = gpg::decrypt(engine, &options.file, &work) {
            gpg::remove_quietly(&work);
            return Err(XgenError::msg(format!(
                "failed to decrypt {} (wrong passphrase/key or corrupt): {error}",
                options.file.display()
            )));
        }
        decrypted = true;
        reporter.log("bundle decrypted");
        work
    } else {
        options.file.clone()
    };

    archive::extract_archive(&work, temp.path())?;
    if decrypted {
        gpg::remove_quietly(&work);
    }

    match archive::verify_checksums(temp.path()) {
        Ok(true) => {}
        Ok(false) => reporter.warn("bundle has no BUNDLE.sha256; skipping the integrity check"),
        Err(error) => {
            return Err(XgenError::msg(format!(
                "bundle checksum verification failed (corrupt or tampered): {}: {error}",
                options.file.display()
            )));
        }
    }

    verify_signature(engine, options, decrypted, reporter)?;

    let manifest = read_manifest(temp.path())?;
    let id = validate_manifest_id(&manifest)?;
    let generation_dir = engine.gen_dir(&id);
    if Engine::path_exists(&generation_dir) && !options.force {
        return Err(XgenError::msg(format!(
            "generation {id} already exists (use --force to replace it)"
        )));
    }

    import_data(engine, options, temp.path(), &id, reporter)?;

    // The data payload is stored in the snapshot store; do not duplicate it in
    // the generation metadata directory.
    let _ = util::remove_path(&temp.path().join("snapshot.btrfs"));
    let _ = util::remove_path(&temp.path().join("snapshot"));

    util::remove_path(&generation_dir)?;
    util::ensure_dir(&generation_dir)?;
    util::copy_tree_contents(temp.path(), &generation_dir)?;
    let _ = fs::remove_file(generation_dir.join("BUNDLE.txt"));
    reporter.log(&format!(
        "generation {id} imported ('x gen rollback {id}' to select it)"
    ));
    Ok(id)
}

fn verify_signature(
    engine: &Engine,
    options: &ImportOptions,
    decrypted: bool,
    reporter: &dyn Reporter,
) -> Result<()> {
    let signature = PathBuf::from(format!("{}.sig", options.file.display()));
    if signature.is_file() {
        if let Err(error) = gpg::verify(engine, &signature, &options.file) {
            return Err(XgenError::msg(format!(
                "bundle signature verification failed: {} (import the publisher key first): {error}",
                options.file.display()
            )));
        }
    } else if decrypted {
        reporter.log(
            "encrypted bundle (gpg verifies embedded signatures when the signer key is present)",
        );
    } else {
        reporter.warn(&format!(
            "bundle is not signed ({} missing)",
            signature.display()
        ));
    }
    Ok(())
}

fn read_manifest(directory: &Path) -> Result<Manifest> {
    let path = directory.join("manifest.json");
    if !path.is_file() {
        return Err(XgenError::InvalidBundle(
            "no generation id in manifest.json".to_string(),
        ));
    }
    fs::read(&path)
        .map_err(|e| XgenError::io_at(&path, e))
        .and_then(|bytes| serde_json::from_slice::<Manifest>(&bytes).map_err(XgenError::from))
        .map_err(|error| XgenError::InvalidBundle(format!("cannot read manifest.json: {error}")))
}

fn validate_manifest_id(manifest: &Manifest) -> Result<GenerationId> {
    if manifest.id.is_empty() {
        return Err(XgenError::InvalidBundle(
            "no generation id in manifest.json".to_string(),
        ));
    }
    GenerationId::parse(&manifest.id).map_err(|_| {
        XgenError::InvalidBundle("generation id must contain at least four digits".to_string())
    })
}

fn import_data(
    engine: &Engine,
    options: &ImportOptions,
    temp: &Path,
    id: &GenerationId,
    reporter: &dyn Reporter,
) -> Result<()> {
    let btrfs_stream = temp.join("snapshot.btrfs");
    let directory_snapshot = temp.join("snapshot");
    if btrfs_stream.is_file() {
        import_btrfs_data(engine, options, &btrfs_stream, id, reporter)?;
    } else if directory_snapshot.is_dir() {
        util::ensure_dir(&engine.config().snapshots)?;
        let target = engine.snapshot_path(id);
        util::remove_path(&target)?;
        util::copy_path(&directory_snapshot, &target)?;
    }
    Ok(())
}

fn import_btrfs_data(
    engine: &Engine,
    options: &ImportOptions,
    stream: &Path,
    id: &GenerationId,
    reporter: &dyn Reporter,
) -> Result<()> {
    if engine.backend()? != Backend::Btrfs {
        if !options.allow_metadata_only {
            return Err(XgenError::msg(
                "bundle contains btrfs data but the backend is not btrfs (use --allow-metadata-only to skip the snapshot)",
            ));
        }
        reporter.warn("btrfs data in the bundle but the backend is not btrfs; snapshot skipped");
        return Ok(());
    }
    if !util::is_root() {
        return Err(XgenError::msg("btrfs data import requires root"));
    }
    util::ensure_dir(&engine.config().snapshots)?;
    match backend::btrfs::receive(&engine.config().snapshots, stream) {
        Ok(()) => {
            let exported = engine.config().snapshots.join(format!(".export-{id}"));
            let target = engine.snapshot_path(id);
            if backend::btrfs::exists(&target) {
                let _ = backend::btrfs::delete_subvolume(&target);
            }
            if backend::btrfs::exists(&exported) {
                if backend::btrfs::create_snapshot(&exported, &target).is_err() {
                    reporter.warn(&format!(
                        "could not fork the received snapshot into generation {id}"
                    ));
                }
                let _ = backend::btrfs::delete_subvolume(&exported);
            }
            Ok(())
        }
        Err(error) => {
            if !options.allow_metadata_only {
                return Err(XgenError::msg(format!(
                    "btrfs receive failed for {} (use --allow-metadata-only to keep the metadata): {error}",
                    options.file.display()
                )));
            }
            reporter.warn("btrfs receive failed; metadata imported without snapshot data");
            Ok(())
        }
    }
}

pub fn is_signed_bundle(path: &Path) -> bool {
    PathBuf::from(format!("{}.sig", path.display())).is_file()
}
