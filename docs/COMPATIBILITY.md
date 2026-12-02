# Compatibility audit and remaining integration work

This audit compares the Rust engine with the Bash generation framework:
`scripts/install/helpers/xgen.sh`, `xgen-home.sh`, `xgen-system.sh`, the
`bin/x-gen-*.sh` / `bin/x-home-*.sh` wrappers, the package-manager hook entry
point and the documented environment contract.

## Result

All generation-management behavior is implemented in Rust. The remaining work
is integration: packaging the binary, wiring the `x` dispatcher and hooks,
building it into the ISO, and validating on real btrfs/VM/ARM targets.

## System generation coverage

| Bash behavior | Rust implementation |
|---|---|
| log/warn/die | `reporter.rs`, `error.rs`, CLI output |
| `xgen_check_state_readable` | `state/mod.rs` |
| `xgen_is_safe_relpath` | `util/path.rs` |
| `xgen_backend`, `xgen_supported` | `backend/mod.rs`, `engine.rs` |
| `xgen_gen_dir`, `manifest_path`, `snapshot_path` | `config/mod.rs` |
| `xgen_gen_ids`, `valid_id`, `require_id`, `id_next` | `state/ids.rs`, `id.rs` |
| `xgen_current`, `current_set`, `pending*` | `state/pointers.rs` |
| JSON escaping | serde (`manifest/*`, `inspect/types.rs`) |
| `xgen_hash_tree` and exclusions | `hash.rs` |
| kernel release, cmdline, tooling version | `capture/host.rs`, `state/running.rs` |
| capture packages/services/migrations | `capture/*.rs` |
| kernel archive, `kernels.tsv`, pairing, primary, bootable | `kernel/capture.rs`, `kernel/table.rs` |
| manifest field/hash/write | `manifest/system.rs`, `state/manifests.rs`, `lifecycle/manifest.rs` |
| root device, subvolume prefix, default subvol, cmdline per gen | `config/mod.rs`, `state/running.rs` |
| snapshot create/remove, subvolid, fstab/GRUB patch, mount/release | `snapshot/*.rs`, `backend/btrfs/*.rs` |
| running id, boot enabled, kernel content id, ESP copy | `state/running.rs`, `boot/mod.rs`, `kernel/store.rs` |
| boot entries/menu/retention | `boot/plan.rs`, `boot/systemd_boot.rs`, `boot/grub.rs`, `boot/maintenance.rs` |
| reason dedupe, pre-safety, state comparison | `lifecycle/dedupe.rs` |
| new/maybe-new/rollback | `lifecycle/new.rs`, `lifecycle/rollback.rs` |
| diff/verify | `inspect/diff.rs`, `inspect/verify.rs` |
| pin/delete/prune | `retention/*.rs` |
| list/status/status JSON | `inspect/list.rs`, `inspect/status.rs` |
| quota init/status/limit syntax | `quota/*.rs` |
| GPG detection/wrappers, export/import | `bundle/gpg.rs`, `bundle/export.rs`, `bundle/import.rs`, `bundle/archive/*` |
| backup/restore file/tree/package | `restore/*.rs` |
| CLI wrappers and options | `crates/xgen/src/cli/*`, `run/*` |

## Home generation coverage

| Bash behavior | Rust implementation |
|---|---|
| config/include/exclude/keep | `home/config.rs` |
| current/id allocation/manifest | `home/engine.rs`, `manifest/home.rs` |
| capture/listing/include copy/exclusions | `home/capture.rs` |
| list/status/JSON/diff | `home/inspect.rs` |
| restore/backups/path validation | `home/restore.rs` |
| prune/current/pinned | `home/prune.rs` |
| `home auto`/`X_HGEN_SKIP` | `home/capture.rs`, `run/home.rs` |

## Declarative system coverage

| Bash behavior | Rust implementation |
|---|---|
| TOML subset parser | full TOML via `system/model.rs` |
| current hostname/timezone/locale/theme | `system/current.rs` |
| plan output | `system/plan.rs` |
| hostname/timezone/locale actions | `system/apply.rs`, `system/validate.rs` |
| package backend/install/remove | `system/pkg.rs` |
| services/theme | `system/apply.rs` |
| post-apply generation | `system/apply.rs` + `lifecycle` |

## Boot typology

Both boot systems supported today are isolated behind
`boot::writer::BootWriter`:

| Writer | Module | Owns |
|---|---|---|
| systemd-boot | `boot/systemd_boot.rs` | `loader/entries/x-gen-*.conf`, `loader.conf`, `x.conf`, `x-rescue.conf`, entry sweep |
| GRUB | `boot/grub.rs` | `grub/custom.cfg`, defaults, rescue entry |

`boot/plan.rs` only computes loader-neutral `BootEntry`/`BootPlan` values,
kernel copies and keep/default policy. `boot/mod.rs` detects present layouts,
applies shared maintenance and calls every present writer. If only GRUB is
present, only GRUB is written; if only systemd-boot is present, only
systemd-boot is written; if both are present, both are updated. Adding another
boot typology means adding one writer module and registering it in
`boot::writer::writers()`.

## Remaining compatibility-layer work

This is the backlog to turn the local Rust project into the shipped engine. It
is not missing generation logic; it is integration and validation work.

### P0 - packaging and ISO

1. Add the `xgen` binary to `x-scripts` packaging. `packaging/PKGBUILD` is
   currently `arch=('any')` and installs shell payloads; a compiled binary
   requires either architecture-specific packages or a separate `xgen`
   package plus an `x-scripts` dependency.
2. Decide the install path (`/usr/bin/xgen` vs `/usr/share/x/bin/xgen` with a
   symlink) and keep it stable for the `x` dispatcher.
3. Ship the binary in the live ISO and the installed target; update the bundled
   `x-scripts` package in the `x` repository. Do not regenerate the payload
   until the integration decision is explicit.
4. Publish to the `[x]` repository through the normal signed package flow.
5. Verify binary size and dependency closure; consider a musl/static build for
   rescue and WSL.

### P0 - dispatcher and hooks

6. Make `bin/x` dispatch `gen`/`home` to `xgen`, or replace the
   `bin/x-gen-*.sh` / `x-home-*.sh` wrappers with thin `exec xgen ...` shims.
7. Convert `hooks/pacman-gen.sh` to `xgen auto --reason <manager>[-pre]`.
8. Convert `install/user-seed.sh` to `xgen home auto --label pre-setup`.
9. Convert `x-update.sh`, `x-setup` and kernel commands to the appropriate
   `xgen new`/`xgen auto` calls, preserving `X_GEN_SKIP` semantics.
10. Keep the installer's `x gen new --reason install` call working through the
    shim or call `xgen new` directly.
11. Audit stdout/stderr consumers: `xgen` logs to stderr while the Bash engine
    logged to stdout.

### P0 - validation on real targets

12. Run the root-gated btrfs test on a disposable VM:
    `sudo ./scripts/test-btrfs.sh`.
13. Run the full ISO acceptance cycle: install, first boot, update, rollback,
    restore, export/import, multi-kernel, UEFI and BIOS.
14. Interop-test bundles in both directions: Bash export → Rust import and
    Rust export → Bash import.
15. Import/read an existing Bash-created state tree and compare list/status/
    diff/verify output with the Bash engine.

### P1 - portability and recovery

16. Cross-compile and package for aarch64; validate `systemd-boot` and GRUB
    paths on ARM.
17. Decide WSL behavior: dir backend/home generations are the expected
    degraded mode; document unavailable commands.
18. Ship a recovery path for a missing/corrupt binary; keep the Bash engine as
    fallback for at least one release cycle or provide a static rescue binary.

### P1 - CI and quality

19. Add fmt, clippy with `-D warnings`, unit/integration tests, GPG tests and a
    btrfs VM job to CI.
20. Add ISO smoke tests that assert generation `0001`, first-boot `0002`,
    `x gen verify`, rollback and boot entry contents.
21. Add an ARM cross-build job and a WSL import smoke test.

### P2 - compatibility polish

22. Add shell completions and a man page generated from the clap definition.
23. Update wiki/CLI documentation and the migration guide.
24. If explicit boot typology selection is needed when both layouts exist, add
    a `--boot-writers` filter; the writer layer already supports it.
25. Consider migrating `X_GEN_PKG_MANAGER` parent-process detection from the
    hook script into the Rust hook entry point.

### Deferred features (not part of the Bash parity contract)

- Boot load-on-selection.
- Unified Kernel Images, Secure Boot signing and TPM-bound LUKS.
- Additional bootloader typologies.
- A privileged daemon/helper; `xgen` remains a one-shot CLI.
- Automatic in-place migration of running state; a dry-run audit is recommended
  first.

## Verification evidence

```bash
./scripts/check.sh
# fmt + clippy -D warnings + 77 tests, all green
sudo ./scripts/test-btrfs.sh   # root-gated, not run in this environment
```

The 77 tests cover the dir backend, boot writers, multi-kernel, export/import,
GPG signing/encryption, home generations, restore, system.toml, path traversal,
invalid ids and checksum tampering.
