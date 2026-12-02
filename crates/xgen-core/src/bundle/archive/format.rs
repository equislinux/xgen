//! Compression selection by output extension and magic bytes.

use std::fs::File;
use std::io::Read;
use std::path::Path;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Compression {
    Zstd,
    Gzip,
    Tar,
}

impl Compression {
    pub fn extension(self) -> &'static str {
        match self {
            Self::Zstd => "tar.zst",
            Self::Gzip => "tar.gz",
            Self::Tar => "tar",
        }
    }
}

pub fn compression_of(path: &Path) -> Compression {
    let mut file = match File::open(path) {
        Ok(file) => file,
        Err(_) => return Compression::Tar,
    };
    let mut magic = [0_u8; 4];
    let read = file.read(&mut magic).unwrap_or(0);
    if read >= 4 && magic == [0x28, 0xb5, 0x2f, 0xfd] {
        Compression::Zstd
    } else if read >= 2 && magic[..2] == [0x1f, 0x8b] {
        Compression::Gzip
    } else {
        Compression::Tar
    }
}
