#!/usr/bin/env bash
# Run the complete local test suite with workspace-local caches and temp files.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
export CARGO_HOME="$ROOT/.cargo"
export TMPDIR="$ROOT/.tmp"
mkdir -p "$CARGO_HOME" "$TMPDIR"

cd "$ROOT"
cargo test --workspace "$@"
