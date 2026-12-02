//! Archive creation using GNU tar for compatible `./` listings.

use std::ffi::OsString;
use std::fs::{self, File};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use flate2::write::GzEncoder;
use tempfile::NamedTempFile;

use crate::error::{Result, XgenError};
use crate::util;

use super::format::Compression;

pub fn create_archive(source: &Path, output: &Path, compression: Compression) -> Result<()> {
    let parent = output
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let temp = NamedTempFile::new_in(parent).map_err(|e| XgenError::io_at(parent, e))?;
    let archive = temp.path().to_path_buf();
    let args = vec![
        OsString::from("-C"),
        source.as_os_str().to_os_string(),
        OsString::from("-cf"),
        archive.as_os_str().to_os_string(),
        OsString::from("."),
    ];
    util::run_checked("tar", &args)?;
    match compression {
        Compression::Tar => {
            temp.persist(output)
                .map_err(|error| XgenError::io_at(output, error.error))?;
        }
        Compression::Zstd => {
            write_zstd(&archive, output)?;
        }
        Compression::Gzip => {
            write_gzip(&archive, output)?;
        }
    }
    let permissions = fs::Permissions::from_mode(0o600);
    fs::set_permissions(output, permissions).map_err(|e| XgenError::io_at(output, e))?;
    Ok(())
}

fn write_zstd(input: &Path, output: &Path) -> Result<()> {
    let mut source = File::open(input).map_err(|e| XgenError::io_at(input, e))?;
    let file = File::create(output).map_err(|e| XgenError::io_at(output, e))?;
    let mut encoder = zstd::Encoder::new(file, 3).map_err(|e| XgenError::io_at(output, e))?;
    std::io::copy(&mut source, &mut encoder).map_err(|e| XgenError::io_at(output, e))?;
    encoder.finish().map_err(|e| XgenError::io_at(output, e))?;
    Ok(())
}

fn write_gzip(input: &Path, output: &Path) -> Result<()> {
    let mut source = File::open(input).map_err(|e| XgenError::io_at(input, e))?;
    let file = File::create(output).map_err(|e| XgenError::io_at(output, e))?;
    let mut encoder = GzEncoder::new(file, flate2::Compression::default());
    std::io::copy(&mut source, &mut encoder).map_err(|e| XgenError::io_at(output, e))?;
    encoder.finish().map_err(|e| XgenError::io_at(output, e))?;
    Ok(())
}
