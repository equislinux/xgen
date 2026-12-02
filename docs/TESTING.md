# Testing

All tests run inside the repository; temporary directories are created under
`xgen/.tmp/tests`. The recommended local environment:

```bash
./scripts/test.sh    # full suite only
./scripts/check.sh   # fmt + clippy -D warnings + full suite
```

The scripts export `CARGO_HOME="$PWD/.cargo"` and `TMPDIR="$PWD/.tmp"` and keep
all caches and temporary directories inside the repository.

## Test layout

Unit tests live in `tests/` subdirectories next to the module they exercise and
are included with `#[cfg(test)] #[path = "tests/<name>.rs"] mod tests;`.
Implementation files contain no test bodies. CLI integration tests live in
`crates/xgen/tests/` by typology.

## Test matrix

| Target | Coverage |
|---|---|
| `xgen-core` unit tests (40) | ids (including overflow), manifests, hashing exclusions, archive safety/checksums, fstab/GRUB rewrite, system.toml parsing, capture, quota units, retention, restore backups, kernel pairing. |
| `tests/generations.rs` (11) | first/second generation, parent/current, manifests, package/service/migration capture, locks, status text/JSON, drift, verify exit code, diff, rollback safety/pending, prune protections, dedupe, invalid ids, root-only state. |
| `tests/boot.rs` (8) | systemd-boot and GRUB entries, rescue entry, frozen shared kernels, multi-kernel, boot retention, prune entry removal, not-managed notice. |
| `tests/export.rs` (10) | metadata and full data round-trip, duplicate/force, checksum tamper rejection, invalid bundle id, signing requirement, symmetric encryption, recipient encryption, detached signatures, wrong passphrase. |
| `tests/home.rs` (4) | capture/exclude/drift/diff/restore/backup/path escape/prune, `home auto` and skip. |
| `tests/restore.rs` (2) | package database preference (xpm vs pacman), unsafe file-list entries, missing paths, traversal rejection. |
| `tests/system.rs` (1) | TOML plan, package/service/theme actions, no-removal-without-prune, dry-run. |
| `tests/btrfs.rs` (gated) | real loop btrfs: snapshot, self-consistent fstab, rollback, granular restore, `btrfs send` export, receive import writable fork, quota init. |

The btrfs test prints a skip unless run as root with `btrfs-progs` and
`losetup`. GPG tests are skipped when `gpg` is unavailable.

## Warnings policy

The release gate is:

```bash
./scripts/check.sh
```

No `unwrap`/`expect` is used on external input or I/O in production paths.
Tests may unwrap assertions. `unsafe_code` is forbidden at the workspace level.

## Manual smoke test

```bash
TMP="$PWD/.tmp/manual"
mkdir -p "$TMP"/{root/etc,root/boot,root/usr/lib/modules/6.9.0-test,state,snapshots}
printf 'host\n' > "$TMP/root/etc/hostname"
printf 'kernel\n' > "$TMP/root/boot/vmlinuz-linux"
printf 'initrd\n' > "$TMP/root/boot/initramfs-linux.img"

./target/debug/xgen --backend dir --root "$TMP/root" --state "$TMP/state" \
  --snapshots "$TMP/snapshots" --boot off --temp-dir "$PWD/.tmp" \
  --kernel-release 6.9.0-test --tooling-version test new --reason manual
./target/debug/xgen --backend dir --state "$TMP/state" \
  --snapshots "$TMP/snapshots" --boot off status
```

## Acceptance checklist

- [x] all system generation commands implemented and tested on dir backend;
- [x] boot entry formats, multi-kernel and retention tested;
- [x] export/import with metadata, data, signatures and encryption tested;
- [x] home generation lifecycle tested;
- [x] system.toml plan/apply dry-run tested;
- [x] path traversal, invalid ids, checksum tamper and unsafe package paths tested;
- [x] fmt and clippy clean, no production `unwrap`/`expect`;
- [x] btrfs integration test implemented (root-gated); run with `sudo ./scripts/test-btrfs.sh`.
