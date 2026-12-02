#!/usr/bin/env bash
# Build the demo: Rust WASM guest (this package's lib target) -> guest/demo.wasm,
# then the Rust host (this package's bin target).
# Run from the project root: ./build.sh
# Run the demo afterwards with: cargo run
set -euo pipefail
cd "$(dirname "$0")"

GUEST_TARGET=wasm32-wasip1
GUEST_LIBDIR="$(rustc --print target-libdir --target "$GUEST_TARGET" 2>/dev/null || true)"

if [ -z "$GUEST_LIBDIR" ] || [ ! -d "$GUEST_LIBDIR" ]; then
    cat >&2 <<EOF
error: Rust std for $GUEST_TARGET is not installed for $(rustc --version).
Install it first, e.g. with rustup:
    rustup target add $GUEST_TARGET
EOF
    exit 1
fi

echo "== guest: cargo build --lib --profile guest --target=$GUEST_TARGET =="
cargo build --lib --profile guest --target "$GUEST_TARGET"
cp "target/$GUEST_TARGET/guest/bidemo.wasm" guest/demo.wasm

echo "== host: cargo build (debug) =="
# Keep parallelism low: wasmtime/cranelift is a heavy build on small machines.
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
export CARGO_INCREMENTAL=0
cargo build

echo "== done =="
echo "Run it with: cargo run"
