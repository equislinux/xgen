# Home generations

System generations cover the root tree; `/home` intentionally stays out of
them. Home generations version dotfiles with plain file copies: no root, no
btrfs, WSL-friendly.

## Store

```
<home-state>/current
<home-state>/<id>/manifest.json
<home-state>/<id>/files/
<home-state>/<id>/files.sha256
<home-state>/<id>/pinned
```

`<home-state>` defaults to `$XDG_DATA_HOME/x/home-gens` or
`$HOME/.local/share/x/home-gens`. The manifest is schema 1.

## Configuration

| Input | Flag | Default |
|---|---|---|
| `X_HGEN_HOME` | `--home` | `$HOME` |
| `X_HGEN_STATE` | `--home-state` | `$XDG_DATA_HOME/x/home-gens` |
| `X_HGEN_INCLUDE` | `--include` | `.bashrc .bash_profile .profile .zshrc .zshenv .gitconfig .config` |
| `X_HGEN_EXCLUDE` | `--exclude` | `Cache CachedData GPUCache logs` |
| `X_HGEN_KEEP` | `--home-keep` | `10` |
| `X_HGEN_SKIP` | `--home-skip` | off |

Include and exclude values are space-separated. Exclude matches any path
component anywhere in the tree.

## Operations

| Command | Behavior |
|---|---|
| `xgen home new [--label L]` | Copies the include roots, writes the listing, manifest and `current`; prints the id. |
| `xgen home list` | List with `*` marker for the current generation. |
| `xgen home status [--json]` | Current id, created, label, path count and drift. |
| `xgen home diff <a> <b>` | Per-file added/removed/changed lines. |
| `xgen home restore <path> [--from ID] [--dest PATH]` | Restores a file or tree; differing destinations are moved to `.bak.<ts>`. |
| `xgen home prune [--dry-run]` | Removes generations outside the newest `--home-keep`; current and pinned stay. |
| `xgen home auto [--label L]` | Provisioning hook entry point; honors `--home-skip`. |

Paths are relative to the home, or absolute only when under the home. `..`
components are rejected. Restores only create or replace missing/different
paths; they do not delete unrelated files.

Drift is the SHA-256 of the live listing (`rel<TAB>sha256` lines, sorted),
compared with the manifest hash.
