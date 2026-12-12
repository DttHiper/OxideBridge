#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
APP_DIR="$ROOT_DIR/OxideBridge.app"
CONTENTS_DIR="$APP_DIR/Contents"
MACOS_DIR="$CONTENTS_DIR/MacOS"
RESOURCES_DIR="$CONTENTS_DIR/Resources"

cd "$ROOT_DIR"

echo "==> 1/5 Building Rust staticlib (liboxide_bridge.a)..."
export MACOSX_DEPLOYMENT_TARGET=12.0
for target in aarch64-apple-darwin x86_64-apple-darwin; do
    cargo build --release --lib --target "$target"
done
lipo -create target/{aarch64,x86_64}-apple-darwin/release/liboxide_bridge.a \
    -output target/liboxide_bridge_universal.a

echo "==> 2/5 Creating OxideBridge.app bundle structure..."
rm -rf "$APP_DIR"
mkdir -p "$MACOS_DIR" "$RESOURCES_DIR"

cat > "$CONTENTS_DIR/Info.plist" << 'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key>
    <string>OxideBridge</string>
    <key>CFBundleDisplayName</key>
    <string>OxideBridge</string>
    <key>CFBundleIdentifier</key>
    <string>com.oxidebridge.studio</string>
    <key>CFBundleVersion</key>
    <string>1.6.1</string>
    <key>CFBundleShortVersionString</key>
    <string>1.6.1</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleExecutable</key>
    <string>OxideBridge</string>
    <key>CFBundleIconFile</key>
    <string>AppIcon</string>
    <key>NSHighResolutionCapable</key>
    <true/>
    <key>LSMinimumSystemVersion</key>
    <string>12.0</string>
    <key>NSAppTransportSecurity</key>
    <dict>
        <key>NSAllowsLocalNetworking</key>
        <true/>
    </dict>
</dict>
</plist>
PLIST

echo "==> 3/5 Bundling curated example projects..."
mkdir -p "$RESOURCES_DIR/examples"
for ex_dir in cpp_to_rust rust_to_cpp v1_3_features v1_4_features cpp_multifile_project rust_multifile_project; do
    if [ -d "$ROOT_DIR/examples/$ex_dir" ]; then
        cp -R "$ROOT_DIR/examples/$ex_dir" "$RESOURCES_DIR/examples/$ex_dir"
    fi
done

echo "==> 4/5 Generating AppIcon.icns..."
CLANG_MODULE_CACHE_PATH=/tmp/oxide_clang_cache swift -module-cache-path /tmp/oxide_swift_cache "$ROOT_DIR/desktop/macos/make_icon.swift" "$RESOURCES_DIR/AppIcon.icns"

echo "==> 5/5 Compiling & linking native macOS app..."
clang -arch arm64 -arch x86_64 -fobjc-arc -O2 -Wall \
    "$ROOT_DIR/desktop/macos/main.m" \
    "$ROOT_DIR/target/liboxide_bridge_universal.a" \
    -framework Cocoa \
    -framework WebKit \
    -framework Security \
    -liconv -lpthread -ldl -lm \
    -o "$MACOS_DIR/OxideBridge"

architectures="$(lipo -archs "$MACOS_DIR/OxideBridge")"
for arch in arm64 x86_64; do
    if [[ " $architectures " != *" $arch "* ]]; then
        echo "Missing macOS architecture: $arch" >&2
        exit 1
    fi
done
codesign --force --deep --sign - "$APP_DIR"

echo ""
echo "Successfully built standalone macOS app: $APP_DIR"
