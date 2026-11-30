#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
WIN_DIR="$ROOT_DIR/desktop/windows"
TARGET="x86_64-pc-windows-gnu"
DIST_NAME="OxideBridge-Windows-x64"
STAGE_DIR="$(mktemp -d /tmp/oxidebridge_win_stage.XXXXXX)"
ZIP_PATH="$ROOT_DIR/${DIST_NAME}.zip"

cleanup() {
    rm -rf "$STAGE_DIR"
}
trap cleanup EXIT

cd "$ROOT_DIR"

echo "==> 1/4 Checking Windows cross-compilation toolchain..."
if ! command -v x86_64-w64-mingw32-gcc >/dev/null 2>&1; then
    echo "Error: x86_64-w64-mingw32-gcc not found. Install via: brew install mingw-w64" >&2
    exit 1
fi
if ! rustup target list --installed | grep -q "^${TARGET}$"; then
    echo "Error: Rust target ${TARGET} not installed. Run: rustup target add ${TARGET}" >&2
    exit 1
fi

if [[ "$(uname -s)" == "Darwin" ]] && [[ ! -f "$WIN_DIR/OxideBridge.ico" ]]; then
    echo "==> 2/4 Generating Windows application icon (OxideBridge.ico)..."
    CLANG_MODULE_CACHE_PATH=/tmp/oxide_clang_cache swift -module-cache-path /tmp/oxide_swift_cache \
        "$WIN_DIR/make_icon_ico.swift" "$WIN_DIR/OxideBridge.ico"
else
    echo "==> 2/4 Using existing Windows icon ($WIN_DIR/OxideBridge.ico)..."
fi

echo "==> 3/4 Cross-compiling Windows x64 binaries (OxideBridge.exe & oxide-bridge.exe)..."
CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc \
    cargo build --release --target "$TARGET" --bin OxideBridge --bin oxide-bridge

echo "==> 4/4 Packaging ${DIST_NAME}.zip..."
PKG_DIR="$STAGE_DIR/$DIST_NAME"
mkdir -p "$PKG_DIR"
cp "$ROOT_DIR/target/$TARGET/release/OxideBridge.exe" "$PKG_DIR/OxideBridge.exe"
cp "$ROOT_DIR/target/$TARGET/release/oxide-bridge.exe" "$PKG_DIR/oxide-bridge.exe"
mkdir -p "$PKG_DIR/examples"
for ex_dir in cpp_to_rust rust_to_cpp cpp_advanced_stdlib rust_advanced_stdlib v1_3_features v1_4_features cpp_multifile_project rust_multifile_project; do
    if [ -d "$ROOT_DIR/examples/$ex_dir" ]; then
        cp -R "$ROOT_DIR/examples/$ex_dir" "$PKG_DIR/examples/$ex_dir"
    fi
done
cp "$ROOT_DIR/README.md" "$PKG_DIR/README.md"

rm -f "$ZIP_PATH"
(cd "$STAGE_DIR" && zip -r -9 "$ZIP_PATH" "$DIST_NAME" >/dev/null)

echo ""
echo "Successfully built Windows x64 release archive: $ZIP_PATH"
