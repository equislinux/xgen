# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
semantic versioning.

## [Unreleased]

## [0.1.0] - 2026-12-03

Initial local Rust implementation of the X Linux generation framework. Not yet
wired into the `x-scripts` package, ISO payload or published repositories.

### Added

- Rust workspace with `xgen-core` and the `xgen` CLI.
- System generation commands: `new`, `list`, `status`, `boot`, `rollback`,
  `diff`, `verify`, `pin`, `prune`, `restore`, `export`, `import`, `quota`,
  `plan`, `apply` and `auto`.
- Home generation commands: `new`, `list`, `status`, `diff`, `restore`, `prune`
  and `auto`.
- `dir`, `btrfs` and `off` backends, including btrfs send/receive and quota
  support.
- Boot entry generation split into separate systemd-boot and GRUB writers
  behind a `BootWriter` abstraction.
- Shared kernel/initramfs content store on the ESP, multi-kernel capture and
  legacy single-kernel fallback.
- Portable bundles with tar.zst/tar.gz/plain tar, `BUNDLE.sha256`, detached
  signatures, symmetric encryption and recipient encryption.
- Home dotfile generations with include/exclude rules, drift detection,
  restores and prune.
- Declarative `system.toml` plan/apply with full TOML parsing.
- CLI flags for every historical `X_GEN_*`, `X_HGEN_*`, `X_PKG_*`, `X_TS`,
  `X_STATE_DIR`, `X_BIN` and `X_DRY_RUN` input, with environment fallback.
- Local scripts: `scripts/test.sh`, `scripts/check.sh` and
  `scripts/test-btrfs.sh`, keeping caches and temporary files in the workspace.
- Documentation for architecture, CLI, state, bundles, home generations,
  system.toml, testing, migration, modularization and compatibility.
- GPL-3.0-only license and contributing/security policies.

### Changed

- Logs go to stderr while command results stay on stdout.
- Manifests and state pointers are written atomically.
- Mutating commands take an advisory state lock.
- `system.toml` uses full TOML parsing instead of the Bash subset parser.
- Imported bundles do not duplicate snapshot payloads into the metadata
  directory.
- Archive creation uses GNU tar so bundle listings keep the historical `./`
  prefix.

### Fixed

- The `/etc` drift hash ignores the generation-specific `/etc/default/grub`
  rewrite, matching the existing `/etc/fstab` treatment.
- Package capture honors the package manager that invoked a hook
  (`X_PKG_BACKEND`), so pacman transactions are not hidden by a stale xpm
  mirror on the pacman backend.
- Generation ids are validated and bounded before any path is built.
- Imported manifest ids are validated before snapshot or metadata writes.
- Bundle extraction rejects absolute paths, parent components and unsafe
  symlink targets.
- Restore and package file lists reject path traversal.
- Generation id arithmetic cannot overflow.
- Read commands report root-only state clearly.
- Checksum tampering, wrong passphrases and corrupt encrypted bundles are
  rejected before touching state.

### Security

- Checksum verification covers every bundled regular file.
- Detached signatures are verified when present.
- Passphrases are passed to GPG through a private file, never argv.
- No `unsafe` code is allowed in the workspace.

[Unreleased]: https://github.com/equislinux/xgen/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/equislinux/xgen/releases/tag/v0.1.0
