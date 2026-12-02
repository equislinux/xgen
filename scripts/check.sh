#!/usr/bin/env bash
# Run the local quality gate with all caches and temporary files inside xgen/.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
export CARGO_HOME="$ROOT/.cargo"
export TMPDIR="$ROOT/.tmp"
mkdir -p "$CARGO_HOME" "$TMPDIR"

cd "$ROOT"
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
