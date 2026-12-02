//! Path validation and display helpers.

use std::path::{Component, Path, PathBuf};

/// A relative path that cannot escape its base directory.
///
/// Mirrors the Bash guard: one leading slash is ignored, empty paths and any
/// `..` component are rejected.
pub fn safe_relative(value: &str) -> Option<PathBuf> {
    let stripped = value.strip_prefix('/').unwrap_or(value);
    if stripped.is_empty() {
        return None;
    }
    let path = Path::new(stripped);
    for component in path.components() {
        match component {
            Component::Normal(_) | Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    Some(path.to_path_buf())
}

pub fn path_to_slash(path: &Path) -> String {
    path.components()
        .filter_map(|component| match component {
            Component::Normal(part) => Some(part.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("/")
}

#[cfg(test)]
#[path = "tests/path.rs"]
mod tests;
