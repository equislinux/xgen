# Migration from the Bash engine

The Rust tool is a drop-in replacement for the command surface and the on-disk
format. It has not been wired into `scripts/` or the ISO yet; the Bash engine
remains the reference until the staged rollout below is complete.

## Command mapping

| Bash engine | Rust |
|---|---|
| `x gen new` / `x-gen-new.sh` | `xgen new` |
| `x gen list` | `xgen list` |
| `x gen status [--json]` | `xgen status [--json]` |
| `x gen boot` | `xgen boot` |
| `x gen rollback <id>` | `xgen rollback <id>` |
| `x gen diff <a> <b>` | `xgen diff <a> <b>` |
| `x gen verify [id]` | `xgen verify [id]` |
| `x gen pin <id> [--unpin]` | `xgen pin <id> [--unpin]` |
| `x gen prune` | `xgen prune` |
| `x gen restore ...` | `xgen restore ...` |
| `x gen export ...` | `xgen export ...` |
| `x gen import ...` | `xgen import ...` |
| `x gen quota ...` | `xgen quota ...` |
| `x gen plan/apply` | `xgen plan/apply` |
| `x home ...` | `xgen home ...` |
| `xgen_maybe_new` (hooks) | `xgen auto --reason ...` |
| `hgen_new` (hooks) | `xgen home auto --label ...` |

## Environment compatibility

Every `X_GEN_*`, `X_HGEN_*`, `X_PKG_*`, `X_TS`, `X_STATE_DIR`, `X_BIN` and
`X_DRY_RUN` variable remains supported. `XGEN_TMPDIR`, `X_GEN_KERNEL_RELEASE`,
`X_GEN_TOOLING_VERSION`, `X_GEN_PACKAGES_FILE` and `X_GEN_SERVICES_FILE` are
additive test/automation overrides. Flags override environment variables.

## Suggested staged rollout

1. Build `xgen` in release mode and ship it in the `x-scripts` package payload.
2. Convert the `bin/x-gen-*.sh` wrappers into thin `exec xgen ...` shims,
   keeping the `x gen` dispatcher intact.
3. Convert `hooks/pacman-gen.sh` to `xgen auto --reason ...`; convert
   `install/user-seed.sh` to `xgen home auto --label pre-setup`.
4. Keep the Bash engine in the package for one release cycle as a fallback.
5. Run the full ISO acceptance cycle with the Rust backend:
   install → first boot → update → rollback → restore → export/import →
   multi-kernel → BIOS/UEFI → ARM if applicable.
6. Only then remove the Bash generation engine and its tests.

Do not regenerate the ISO payload or publish anything until the integration
decision is explicit.

## Behavioral notes

- Logs from `xgen` go to stderr; command results (`new` id, list/status/diff
  output, prune lines) go to stdout. The Bash engine mixed logs into stdout.
- Invalid generation ids are rejected before any path is built.
- Mutating CLI commands take an advisory state lock.
- Archive extraction rejects absolute paths, `..` components and unsafe
  symlink targets.
- Imported bundles do not duplicate `snapshot/`/`snapshot.btrfs` into the
  generation metadata directory.
- `system.toml` is parsed as full TOML instead of the Bash subset parser.
- State files are written atomically.
- `xgen new` with automatic reasons keeps the Bash deduplication rules;
  `xgen new` with `manual`, `install` or `pre-rollback` always records.
