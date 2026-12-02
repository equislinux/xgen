# Architecture

## Workspace

There are two crates:

| Crate | Role |
|---|---|
| `xgen-core` | State model, validation, lifecycle, boot rendering, bundles, restore, home generations and system.toml. No CLI parsing, no terminal output policy. |
| `xgen` | clap CLI, reporter, flag/env to `Config` mapping and command dispatch. |

`xgen-core` is the only crate that touches state paths. The CLI never joins
user-provided ids into paths; it parses them into `GenerationId` first.

## Module map

| Module | Responsibility |
|---|---|
| `config` | Typed configuration, backend/boot choices, state path derivation. |
| `id` | `GenerationId` newtype: decimal, at least four digits, fits `u128`, numeric ordering. |
| `manifest` | System manifest schema 2 with serde; tolerant reads, deterministic writes. |
| `state` | `current`, `pending`, ids, manifests, running id, subvolume prefix, cmdline. |
| `hash` | Deterministic `/etc` tree hash with the Bash exclusion list. |
| `capture` | Packages, services, migrations, kernel release and tooling version. |
| `backend/mod` | Backend resolution (`auto`, `btrfs`, `dir`, `off`). |
| `backend/btrfs` | Checked wrappers around btrfs-progs: snapshots, send/receive, mounts, quotas. |
| `backend/dir` | Directory copy backend for tests, WSL and degraded systems. |
| `snapshot` | Snapshot creation, self-consistent fstab/GRUB patching, read-only mounts. |
| `kernel` | Kernel archive, `kernels.tsv`, legacy pairing, content ids and ESP copies. |
| `boot` | systemd-boot entries, loader.conf, x.conf, x-rescue, GRUB custom.cfg. |
| `lifecycle` | new/auto/rollback, dedupe rules, manifest build and state ordering. |
| `inspect` | list, status, status JSON, diff and verify. |
| `retention` | pin/unpin, generation deletion and prune policy. |
| `restore` | Path and package restore with backups and database preference. |
| `bundle/mod` | Export/import orchestration, signatures, encryption and data policy. |
| `bundle/archive` | tar creation via GNU tar, safe extraction, BUNDLE.sha256. |
| `bundle/gpg` | GPG invocation, OpenPGP detection and passphrase-file handling. |
| `home` | Home manifests, copies, listings, restore and prune. |
| `system` | Full TOML parse, plan/apply, package backends, theme and service actions. |
| `quota` | btrfs quota init/status. |
| `lock` | Advisory state lock. |
| `util` | Atomic writes, command wrappers, safe relative paths, time helpers. |

## Layering

```
CLI (clap) -> Config -> Engine -> modules
                              -> external commands (btrfs, mount, tar, gpg,
                                 systemctl, package managers)
```

- No `unsafe` code (`unsafe_code = "forbid"`).
- Public library errors are typed with `thiserror`; the binary renders them
  once at the boundary.
- External commands receive argument vectors, never shell strings.
- Warnings are routed through the `Reporter` trait; tests can assert them.
- Mutating CLI commands take an advisory lock on the state directory. The lock
  is taken at the CLI boundary, so nested core calls do not deadlock.

## Ordering guarantees

`xgen new` performs the same sequence as the Bash engine:

1. allocate id and create metadata directory;
2. capture packages, services, migrations and the kernel archive;
3. apply automatic deduplication rules;
4. write the manifest with a live `/etc` hash;
5. create the snapshot and drop package-manager locks from it;
6. patch the snapshot fstab and GRUB cmdline when it is a frozen btrfs
   generation;
7. re-anchor the `/etc` hash to the snapshot;
8. update `current`;
9. synchronize boot entries.

`xgen rollback` creates a safety generation first, pins the target, updates
`current`, synchronizes boot entries and writes or clears `pending`.

## Compatibility choices

- Archive creation shells out to GNU tar so bundle listings keep the `./`
  prefix used by the Bash engine.
- Archive extraction is performed by the Rust `tar` crate with explicit path
  and symlink-target validation before unpacking.
- JSON is written by serde; consumers that parse fields are unaffected by
  pretty-print differences.
- The strict generation-id rule (`^[0-9]{4,}$`) is applied to imported bundles
  and every command argument.
