#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")"

export PATH="$HOME/.cargo/bin:$PATH"

echo "Building Rust -> wasm32-unknown-unknown (release)..."
cargo build --target wasm32-unknown-unknown --release

echo "Running wasm-bindgen..."
mkdir -p www/pkg
wasm-bindgen \
  --target web \
  --no-typescript \
  --out-dir www/pkg \
  target/wasm32-unknown-unknown/release/portfolio_wasm.wasm

WASM_SIZE=$(stat -c%s www/pkg/portfolio_wasm_bg.wasm)
echo "Done! Wasm binary size: ${WASM_SIZE} bytes ($(numfmt --to=iec-i --suffix=B "${WASM_SIZE}"))"
