#!/usr/bin/env bash
# Run the root-gated btrfs integration test with workspace-local temp files.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
if [[ "$(id -u)" -ne 0 ]]; then
    echo "run as root: sudo $0" >&2
    exit 1
fi

export CARGO_HOME="$ROOT/.cargo"
export TMPDIR="$ROOT/.tmp"
mkdir -p "$CARGO_HOME" "$TMPDIR"

cd "$ROOT"
cargo test --workspace --test btrfs -- --nocapture
