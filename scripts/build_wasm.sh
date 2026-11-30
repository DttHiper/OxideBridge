#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TARGET="wasm32-unknown-unknown"

cd "$ROOT_DIR"

if ! rustup target list --installed | grep -q "^${TARGET}$"; then
    echo "Installing Rust target ${TARGET}..."
    rustup target add "$TARGET"
fi

echo "==> Building OxideBridge WebAssembly module (${TARGET})..."
cargo build --release --target "$TARGET" --lib

WASM_SRC="$ROOT_DIR/target/${TARGET}/release/oxide_bridge.wasm"
WASM_DST="$ROOT_DIR/playground/oxide_bridge.wasm"

mkdir -p "$ROOT_DIR/playground"
cp "$WASM_SRC" "$WASM_DST"

if command -v wasm-opt >/dev/null 2>&1; then
    echo "==> Optimizing WASM with wasm-opt..."
    wasm-opt -Oz "$WASM_DST" -o "$WASM_DST"
fi

echo "WASM module ready at $WASM_DST ($(wc -c < "$WASM_DST" | tr -d ' ') bytes)"
