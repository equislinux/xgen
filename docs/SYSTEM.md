# Declarative system (`system.toml`)

`xgen plan` is read-only. `xgen apply` reconciles the declaration, runs the
required privileged actions and records an `apply` generation best-effort.

## Schema

```toml
[system]
hostname = "x"
timezone = "UTC"
locale = "en_US.UTF-8"

[packages]
explicit = ["kitty", "neovim"]
prune = true

[services]
enable = ["NetworkManager"]

[theme]
name = "x-dark"
```

The file is parsed as full TOML with serde. Unknown fields are ignored.

## Plan

`xgen plan <file>` prints:

- `set hostname`, `set timezone`, `set locale` when they differ;
- `install package` for declared packages not installed;
- `remove package` only when `packages.prune = true`;
- `info: N installed package(s) outside the declaration` otherwise;
- `enable service` for declared units not enabled;
- `set theme` when it differs;
- `plan: nothing applied`.

Read-only sources can be injected with `--system-packages` and
`--system-services` (tests/automation); otherwise the live package/service
capture is used.

## Apply

- `--dry-run` or `X_DRY_RUN=1` prints the plan and `apply: dry-run, nothing
  executed` without touching the system.
- Hostname uses `hostnamectl` inside systemd, otherwise writes `/etc/hostname`.
- Timezone creates `/etc/localtime`; `..` and absolute timezone values are
  rejected.
- Locale uses `localectl` when available, otherwise writes `/etc/locale.conf`;
  `locale-gen` failures are non-fatal.
- Packages use xpm when selected/initialized, otherwise pacman:
  - install: `xpm install --needed --no-confirm` / `pacman -S --needed --noconfirm`
  - remove: `xpm remove --no-confirm --recursive --nosave` / `pacman -Rns --noconfirm`
- Services are enabled with `systemctl enable`; failures are reported as a
  completed action but do not abort the plan.
- Theme is applied through `<X_BIN>/x-theme-set.sh` as the invoking user;
  missing script produces a warning.
- Finally `xgen auto --reason apply --label system.toml` is attempted; an
  unsupported backend, non-root context or a failed generation does not fail
  the apply.

## Example

```bash
xgen plan /etc/x/system.toml
xgen apply /etc/x/system.toml --dry-run
sudo xgen apply /etc/x/system.toml
```
