#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
RUST_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
cd "$RUST_ROOT"

TARGET="${1:-aarch64-apple-darwin}"
VERSION="${2:-}"

if [[ -z "$VERSION" ]]; then
  VERSION="$(awk '/^\[workspace\.package\]/{f=1} f && /^version/{gsub(/"/,"",$3); print $3; exit}' Cargo.toml)"
fi
VERSION="${VERSION#v}"
VERSION="${VERSION#V}"

case "$TARGET" in
  aarch64-apple-darwin)
    ARCH_LABEL="AppleSilicon"
    ARCH_SHORT="arm64"
    ;;
  x86_64-apple-darwin)
    ARCH_LABEL="Intel"
    ARCH_SHORT="x64"
    ;;
  *)
    echo "Unsupported macOS target: $TARGET" >&2
    exit 1
    ;;
esac

OUT_DIR="${OUT_DIR:-$RUST_ROOT/dist}"
mkdir -p "$OUT_DIR"

echo "==> Building Funtime v$VERSION for macOS ($TARGET)..."
rustup target add "$TARGET" >/dev/null 2>&1 || true
cargo build --release --target "$TARGET" -p pixel_raid_app -p pixel_raid_launcher

GUI_BIN="$RUST_ROOT/target/$TARGET/release/pixel-raid-app"
CLI_BIN="$RUST_ROOT/target/$TARGET/release/funtime"
if [[ ! -f "$GUI_BIN" || ! -f "$CLI_BIN" ]]; then
  echo "Missing macOS binaries for $TARGET" >&2
  exit 1
fi

STAGE_DIR="$OUT_DIR/macos-$ARCH_SHORT"
rm -rf "$STAGE_DIR"
mkdir -p "$STAGE_DIR"

APP_DIR="$STAGE_DIR/Funtime.app"
mkdir -p "$APP_DIR/Contents/MacOS" "$APP_DIR/Contents/Resources"

cp "$GUI_BIN" "$APP_DIR/Contents/MacOS/Funtime"
cp "$CLI_BIN" "$APP_DIR/Contents/MacOS/funtime"
chmod +x "$APP_DIR/Contents/MacOS/Funtime" "$APP_DIR/Contents/MacOS/funtime"
cp "$RUST_ROOT/packaging/icons/funtime.icns" "$APP_DIR/Contents/Resources/funtime.icns"

if [[ -f "$RUST_ROOT/web/index.html" && -f "$RUST_ROOT/web/pixel_raid_app.wasm" ]]; then
  mkdir -p "$APP_DIR/Contents/Resources/web"
  cp "$RUST_ROOT/web/index.html" "$APP_DIR/Contents/Resources/web/"
  cp "$RUST_ROOT/web/pixel_raid_app.wasm" "$APP_DIR/Contents/Resources/web/"
  [[ -f "$RUST_ROOT/web/mq_js_bundle.js" ]] && cp "$RUST_ROOT/web/mq_js_bundle.js" "$APP_DIR/Contents/Resources/web/"
fi

sed "s/__VERSION__/$VERSION/g" "$RUST_ROOT/packaging/macos/Info.plist.template" > "$APP_DIR/Contents/Info.plist"
if command -v plutil >/dev/null 2>&1; then
  plutil -lint "$APP_DIR/Contents/Info.plist"
fi

# Strip quarantine bits created on build host
if command -v xattr >/dev/null 2>&1; then
  xattr -cr "$APP_DIR" || true
fi

SIGNED="false"
if [[ -n "${MACOS_SIGNING_IDENTITY:-}" ]]; then
  echo "==> Code-signing Funtime.app with Developer ID..."
  codesign --force --deep --options runtime --timestamp --sign "$MACOS_SIGNING_IDENTITY" "$APP_DIR"
  codesign --verify --deep --strict --verbose=2 "$APP_DIR"
  SIGNED="true"
else
  echo "Note: MACOS_SIGNING_IDENTITY not set; building unsigned Funtime.app (ad-hoc / unsigned)."
fi

# Portable archive (Funtime.app + funtime CLI binary)
cp "$CLI_BIN" "$STAGE_DIR/funtime"
chmod +x "$STAGE_DIR/funtime"
PORTABLE_TAR="$OUT_DIR/Funtime-macOS-${ARCH_LABEL}-Portable.tar.gz"
rm -f "$PORTABLE_TAR"
tar -C "$STAGE_DIR" -czf "$PORTABLE_TAR" Funtime.app funtime
echo "Created macOS portable tarball: $PORTABLE_TAR"

# DMG creation
DMG_STAGE="$OUT_DIR/dmg-stage-$ARCH_SHORT"
rm -rf "$DMG_STAGE"
mkdir -p "$DMG_STAGE"
cp -R "$APP_DIR" "$DMG_STAGE/Funtime.app"
ln -s /Applications "$DMG_STAGE/Applications"

DMG_PATH="$OUT_DIR/Funtime-macOS-${ARCH_LABEL}.dmg"
rm -f "$DMG_PATH"
hdiutil create \
  -volname "Funtime" \
  -srcfolder "$DMG_STAGE" \
  -ov \
  -format UDZO \
  "$DMG_PATH"
hdiutil verify "$DMG_PATH"

if [[ "$SIGNED" == "true" ]]; then
  codesign --force --timestamp --sign "$MACOS_SIGNING_IDENTITY" "$DMG_PATH"
  if [[ -n "${APPLE_ID:-}" && -n "${APPLE_APP_PASSWORD:-}" && -n "${APPLE_TEAM_ID:-}" ]]; then
    echo "==> Submitting DMG for Apple notarization..."
    xcrun notarytool submit "$DMG_PATH" \
      --apple-id "$APPLE_ID" \
      --password "$APPLE_APP_PASSWORD" \
      --team-id "$APPLE_TEAM_ID" \
      --wait
    xcrun stapler staple "$DMG_PATH"
    xcrun stapler validate "$DMG_PATH"
  else
    echo "Note: Apple notarization secrets (APPLE_ID/APPLE_APP_PASSWORD/APPLE_TEAM_ID) not set; DMG is signed but not notarized."
  fi
fi

echo "Created macOS DMG: $DMG_PATH"
