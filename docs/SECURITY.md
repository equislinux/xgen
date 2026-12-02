# Security model

## Threat model

| Input | Trust |
|---|---|
| Generation ids from CLI, current/pending files, imports | Untrusted strings; parsed into `GenerationId` before path joins. |
| Bundle manifests, archive entries, symlink targets | Untrusted; validated before state changes. |
| `system.toml` | Trusted local configuration, but values are still validated (hostname, timezone, locale, package names). |
| Snapshot paths and package file lists | Untrusted relative paths; `..` and absolute escapes are rejected or skipped. |
| GPG keyring | The system policy (pacman keyring / user keyring); `xgen` does not implement a second trust store. |
| External tools (`btrfs`, `mount`, `tar`, `gpg`, package managers) | Trusted executables invoked with argument vectors, never a shell. |

## Controls

- **Typed ids**: decimal, at least four digits, fits `u128`; path construction
  uses only the validated value.
- **Safe relative paths**: empty paths, absolute paths and parent components
  are rejected for restore and package file lists.
- **Archive validation**: absolute paths, `..` components and unsafe symlink
  targets are rejected before `unpack_in`; path traversal regressions have
  dedicated tests.
- **Bundle integrity**: `BUNDLE.sha256` covers every regular file; a mismatch
  aborts before state mutation. Detached signatures are verified when present.
- **Encryption**: OpenPGP streams are detected by magic; passphrases go through
  a `0600` file, never argv; decrypted payloads live in a private temp dir and
  are removed after extraction.
- **Path traversal in ids**: the import no longer applies a manifest id before
  validation; this is regression-tested for `<snapshots>` and generation
  metadata.
- **Atomic state writes**: `current`, `pending`, manifests and checksum files
  are written through a temp file in the same directory and renamed.
- **Advisory lock**: mutating CLI commands lock `<state>/.lock` to avoid
  concurrent engine runs.
- **Root-only state**: `/var/lib/x` and `/.snapshots` remain `0700`; read
  commands produce a clear “re-run with sudo” error.
- **No unsafe**: `unsafe_code = "forbid"`.
- **Backups before overwrite**: restores move differing files to
  `.bak.<timestamp>` instead of clobbering them silently.

## Residual risks

- Root is required for btrfs snapshot/send/receive and mounts; a compromised
  root can always modify state.
- The bundle signature is optional, matching the old behavior. Unsigned
  bundles produce a warning; operators should require signatures for
  untrusted transfer channels.
- `system.toml` apply executes package manager and service operations as root;
  the file is trusted local input.
- GPG key trust is delegated to the system keyring and `--trust-model always`
  for recipient encryption, matching the Bash engine.
- btrfs behaviors are validated by a root-gated loop test; CI should run it on
  a disposable VM.

## Reporting

Treat path traversal, bundle parsing, signature verification, privilege
escalation or state corruption issues as security-relevant. Include the exact
command, state layout, bundle and expected/actual behavior.
