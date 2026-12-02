use super::*;
use tempfile::tempdir;

#[test]
fn round_trips_schema_two() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("manifest.json");
    let manifest = Manifest {
        schema: 2,
        id: "0001".into(),
        reason: "install".into(),
        label: "first".into(),
        kernel: KernelInfo {
            release: "6.9.0".into(),
        },
        configs: ConfigInfo {
            etc_sha256: "abc".into(),
        },
        packages: PackageInfo {
            count: 3,
            sha256: "def".into(),
        },
        services: CountInfo { count: 2 },
        migrations: CountInfo { count: 1 },
        ..Manifest::default()
    };
    manifest.write(&path).unwrap();
    let read = Manifest::read(&path).unwrap();
    assert_eq!(read.id, "0001");
    assert_eq!(read.kernel.release, "6.9.0");
    assert_eq!(read.packages.count, 3);
    assert!(read.parent.is_none());
}

#[test]
fn tolerant_of_missing_fields() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("manifest.json");
    fs::write(&path, br#"{"schema":2,"id":"0001"}"#).unwrap();
    let read = Manifest::read(&path).unwrap();
    assert_eq!(read.id, "0001");
    assert_eq!(read.kernel.release, "");
}
