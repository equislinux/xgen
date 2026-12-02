# CLI

```
xgen [GLOBAL OPTIONS] <COMMAND> [COMMAND OPTIONS]
```

Global flags are accepted before or after the system subcommand. Flags override
environment variables; environment variables override defaults. Logs go to
stderr, machine-readable results go to stdout. `NO_COLOR` or `--no-color`
disables ANSI styling.

## System commands

| Command | Usage | Behavior |
|---|---|---|
| `new` | `xgen new [--reason R] [--label L] [--force]` | Records a generation and prints its id. Automatic reasons (`setup`, `update`, `apply`, `pacman`, `xpm`, `*-pre`) are deduplicated unless `--force`/`X_GEN_FORCE=1`. |
| `list` | `xgen list` | Prints `ID CREATED REASON LABEL`; markers: `*` default, `r` running, `p` pinned. |
| `status` | `xgen status [--json]` | Text status or the single-line JSON schema 1. |
| `boot` | `xgen boot` | Regenerates systemd-boot/GRUB entries; prints a notice and exits 0 when not managed. |
| `rollback` | `xgen rollback <id> [--no-safety]` | Creates a safety generation, pins the target, sets `current` and `pending`, rewrites boot defaults. |
| `diff` | `xgen diff <a> <b>` | Packages, services, migrations, kernel, `/etc` hash and root subvolume differences. |
| `verify` | `xgen verify [id]` | Compares the live system against the generation; exits 1 on drift. |
| `pin` | `xgen pin <id> [--unpin]` | Adds or removes the `pinned` marker. |
| `prune` | `xgen prune [--older-than DAYS] [--dry-run]` | Keeps newest `--keep`, running, current/default, pinned and younger-than-DAYS generations. |
| `restore` | `xgen restore <path> [--from ID] [--dest PATH]` | Restores a file or tree; differing destinations are backed up as `.bak.<ts>`. |
| `restore --pkg` | `xgen restore --pkg <name> [--from ID] [--dest ROOT]` | Restores every file owned by a package using the xpm/pacman database inside the snapshot. |
| `export` | `xgen export <id> [--out FILE] [--with-data] [--sign] [--encrypt] [--encrypt-to KEY]...` | Creates a portable bundle. |
| `import` | `xgen import <file> [--force] [--allow-metadata-only]` | Verifies and imports a bundle; does not select it automatically. |
| `quota init` | `xgen quota init [--limit SIZE]` | Enables btrfs quotas and an optional exclusive limit. |
| `quota status` | `xgen quota status` | Shows usage and qgroups, or that quotas are unavailable. |
| `plan` | `xgen plan <system.toml>` | Prints actions to reconcile the declaration. |
| `apply` | `xgen apply <system.toml> [--dry-run]` | Executes the plan, records a generation best-effort. |
| `auto` | `xgen auto [--reason R] [--label L]` | Hook entry point; honors `--skip`/`X_GEN_SKIP`, unsupported backends and non-root. |

`--keep N` and `--dry-run` are global flags. `--dry-run` is also accepted by
`apply`; either form is equivalent.

## Home commands

```
xgen home new [--label L]
xgen home list
xgen home status [--json]
xgen home diff <a> <b>
xgen home restore <path> [--from ID] [--dest PATH]
xgen home prune [--dry-run]
xgen home auto [--label L]
```

`xgen home prune` uses `--home-keep` (default 10). `xgen home auto` honors
`--home-skip`/`X_HGEN_SKIP`.

## Global flags and environment

| Flag | Environment | Default |
|---|---|---|
| `--root` | `X_GEN_ROOT` | `/` |
| `--state` | `X_GEN_STATE` | `/var/lib/x` |
| `--generations-dir` | `X_GEN_DIR` | `STATE/generations` |
| `--current-file` | `X_GEN_CURRENT` | `STATE/current` |
| `--snapshots` | `X_GEN_SNAPSHOTS` | `/.snapshots` |
| `--subvol-prefix` | `X_GEN_SUBVOL_PREFIX` | auto from findmnt |
| `--backend` | `X_GEN_BACKEND` | `auto` |
| `--boot` | `X_GEN_BOOT` | `auto` |
| `--boot-dir` | `X_GEN_BOOT_DIR` | `/boot` |
| `--boot-keep` | `X_GEN_BOOT_KEEP` | `0` (keep all entries) |
| `--cmdline` | `X_GEN_CMDLINE` | `/proc/cmdline` |
| `--live-subvol` | `X_GEN_LIVE_SUBVOL` | unset |
| `--running` | `X_GEN_RUNNING` | derived from cmdline |
| `--sign-key` | `X_GEN_SIGN_KEY` | unset |
| `--passphrase` | `X_GEN_PASSPHRASE` | unset |
| `--keep` | `X_GEN_KEEP` | `5` |
| `--qgroup` | `X_GEN_QGROUP` | unset |
| `--packages-file` | `X_GEN_PACKAGES_FILE` | live capture |
| `--services-file` | `X_GEN_SERVICES_FILE` | live capture |
| `--system-packages` | `X_GEN_SYSTEM_PACKAGES` | live capture |
| `--system-services` | `X_GEN_SYSTEM_SERVICES` | live capture |
| `--kernel-release` | `X_GEN_KERNEL_RELEASE` | running/newest module |
| `--tooling-version` | `X_GEN_TOOLING_VERSION` | xpm/pacman query |
| `--user-state-dir` | `X_STATE_DIR` | `$HOME/.local/state/x` |
| `--x-bin` | `X_BIN` | unset |
| `--timestamp` | `X_TS` | current local time |
| `--skip` | `X_GEN_SKIP` | off |
| `--dry-run` | `X_DRY_RUN` | off |
| `--temp-dir` | `XGEN_TMPDIR` | system temp |
| `--pkg-backend` | `X_PKG_BACKEND` | `auto` |
| `--pkg-xpm-db` | `X_PKG_XPM_DB` | `/var/lib/xpm` |
| `--pkg-pacman-db` | `X_PKG_PACMAN_DB` | `/var/lib/pacman` |
| `--pkg-no-alpm-hooks` | `X_PKG_NO_ALPM_HOOKS` | off |
| `--home-state` | `X_HGEN_STATE` | `$XDG_DATA_HOME/x/home-gens` or `$HOME/.local/share/x/home-gens` |
| `--home` | `X_HGEN_HOME` | `$HOME` |
| `--include` | `X_HGEN_INCLUDE` | `.bashrc .bash_profile .profile .zshrc .zshenv .gitconfig .config` |
| `--exclude` | `X_HGEN_EXCLUDE` | `Cache CachedData GPUCache logs` |
| `--home-keep` | `X_HGEN_KEEP` | `10` |
| `--home-skip` | `X_HGEN_SKIP` | off |
| `--no-color` | `NO_COLOR` | off |

## Exit codes

| Code | Meaning |
|---|---|
| 0 | Success, including `verify` with no drift and `boot` when not managed. |
| 1 | Runtime error, invalid input, or `verify` drift. |
| 2 | clap usage error. |

## Examples

```bash
sudo xgen new --reason manual --label "before tinkering"
xgen status
xgen status --json
sudo xgen rollback 0002
sudo xgen restore /etc/sddm.conf --from 0002
sudo xgen restore --pkg kitty --from 0002
sudo xgen export 0002 --out /root/gen-0002.tar.zst --sign
sudo xgen import /root/gen-0002.tar.zst
xgen home new --label daily
xgen home restore .config/app/app.conf --from 0003
```
