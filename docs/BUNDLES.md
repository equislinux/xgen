# Bundles

A bundle is a portable copy of one generation. Metadata is always included;
snapshot data is optional. Bundles are readable by both `xgen` and the Bash
engine.

## Contents

```
BUNDLE.txt            schema=1, id, hostname, created, exported, root_subvol, with_data
manifest.json         generation manifest (schema 2)
packages.tsv          captures
services.txt
migrations.txt
boot/                 archived kernels
snapshot.uuid         when present
BUNDLE.sha256         sha256 of every regular file, GNU sha256sum format
snapshot/             dir-backend data payload (optional)
snapshot.btrfs        btrfs send stream (optional)
```

`pinned` is removed from exports. `BUNDLE.sha256` is generated after
`BUNDLE.txt` and before archiving. File modes are `0600`.

## Export

```bash
xgen export <id> [--out FILE] [--with-data] [--sign]
                  [--encrypt | --encrypt-to KEY]...
```

- Default output name: `x-gen-<id>-<YYYYMMDD>.tar.zst` when zstd is available,
  otherwise `.tar.gz`.
- An explicit `.tar.gz`/other path forces gzip; `.tar.zst`/`.tar.zst.gpg`
  enables zstd when available.
- `--with-data` adds `snapshot/` on the dir backend and a `btrfs send` stream on
  btrfs (root required).
- `--sign` with no encryption creates `<bundle>.sig` using `X_GEN_SIGN_KEY`.
- `--encrypt` is symmetric AES256; `--encrypt-to KEY` is recipient encryption
  (repeatable, mutually exclusive with `--encrypt`). Combining with `--sign`
  embeds the signature (sign-then-encrypt).
- Archive creation uses GNU tar so listings keep the `./` prefix used by the
  Bash engine; compression uses Rust zstd/gzip writers.

## Import

```bash
xgen import <file> [--force] [--allow-metadata-only]
```

Order of operations:

1. Accept a regular file; check state readability.
2. Detect an OpenPGP stream by its first byte and decrypt if needed.
3. Detect zstd/gzip/plain tar by magic bytes.
4. Extract into a private temp directory, rejecting absolute paths, `..`
   components and unsafe symlink targets.
5. Verify `BUNDLE.sha256`; abort on mismatch. Missing checksum warns.
6. Verify `<file>.sig` when present; missing signature warns unless encrypted.
7. Read and validate the manifest id and every path derived from it.
8. Apply snapshot data first (btrfs receive or directory copy); data failure
   aborts before metadata lands unless `--allow-metadata-only`.
9. Replace the metadata directory (duplicates fail unless `--force`).
10. Report success; the generation is **not** selected automatically.

On btrfs, `btrfs receive` creates `.export-<id>`; it is forked into a writable
`<snapshots>/<id>` and the received read-only subvolume is deleted. The data
payload is not duplicated into the metadata directory.

## Encryption details

- OpenPGP detection is independent of the filename extension.
- `X_GEN_PASSPHRASE` (or `--passphrase`) is written to a `0600` temporary file
  and passed as `--passphrase-file`; it is never placed in argv.
- Without a passphrase, GPG uses its normal agent/pinentry.
- Detached signatures and imports use `gpg --batch --verify`.
- Recipient encryption uses `--trust-model always` exactly like the Bash
  engine; the local keyring remains the policy source.

## Examples

```bash
sudo xgen export 0002 --with-data
sudo xgen export 0002 --out /root/gen.tar.zst --sign
sudo xgen export 0002 --out /root/gen.tar.zst.gpg --encrypt
sudo xgen export 0002 --out /root/gen.tar.zst.gpg --encrypt-to KEY --sign
sudo xgen import /root/gen.tar.zst
sudo xgen import /root/gen.tar.zst --force
sudo xgen restore /etc/hostname --from 0002
```
