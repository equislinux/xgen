# State and schemas

## System state

```
<state>/current                     default generation id, one line
<state>/pending                     rollback target for the next boot (optional)
<state>/generations/<id>/           generation metadata
<state>/.lock                       advisory mutation lock
<snapshots>/<id>                    writable snapshot of the root tree
```

`<state>` defaults to `/var/lib/x` and `<snapshots>` to `/.snapshots`. Both are
root-only (`0700`) on installed systems. On the installed layout:

```
@           -> /            live root
@home       -> /home        never part of system snapshots
@snapshots  -> /.snapshots  snapshots
@xstate     -> /var/lib/x   shared metadata
```

## Generation metadata

```
<state>/generations/<id>/
  manifest.json        schema 2 provenance and captures
  packages.tsv         name version, sorted
  services.txt         enabled systemd units, sorted
  migrations.txt       user<TAB>marker, sorted
  boot/                archived vmlinuz-* and initramfs-*.img
  boot/kernels.tsv     pkgbase/release/vmlinuz/initramfs (multi-kernel)
  boot/<pkgbase>.id    cached content id for the shared ESP copy
  snapshot.uuid        btrfs subvolume UUID
  pinned               presence means never prune
```

The package manager transaction locks are deliberately removed from the
snapshot (`var/lib/pacman/db.lck`, `var/lib/xpm/transaction.lock`).

## Manifest schema 2

```json
{
  "schema": 2,
  "id": "0002",
  "parent": "0001",
  "reason": "update",
  "label": "safety",
  "created": "2026-01-01T00:00:00Z",
  "hostname": "x",
  "backend": "btrfs",
  "package_backend": "xpm",
  "root_subvol": "/@snapshots/0002",
  "x_scripts": "0.1.0-53",
  "kernel": { "release": "6.12.1" },
  "cmdline": "root=UUID=... rw rootflags=subvol=/@",
  "configs": { "etc_sha256": "..." },
  "packages": { "count": 123, "sha256": "..." },
  "services": { "count": 12 },
  "migrations": { "count": 3 }
}
```

| Field | Notes |
|---|---|
| `parent` | Running or previous generation at creation time; `null` for the first. |
| `reason` | `install`, `manual`, `setup`, `update`, `apply`, `<manager>`, `<manager>-pre`, `pre-rollback`, `pre-update`. |
| `root_subvol` | `/@` for the installer's live generation, otherwise `<prefix>/<id>`. |
| `x_scripts` | Tooling version from xpm/pacman or the override. |
| `kernel.release` | Kernel release captured at creation. |
| `cmdline` | Cmdline capture used to rebuild boot options. |
| `configs.etc_sha256` | Tree hash re-anchored to the snapshot. |
| `packages.sha256` | SHA-256 of `packages.tsv` (`n/a` when absent). |

Reads are tolerant of missing fields. Writes are pretty JSON with a trailing
newline. Field names and types match the Bash engine.

## `/etc` tree hash

Regular files only, no symlink following, no cross-filesystem traversal.
Excluded names anywhere: `.pwd.lock`, `mtab`, `.updated`, `resolv.conf`,
`adjtime`, `ld.so.cache`. Excluded paths: root `fstab`, `default/grub` (generation-specific boot cmdline),
`pacman.d/gnupg/*`, `libvirt/*`. Paths are sorted by raw bytes and hashed as GNU
`sha256sum`-style lines, matching the Bash implementation.

## Home state

```
<home-state>/current
<home-state>/<id>/manifest.json
<home-state>/<id>/files/          copy of the included dotfiles
<home-state>/<id>/files.sha256    rel<TAB>sha256 listing
<home-state>/<id>/pinned          optional
```

Home manifest schema 1:

```json
{
  "schema": 1,
  "id": "0001",
  "parent": null,
  "label": "daily",
  "created": "2026-01-01T00:00:00Z",
  "home": "/home/user",
  "include": ".bashrc .bash_profile .profile .zshrc .zshenv .gitconfig .config",
  "paths": 7,
  "sha256": "..."
}
```

`paths` counts the include roots that existed. `sha256` is the hash of the
`files.sha256` listing file.

## Boot layout

```
<boot>/loader/entries/x-gen-<id>.conf        systemd-boot primary kernel
<boot>/loader/entries/x-gen-<id>-<pkgbase>.conf
<boot>/loader/entries/x.conf                 mirror of the default
<boot>/loader/entries/x-rescue.conf          rescue.target
<boot>/loader/loader.conf                    default pointer
<boot>/grub/custom.cfg                       GRUB menu entries
<boot>/x/kernels/<pkgbase>-<content-id>/     shared kernel/initramfs copies
```

The running generation uses the live ESP kernels (`/vmlinuz-linux`,
`/initramfs-linux.img`). Frozen generations use their archived copy under
`x/kernels`. The newest generation becomes `current` and the boot default;
`rollback` overrides it until a newer generation exists.
