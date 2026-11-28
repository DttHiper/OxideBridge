#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
APP_PATH="$ROOT_DIR/OxideBridge.app"
DMG_PATH="$ROOT_DIR/OxideBridge.dmg"
STAGE_DIR="$(mktemp -d /tmp/oxidebridge_dmg_stage.XXXXXX)"

cleanup() {
    rm -rf "$STAGE_DIR"
}
trap cleanup EXIT

cd "$ROOT_DIR"

echo "==> 1/3 Building OxideBridge.app..."
bash "$ROOT_DIR/desktop/macos/build_app.sh"

echo "==> 2/3 Preparing DMG staging directory..."
cp -R "$APP_PATH" "$STAGE_DIR/OxideBridge.app"
ln -s /Applications "$STAGE_DIR/Applications"

echo "==> 3/3 Creating compressed OxideBridge.dmg..."
rm -f "$DMG_PATH"
hdiutil create \
    -volname "OxideBridge" \
    -srcfolder "$STAGE_DIR" \
    -ov \
    -format UDZO \
    "$DMG_PATH"

echo ""
echo "Successfully created macOS installer DMG: $DMG_PATH"
