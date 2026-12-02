use std::fs;

use super::*;

#[test]
fn round_trips_archives_with_dot_prefix() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("source");
    fs::create_dir_all(source.join("snapshot/etc")).unwrap();
    fs::write(source.join("manifest.json"), b"{}\n").unwrap();
    fs::write(source.join("snapshot/etc/app.conf"), b"v1\n").unwrap();
    for compression in [Compression::Zstd, Compression::Gzip, Compression::Tar] {
        let output = dir
            .path()
            .join(format!("bundle.{}", compression.extension()));
        create_archive(&source, &output, compression).unwrap();
        let extracted = dir.path().join(format!("out-{}", compression.extension()));
        extract_archive(&output, &extracted).unwrap();
        assert!(extracted.join("manifest.json").is_file());
        assert!(extracted.join("snapshot/etc/app.conf").is_file());
    }
}
