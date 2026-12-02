# Contributing to xgen

## Branches and pull requests

- `main` is the canonical integration and release branch. Every accepted change
  eventually lands in `main`.
- `dev` is the active development branch. All contributor pull requests target
  `dev`.
- Start every change from `dev`:

  ```bash
  git checkout dev
  git pull --ff-only origin dev
  git switch -c feat/my-change
  ```

- Open the pull request against `dev`, never directly against `main`.
- Do not commit directly to `main` or `dev`. Maintainers promote validated
  `dev` history into `main`.
- Do not force-push shared branches, rewrite merged history or delete branches
  without maintainer approval.

## Before opening a pull request

```bash
./scripts/check.sh
```

This runs formatting, clippy with `-D warnings` and the full test suite with
workspace-local caches and temporary files.

- Add or update tests for behavior changes.
- Keep tests out of implementation files. Place unit tests in a `tests/`
  subdirectory next to the module (declared with `#[cfg(test)] #[path = ...]`)
  and integration tests in `crates/xgen/tests/` by typology.
- Keep bootloader-specific behavior in its writer module under `boot/`
  (`systemd_boot.rs`, `grub.rs`). New boot typologies add a module and register
  it in `boot/writer.rs`.
- Update `docs/` when the CLI, state format, bundle format or boot layout
  changes.
- Do not commit build artifacts, generated packages, ISO images, bundle files,
  caches or secrets.
- Preserve the compatibility contract: generation ids, state layout, manifest
  schemas, boot entry names and bundle files.

## Commit style

Use conventional commit subjects such as `fix(generations): ...`,
`feat(boot): ...` or `docs: ...`. Keep commits focused and explain the reason
in the body when the change is not obvious.

## License of contributions

By submitting a contribution you agree that it is licensed under the
GPL-3.0-only terms in this repository. Keep the copyright and license notices
intact.

## Security

Do not report vulnerabilities in public issues. Follow [SECURITY.md](SECURITY.md).
