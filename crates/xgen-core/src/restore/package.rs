//! Package restore using the xpm/pacman database inside the snapshot.

use std::fs;
use std::path::{Path, PathBuf};

use crate::Engine;
use crate::Reporter;
use crate::error::{Result, XgenError};
use crate::id::GenerationId;
use crate::snapshot;
use crate::util;

use super::files::restore_file;

pub fn restore_pkg(
    engine: &Engine,
    package: &str,
    id: &GenerationId,
    destination: Option<&Path>,
    reporter: &dyn Reporter,
) -> Result<()> {
    if package.is_empty() || package.contains('/') {
        return Err(XgenError::msg(format!("invalid package name: {package}")));
    }
    engine.check_state_readable()?;
    let snapshot_path = engine.snapshot_path(id);
    if !snapshot_path.is_dir() {
        return Err(XgenError::msg(format!(
            "generation {id} not found ({})",
            snapshot_path.display()
        )));
    }
    let mount = snapshot::mount_snapshot(engine, id)?;
    let root = mount
        .as_ref()
        .map_or_else(|| snapshot_path.clone(), |guard| guard.path().to_path_buf());

    let generation_version = package_version(&engine.gen_dir(id).join("packages.tsv"), package);
    let xpm_dir = root.join("var/lib/xpm/local").join(package);
    let xpm_dir = xpm_dir.is_dir().then_some(xpm_dir);
    let xpm_version = xpm_dir
        .as_ref()
        .and_then(|dir| util::read_first_line(&dir.join("version")));
    let pacman_dir = find_pacman_dir(&root.join("var/lib/pacman/local"), package);

    let database_dir = match (&xpm_dir, &pacman_dir) {
        (Some(xpm), None) => Some(xpm.clone()),
        (Some(xpm), Some(_)) => {
            if generation_version
                .as_ref()
                .is_some_and(|version| xpm_version.as_ref() == Some(version))
            {
                Some(xpm.clone())
            } else {
                pacman_dir.clone()
            }
        }
        (None, Some(pacman)) => Some(pacman.clone()),
        (None, None) => None,
    };
    let Some(mut database_dir) = database_dir else {
        return Err(XgenError::msg(format!(
            "package {package} not found in generation {id}"
        )));
    };

    let mut files = database_dir.join("files");
    if !files.is_file() {
        let alternative = if xpm_dir.as_ref() == Some(&database_dir) {
            pacman_dir
                .as_ref()
                .filter(|dir| dir.join("files").is_file())
                .cloned()
        } else {
            xpm_dir
                .as_ref()
                .filter(|dir| dir.join("files").is_file())
                .cloned()
        };
        if let Some(alternative) = alternative {
            reporter.warn(&format!(
                "no file list for {package} in {}; using {}",
                database_name(&database_dir),
                database_name(&alternative)
            ));
            database_dir = alternative;
            files = database_dir.join("files");
        }
    }
    if !files.is_file() {
        return Err(XgenError::msg(format!(
            "no file list for package {package} in generation {id}"
        )));
    }

    let prefix = destination
        .map(|path| path.to_string_lossy().trim_end_matches('/').to_string())
        .unwrap_or_default();
    let contents = fs::read_to_string(&files).map_err(|e| XgenError::io_at(&files, e))?;
    let mut count = 0_u64;
    for line in contents.lines() {
        if line.starts_with('%') || line.is_empty() {
            continue;
        }
        let stripped = line.strip_prefix('/').unwrap_or(line);
        let Some(relative) = util::safe_relative(stripped) else {
            reporter.warn(&format!(
                "skipping unsafe path in the package file list: {line}"
            ));
            continue;
        };
        let relative_display = util::path_to_slash(&relative);
        let source = root.join(&relative);
        let target = PathBuf::from(format!("{prefix}/{relative_display}"));
        if !source.exists() {
            reporter.warn(&format!("missing in snapshot: /{relative_display}"));
            continue;
        }
        if source.is_dir() {
            util::ensure_dir(&target)?;
        } else {
            restore_file(&source, &target, &engine.config().backup_stamp())?;
        }
        count += 1;
    }
    reporter.log(&format!(
        "restored {count} path(s) from package {package} (generation {id})"
    ));
    Ok(())
}

fn package_version(path: &Path, package: &str) -> Option<String> {
    let contents = fs::read_to_string(path).ok()?;
    for line in contents.lines() {
        let mut fields = line.split_whitespace();
        if fields.next() == Some(package) {
            return fields.next().map(ToString::to_string);
        }
    }
    None
}

fn find_pacman_dir(base: &Path, package: &str) -> Option<PathBuf> {
    let prefix = format!("{package}-");
    let mut candidates = Vec::new();
    for entry in fs::read_dir(base).ok()?.flatten() {
        if !entry.path().is_dir() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(rest) = name.strip_prefix(&prefix) else {
            continue;
        };
        if rest.as_bytes().first().is_some_and(u8::is_ascii_digit) {
            candidates.push(entry.path());
        }
    }
    candidates.sort_by(|left, right| {
        left.as_os_str()
            .as_encoded_bytes()
            .cmp(right.as_os_str().as_encoded_bytes())
    });
    candidates.into_iter().next()
}

fn database_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string())
}
