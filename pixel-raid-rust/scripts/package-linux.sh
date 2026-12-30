#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
RUST_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
cd "$RUST_ROOT"

VERSION="${1:-}"
if [[ -z "$VERSION" ]]; then
  VERSION="$(awk '/^\[workspace\.package\]/{f=1} f && /^version/{gsub(/"/,"",$3); print $3; exit}' Cargo.toml)"
fi
VERSION="${VERSION#v}"
VERSION="${VERSION#V}"

ARCH="$(uname -m)"
if [[ "$ARCH" != "x86_64" ]]; then
  echo "Linux packaging currently targets x86_64 (detected $ARCH)." >&2
  exit 1
fi

OUT_DIR="${OUT_DIR:-$RUST_ROOT/dist}"
mkdir -p "$OUT_DIR"

echo "==> Building Funtime v$VERSION for Linux x64..."
cargo build --release -p pixel_raid_app -p pixel_raid_launcher

GUI_BIN="$RUST_ROOT/target/release/pixel-raid-app"
CLI_BIN="$RUST_ROOT/target/release/funtime"
if [[ ! -f "$GUI_BIN" || ! -f "$CLI_BIN" ]]; then
  echo "Missing Linux release binaries" >&2
  exit 1
fi

echo "==> Inspecting dynamic library links (funtime-gui):"
ldd "$GUI_BIN" || true

# 1. Portable tar.gz
PORTABLE_STAGE="$OUT_DIR/linux-portable"
rm -rf "$PORTABLE_STAGE"
mkdir -p "$PORTABLE_STAGE"
cp "$GUI_BIN" "$PORTABLE_STAGE/funtime-gui"
cp "$CLI_BIN" "$PORTABLE_STAGE/funtime"
chmod 755 "$PORTABLE_STAGE/funtime-gui" "$PORTABLE_STAGE/funtime"
cp "$RUST_ROOT/packaging/icons/funtime-256.png" "$PORTABLE_STAGE/funtime.png"
cp "$RUST_ROOT/packaging/linux/funtime.desktop" "$PORTABLE_STAGE/funtime.desktop"
if [[ -f "$RUST_ROOT/web/index.html" && -f "$RUST_ROOT/web/pixel_raid_app.wasm" ]]; then
  mkdir -p "$PORTABLE_STAGE/web"
  cp "$RUST_ROOT/web/index.html" "$RUST_ROOT/web/pixel_raid_app.wasm" "$PORTABLE_STAGE/web/"
  [[ -f "$RUST_ROOT/web/mq_js_bundle.js" ]] && cp "$RUST_ROOT/web/mq_js_bundle.js" "$PORTABLE_STAGE/web/"
fi
PORTABLE_TAR="$OUT_DIR/Funtime-Linux-x64-Portable.tar.gz"
rm -f "$PORTABLE_TAR"
tar -C "$PORTABLE_STAGE" -czf "$PORTABLE_TAR" .
echo "Created Linux portable tarball: $PORTABLE_TAR"

# 2. Debian (.deb) package
if command -v dpkg-deb >/dev/null 2>&1; then
  DEB_ROOT="$OUT_DIR/deb-pkg"
  rm -rf "$DEB_ROOT"
  mkdir -p \
    "$DEB_ROOT/DEBIAN" \
    "$DEB_ROOT/usr/bin" \
    "$DEB_ROOT/usr/lib/funtime" \
    "$DEB_ROOT/usr/share/applications" \
    "$DEB_ROOT/usr/share/funtime"

  cp "$CLI_BIN" "$DEB_ROOT/usr/bin/funtime"
  cp "$GUI_BIN" "$DEB_ROOT/usr/lib/funtime/funtime-gui"
  chmod 755 "$DEB_ROOT/usr/bin/funtime" "$DEB_ROOT/usr/lib/funtime/funtime-gui"

  sed 's|^Exec=.*|Exec=/usr/lib/funtime/funtime-gui|' \
    "$RUST_ROOT/packaging/linux/funtime.desktop" \
    > "$DEB_ROOT/usr/share/applications/funtime.desktop"

  if [[ -d "$PORTABLE_STAGE/web" ]]; then
    cp -R "$PORTABLE_STAGE/web" "$DEB_ROOT/usr/share/funtime/web"
  fi

  for sz in 16 32 48 64 128 256 512; do
    ICON_DIR="$DEB_ROOT/usr/share/icons/hicolor/${sz}x${sz}/apps"
    mkdir -p "$ICON_DIR"
    cp "$RUST_ROOT/packaging/icons/funtime-${sz}.png" "$ICON_DIR/funtime.png"
  done

  INSTALLED_KB="$(du -sk "$DEB_ROOT" | awk '{print $1}')"
  cat > "$DEB_ROOT/DEBIAN/control" <<EOF
Package: funtime
Version: ${VERSION}
Section: games
Priority: optional
Architecture: amd64
Installed-Size: ${INSTALLED_KB}
Maintainer: Funtime <noreply@github.com>
Depends: libc6, libasound2 (>= 1.0.16) | libasound2t64, libx11-6, libxi6, libxcursor1, libgl1
Homepage: https://github.com/VipulSharma143/FunTime
Description: Funtime retro multi-game emulator
 Funtime is a self-contained retro arcade multi-game console emulator
 written in Rust with native GUI, 24-bit terminal TUI, and WebAssembly support.
EOF

  cat > "$DEB_ROOT/DEBIAN/postinst" <<'EOF'
#!/usr/bin/env bash
set -e
if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database -q /usr/share/applications || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
  gtk-update-icon-cache -q -t -f /usr/share/icons/hicolor || true
fi
EOF
  chmod 755 "$DEB_ROOT/DEBIAN/postinst"

  DEB_PATH="$OUT_DIR/Funtime-Linux-x64.deb"
  rm -f "$DEB_PATH"
  dpkg-deb --root-owner-group --build "$DEB_ROOT" "$DEB_PATH"
  dpkg-deb --info "$DEB_PATH"
  echo "Created Debian package: $DEB_PATH"
fi

# 3. AppImage
APPDIR="$OUT_DIR/Funtime.AppDir"
rm -rf "$APPDIR"
mkdir -p \
  "$APPDIR/usr/bin" \
  "$APPDIR/usr/share/applications" \
  "$APPDIR/usr/share/icons/hicolor/256x256/apps" \
  "$APPDIR/usr/share/funtime"

cp "$GUI_BIN" "$APPDIR/usr/bin/funtime-gui"
cp "$CLI_BIN" "$APPDIR/usr/bin/funtime"
chmod 755 "$APPDIR/usr/bin/funtime-gui" "$APPDIR/usr/bin/funtime"
cp "$RUST_ROOT/packaging/linux/funtime.desktop" "$APPDIR/funtime.desktop"
cp "$RUST_ROOT/packaging/linux/funtime.desktop" "$APPDIR/usr/share/applications/funtime.desktop"
cp "$RUST_ROOT/packaging/icons/funtime-256.png" "$APPDIR/funtime.png"
cp "$RUST_ROOT/packaging/icons/funtime-256.png" "$APPDIR/.DirIcon"
cp "$RUST_ROOT/packaging/icons/funtime-256.png" "$APPDIR/usr/share/icons/hicolor/256x256/apps/funtime.png"

if [[ -d "$PORTABLE_STAGE/web" ]]; then
  cp -R "$PORTABLE_STAGE/web" "$APPDIR/usr/share/funtime/web"
fi

cat > "$APPDIR/AppRun" <<'EOF'
#!/usr/bin/env bash
HERE="$(dirname "$(readlink -f "${0}")")"
if [[ $# -gt 0 ]]; then
  exec "${HERE}/usr/bin/funtime" "$@"
else
  exec "${HERE}/usr/bin/funtime-gui"
fi
EOF
chmod 755 "$APPDIR/AppRun"

if command -v desktop-file-validate >/dev/null 2>&1; then
  desktop-file-validate "$APPDIR/funtime.desktop"
fi

APPIMAGETOOL="${APPIMAGETOOL_BIN:-$(command -v appimagetool || true)}"
if [[ -z "$APPIMAGETOOL" ]]; then
  APPIMAGETOOL="/tmp/appimagetool-x86_64.AppImage"
  if [[ ! -x "$APPIMAGETOOL" ]]; then
    echo "==> Downloading appimagetool..."
    curl -fsSL "https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage" -o "$APPIMAGETOOL"
    chmod +x "$APPIMAGETOOL"
  fi
fi

APPIMAGE_PATH="$OUT_DIR/Funtime-Linux-x64.AppImage"
rm -f "$APPIMAGE_PATH"
ARCH=x86_64 APPIMAGE_EXTRACT_AND_RUN=1 "$APPIMAGETOOL" "$APPDIR" "$APPIMAGE_PATH"
chmod +x "$APPIMAGE_PATH"
echo "Created Linux AppImage: $APPIMAGE_PATH"
