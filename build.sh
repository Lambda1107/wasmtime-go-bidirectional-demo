#!/usr/bin/env bash
# Build the demo: TinyGo guest -> WASM, then the Rust host.
# Run from the project root: ./build.sh
# Run the demo afterwards with: cargo run
set -euo pipefail
cd "$(dirname "$0")"

# TinyGo / Go toolchains (override with env vars if installed elsewhere).
TINYGO_BIN="${TINYGO_BIN:-$HOME/workspace/tools/tinygo/bin}"
GO_BIN="${GO_BIN:-$HOME/workspace/tools/go/bin}"
export PATH="$TINYGO_BIN:$GO_BIN:$PATH"

echo "== guest: tinygo build -target=wasi =="
(cd guest && tinygo build -target=wasi -o demo.wasm .)

echo "== host: cargo build (debug) =="
# Keep parallelism low: wasmtime/cranelift is a heavy build on small machines.
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
export CARGO_INCREMENTAL=0
cargo build

echo "== done =="
echo "Run it with: cargo run"
