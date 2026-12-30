#!/usr/bin/env bash
set -euo pipefail

REPO_OWNER="VipulSharma143"
REPO_NAME="FunTime"
MANIFEST_URL="https://github.com/${REPO_OWNER}/${REPO_NAME}/releases/latest/download/manifest.json"

NO_LAUNCH="${FUNTIME_NO_LAUNCH:-0}"
FORCE=0
REQUESTED_VERSION=""

while [[ $# -gt 0 ]]; do
  case "$1" in
    --no-launch) NO_LAUNCH=1; shift ;;
    --force|-f) FORCE=1; shift ;;
    --version) REQUESTED_VERSION="${2:-}"; shift 2 ;;
    --help|-h)
      cat <<'EOF'
Funtime One-Command Installer & Launcher

Usage:
  curl -fsSL https://raw.githubusercontent.com/VipulSharma143/FunTime/main/scripts/install.sh | bash
  curl ... | bash -s -- [--no-launch] [--force] [--version v0.0.4]
EOF
      exit 0
      ;;
    *) echo "Unknown option: $1" >&2; exit 2 ;;
  esac
done

die() {
  echo "Error: $*" >&2
  exit 1
}

detect_platform() {
  local raw_os raw_arch
  raw_os="$(uname -s)"
  raw_arch="$(uname -m)"

  case "$raw_os" in
    Linux)
      HOST_OS="linux"
      WANTED_FMT="appimage"
      case "$raw_arch" in
        x86_64|amd64) HOST_ARCH="x64" ;;
        *) die "Unsupported Linux CPU architecture '${raw_arch}'. Funtime currently distributes x86_64 builds." ;;
      esac
      ;;
    Darwin)
      HOST_OS="macos"
      WANTED_FMT="dmg"
      case "$raw_arch" in
        arm64|aarch64) HOST_ARCH="arm64" ;;
        x86_64)
          if [[ "$(sysctl -n sysctl.proc_translated 2>/dev/null || echo 0)" == "1" ]]; then
            HOST_ARCH="arm64"
          else
            HOST_ARCH="x64"
          fi
          ;;
        *) die "Unsupported macOS CPU architecture '${raw_arch}'." ;;
      esac
      ;;
    *)
      die "Unsupported operating system '${raw_os}'. Use install.ps1 on Windows or install.sh on macOS/Linux."
      ;;
  esac
}

download_file() {
  local url="$1"
  local dest="$2"
  local part="${dest}.part"
  rm -f "$part"

  if [[ ! "$url" =~ ^https:// ]]; then
    die "Refusing non-HTTPS URL: $url"
  fi

  if command -v curl >/dev/null 2>&1; then
    curl -fsSL --proto '=https' --tlsv1.2 --retry 2 --retry-delay 1 \
      --connect-timeout 15 --max-time 180 \
      -A "Funtime-Installer/1.0" -o "$part" "$url" || {
      rm -f "$part"
      die "Download failed from $url (check internet connection or whether a release is published)."
    }
  elif command -v wget >/dev/null 2>&1; then
    wget --https-only -q -O "$part" "$url" || {
      rm -f "$part"
      die "Download failed from $url."
    }
  else
    die "Neither 'curl' nor 'wget' is installed. Please install curl and retry."
  fi

  [[ -s "$part" ]] || {
    rm -f "$part"
    die "Downloaded file from $url was empty."
  }
  mv -f "$part" "$dest"
}

compute_sha256() {
  local file="$1"
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$file" | awk '{print tolower($1)}'
  elif command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$file" | awk '{print tolower($1)}'
  elif command -v openssl >/dev/null 2>&1; then
    openssl dgst -sha256 "$file" | awk '{print tolower($NF)}'
  else
    die "No SHA-256 verification tool found (need sha256sum, shasum, or openssl)."
  fi
}

parse_manifest() {
  local manifest_file="$1"
  local wanted_os="$2"
  local wanted_arch="$3"
  local wanted_fmt="$4"

  REL_VERSION="$(awk -F'"' '/"version"[[:space:]]*:/ { print $4; exit }' "$manifest_file")"
  REL_TAG="$(awk -F'"' '/"tag"[[:space:]]*:/ { print $4; exit }' "$manifest_file")"

  local row
  row="$(awk -v wos="$wanted_os" -v warch="$wanted_arch" -v wfmt="$wanted_fmt" '
    BEGIN { in_assets=0; in_obj=0; os=""; arch=""; fmt=""; fn=""; url=""; sha="" }
    /"assets"[[:space:]]*:/ { in_assets=1; next }
    in_assets && /{/ { in_obj=1; os=""; arch=""; fmt=""; fn=""; url=""; sha=""; next }
    in_obj && /"os"[[:space:]]*:/ { gsub(/^.*"os"[[:space:]]*:[[:space:]]*"|".*$/, ""); os=$0; next }
    in_obj && /"arch"[[:space:]]*:/ { gsub(/^.*"arch"[[:space:]]*:[[:space:]]*"|".*$/, ""); arch=$0; next }
    in_obj && /"format"[[:space:]]*:/ { gsub(/^.*"format"[[:space:]]*:[[:space:]]*"|".*$/, ""); fmt=$0; next }
    in_obj && /"filename"[[:space:]]*:/ { gsub(/^.*"filename"[[:space:]]*:[[:space:]]*"|".*$/, ""); fn=$0; next }
    in_obj && /"url"[[:space:]]*:/ { gsub(/^.*"url"[[:space:]]*:[[:space:]]*"|".*$/, ""); url=$0; next }
    in_obj && /"sha256"[[:space:]]*:/ { gsub(/^.*"sha256"[[:space:]]*:[[:space:]]*"|".*$/, ""); sha=$0; next }
    in_obj && /}/ {
      if (os == wos && arch == warch && fmt == wfmt) {
        print fn "|" url "|" tolower(sha)
        exit 0
      }
      in_obj=0
    }
  ' "$manifest_file")"

  if [[ -z "$row" || -z "$REL_VERSION" ]]; then
    die "No compatible ${wanted_fmt} release package found for ${wanted_os}/${wanted_arch}."
  fi

  IFS='|' read -r ASSET_FILENAME ASSET_URL ASSET_SHA256 <<< "$row"

  if [[ ! "$ASSET_URL" =~ ^https://github\.com/${REPO_OWNER}/${REPO_NAME}/releases/download/ ]]; then
    die "Refusing untrusted download URL: $ASSET_URL"
  fi
  if [[ ! "$ASSET_SHA256" =~ ^[0-9a-f]{64}$ ]]; then
    die "Release manifest contained an invalid SHA-256 digest for ${ASSET_FILENAME}."
  fi
}

detect_platform

if [[ -n "$REQUESTED_VERSION" ]]; then
  CLEAN_TAG="v${REQUESTED_VERSION#v}"
  MANIFEST_URL="https://github.com/${REPO_OWNER}/${REPO_NAME}/releases/download/${CLEAN_TAG}/manifest.json"
fi

if [[ "$HOST_OS" == "macos" ]]; then
  BIN_DIR="$HOME/.local/bin"
  APP_SUPPORT="$HOME/Library/Application Support/Funtime"
  APP_DIR="$APP_SUPPORT/app"
  DATA_DIR="$APP_SUPPORT/data"
  CONFIG_DIR="$APP_SUPPORT/config"
  CACHE_DIR="$HOME/Library/Caches/Funtime/downloads"
  TMP_DIR="$HOME/Library/Caches/Funtime/tmp"
  LOG_DIR="$HOME/Library/Logs/Funtime"
  APPS_DIR="$HOME/Applications"
else
  BIN_DIR="${XDG_BIN_HOME:-$HOME/.local/bin}"
  DATA_ROOT="${XDG_DATA_HOME:-$HOME/.local/share}"
  CACHE_ROOT="${XDG_CACHE_HOME:-$HOME/.cache}"
  CONFIG_ROOT="${XDG_CONFIG_HOME:-$HOME/.config}"
  STATE_ROOT="${XDG_STATE_HOME:-$HOME/.local/state}"
  APP_DIR="$DATA_ROOT/funtime/app"
  DATA_DIR="$DATA_ROOT/funtime/data"
  CONFIG_DIR="$CONFIG_ROOT/funtime"
  CACHE_DIR="$CACHE_ROOT/funtime/downloads"
  TMP_DIR="$CACHE_ROOT/funtime/tmp"
  LOG_DIR="$STATE_ROOT/funtime/logs"
  APPS_DIR="$DATA_ROOT/applications"
fi

mkdir -p "$BIN_DIR" "$APP_DIR" "$DATA_DIR" "$CONFIG_DIR" "$CACHE_DIR" "$TMP_DIR" "$LOG_DIR"
INSTALL_STATE="$CONFIG_DIR/install-state.json"

echo "Checking latest Funtime release for ${HOST_OS}/${HOST_ARCH}..."
MANIFEST_FILE="$TMP_DIR/manifest.json"
download_file "$MANIFEST_URL" "$MANIFEST_FILE"
parse_manifest "$MANIFEST_FILE" "$HOST_OS" "$HOST_ARCH" "$WANTED_FMT"
rm -f "$MANIFEST_FILE"

NEED_INSTALL=1
if [[ "$FORCE" -eq 0 && -f "$INSTALL_STATE" ]]; then
  INSTALLED_VER="$(awk -F'"' '/"installed_version"[[:space:]]*:/ { print $4; exit }' "$INSTALL_STATE" 2>/dev/null || true)"
  INSTALLED_SHA="$(awk -F'"' '/"sha256"[[:space:]]*:/ { print tolower($4); exit }' "$INSTALL_STATE" 2>/dev/null || true)"
  if [[ "$INSTALLED_VER" == "$REL_VERSION" && "$INSTALLED_SHA" == "$ASSET_SHA256" && -x "$BIN_DIR/funtime" ]]; then
    if [[ "$HOST_OS" == "macos" && -d "$APPS_DIR/Funtime.app" ]] || [[ "$HOST_OS" == "linux" && -x "$APP_DIR/funtime-gui" ]]; then
      NEED_INSTALL=0
      echo "Funtime v${REL_VERSION} is already installed and verified."
    fi
  fi
fi

if [[ "$NEED_INSTALL" -eq 1 ]]; then
  PKG_PATH="$CACHE_DIR/$ASSET_FILENAME"
  HAVE_VALID_CACHE=0
  if [[ -f "$PKG_PATH" ]]; then
    CACHED_SHA="$(compute_sha256 "$PKG_PATH")"
    if [[ "$CACHED_SHA" == "$ASSET_SHA256" ]]; then
      HAVE_VALID_CACHE=1
      echo "Using verified cached package: $ASSET_FILENAME"
    else
      rm -f "$PKG_PATH"
    fi
  fi

  if [[ "$HAVE_VALID_CACHE" -eq 0 ]]; then
    echo "Downloading Funtime v${REL_VERSION} (${ASSET_FILENAME})..."
    download_file "$ASSET_URL" "$PKG_PATH"
    ACTUAL_SHA="$(compute_sha256 "$PKG_PATH")"
    if [[ "$ACTUAL_SHA" != "$ASSET_SHA256" ]]; then
      rm -f "$PKG_PATH"
      die "SHA-256 verification failed for ${ASSET_FILENAME}! Expected ${ASSET_SHA256}, got ${ACTUAL_SHA}."
    fi
  fi
  echo "Verified SHA-256: $ASSET_SHA256"

  STAGE_DIR="$TMP_DIR/stage"
  rm -rf "$STAGE_DIR"
  mkdir -p "$STAGE_DIR"

  if [[ "$HOST_OS" == "macos" ]]; then
    MNT_DIR="$STAGE_DIR/dmg-mount"
    mkdir -p "$MNT_DIR" "$APPS_DIR"
    hdiutil attach "$PKG_PATH" -nobrowse -readonly -mountpoint "$MNT_DIR" >/dev/null
    trap 'hdiutil detach "$MNT_DIR" -force >/dev/null 2>&1 || true' EXIT
    [[ -d "$MNT_DIR/Funtime.app" ]] || die "DMG did not contain Funtime.app"
    rm -rf "$APPS_DIR/Funtime.app" "$APP_DIR/Funtime.app"
    cp -R "$MNT_DIR/Funtime.app" "$APPS_DIR/Funtime.app"
    cp -R "$MNT_DIR/Funtime.app" "$APP_DIR/Funtime.app"
    if [[ -f "$MNT_DIR/Funtime.app/Contents/MacOS/funtime" ]]; then
      install -m 755 "$MNT_DIR/Funtime.app/Contents/MacOS/funtime" "$BIN_DIR/funtime"
    fi
    hdiutil detach "$MNT_DIR" -force >/dev/null 2>&1 || true
    trap - EXIT
    if command -v xattr >/dev/null 2>&1; then
      xattr -cr "$APPS_DIR/Funtime.app" 2>/dev/null || true
    fi
  else
    STAGED_APPIMG="$STAGE_DIR/Funtime.AppImage"
    cp "$PKG_PATH" "$STAGED_APPIMG"
    chmod 755 "$STAGED_APPIMG"
    (cd "$STAGE_DIR" && "$STAGED_APPIMG" --appimage-extract >/dev/null) || die "Failed extracting AppImage"
    EXT="$STAGE_DIR/squashfs-root"
    [[ -f "$EXT/usr/bin/funtime-gui" && -f "$EXT/usr/bin/funtime" ]] || die "AppImage did not contain Funtime binaries"
    install -m 755 "$EXT/usr/bin/funtime-gui" "$APP_DIR/funtime-gui"
    install -m 755 "$EXT/usr/bin/funtime" "$BIN_DIR/funtime"
    if [[ -d "$EXT/usr/share/funtime/web" ]]; then
      rm -rf "$APP_DIR/web"
      cp -R "$EXT/usr/share/funtime/web" "$APP_DIR/web"
    fi
    if [[ -f "$EXT/usr/share/icons/hicolor/256x256/apps/funtime.png" ]]; then
      ICON_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/icons/hicolor/256x256/apps"
      mkdir -p "$ICON_DIR"
      cp "$EXT/usr/share/icons/hicolor/256x256/apps/funtime.png" "$ICON_DIR/funtime.png"
    fi
    mkdir -p "$APPS_DIR"
    cat > "$APPS_DIR/funtime.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Funtime
GenericName=Retro Arcade Emulator
Comment=Play retro arcade games in Funtime
Exec=$APP_DIR/funtime-gui
Icon=funtime
Terminal=false
Categories=Game;Emulator;ArcadeGame;
StartupWMClass=Funtime
EOF
    chmod 644 "$APPS_DIR/funtime.desktop"
    if command -v update-desktop-database >/dev/null 2>&1; then
      update-desktop-database -q "$APPS_DIR" 2>/dev/null || true
    fi
  fi

  find "$CACHE_DIR" -maxdepth 1 -type f ! -name "$ASSET_FILENAME" -delete 2>/dev/null || true
  rm -rf "$STAGE_DIR"

  cat > "$INSTALL_STATE" <<EOF
{
  "installed_version": "$REL_VERSION",
  "asset_filename": "$ASSET_FILENAME",
  "sha256": "$ASSET_SHA256",
  "os": "$HOST_OS",
  "arch": "$HOST_ARCH",
  "install_method": "$WANTED_FMT"
}
EOF
  printf '[%s] Installed Funtime v%s (%s/%s)\n' "$(date -u +%s)" "$REL_VERSION" "$HOST_OS" "$HOST_ARCH" >> "$LOG_DIR/funtime.log"
  echo "Installed Funtime v${REL_VERSION}!"
fi

if [[ ":$PATH:" != *":$BIN_DIR:"* ]]; then
  echo "Tip: add '$BIN_DIR' to your PATH to run 'funtime' from any terminal session:"
  echo "  export PATH=\"$BIN_DIR:\$PATH\""
fi

if [[ "$NO_LAUNCH" == "1" ]]; then
  exit 0
fi

echo "Launching Funtime..."
if [[ "$HOST_OS" == "macos" ]]; then
  if command -v open >/dev/null 2>&1 && [[ -d "$APPS_DIR/Funtime.app" ]]; then
    open "$APPS_DIR/Funtime.app"
  else
    "$BIN_DIR/funtime" launch
  fi
else
  if [[ -n "${DISPLAY:-}" || -n "${WAYLAND_DISPLAY:-}" ]]; then
    nohup "$APP_DIR/funtime-gui" >/dev/null 2>&1 &
  else
    echo "No graphical display server detected (DISPLAY/WAYLAND_DISPLAY unset)."
    echo "Run '$BIN_DIR/funtime --terminal' to play right inside this terminal!"
  fi
fi
