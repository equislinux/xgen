//! Manifest construction for a new generation.

use std::fs;
use std::path::Path;

use crate::Engine;
use crate::capture;
use crate::error::Result;
use crate::hash;
use crate::id::GenerationId;
use crate::manifest::{ConfigInfo, CountInfo, KernelInfo, Manifest, PackageInfo};
use crate::util;

use super::types::NewOptions;

pub fn build_manifest(
    engine: &Engine,
    id: &GenerationId,
    parent: Option<&GenerationId>,
    options: &NewOptions,
    package_backend: String,
    root_subvol: &str,
    directory: &Path,
) -> Result<Manifest> {
    let packages_path = directory.join("packages.tsv");
    let services_path = directory.join("services.txt");
    let migrations_path = directory.join("migrations.txt");
    let package_count = count_newlines(&packages_path);
    let package_hash = if packages_path.is_file() {
        util::file_sha256(&packages_path)?
    } else {
        "n/a".to_string()
    };
    let etc_hash =
        hash::hash_tree(&engine.config().root.join("etc"))?.unwrap_or_else(|| "n/a".to_string());
    Ok(Manifest {
        schema: 2,
        id: id.to_string(),
        parent: parent.map(ToString::to_string),
        reason: options.reason.clone(),
        label: options.label.clone(),
        created: util::now_rfc3339(),
        hostname: capture::hostname(engine),
        backend: engine.backend()?.as_str().to_string(),
        package_backend,
        root_subvol: root_subvol.to_string(),
        x_scripts: capture::tooling_version(engine),
        kernel: KernelInfo {
            release: capture::kernel_release(engine),
        },
        cmdline: engine.cmdline(),
        configs: ConfigInfo {
            etc_sha256: etc_hash,
        },
        packages: PackageInfo {
            count: package_count,
            sha256: package_hash,
        },
        services: CountInfo {
            count: count_newlines(&services_path),
        },
        migrations: CountInfo {
            count: count_newlines(&migrations_path),
        },
    })
}

fn count_newlines(path: &Path) -> u64 {
    fs::read(path)
        .map(|bytes| bytes.iter().filter(|byte| **byte == b'\n').count() as u64)
        .unwrap_or(0)
}
