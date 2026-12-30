#!/usr/bin/env bash
set -euo pipefail

REPO_OWNER="VipulSharma143"
REPO_NAME="FunTime"
VERSION=""
TAG=""
ASSETS_DIR=""
OUT_DIR=""

while [[ $# -gt 0 ]]; do
  case "$1" in
    --version) VERSION="${2:-}"; shift 2 ;;
    --tag) TAG="${2:-}"; shift 2 ;;
    --assets-dir) ASSETS_DIR="${2:-}"; shift 2 ;;
    --out-dir) OUT_DIR="${2:-}"; shift 2 ;;
    *) echo "Unknown arg: $1" >&2; exit 2 ;;
  esac
done

[[ -n "$VERSION" && -n "$ASSETS_DIR" && -d "$ASSETS_DIR" ]] || {
  echo "Usage: gen-release-manifest.sh --version <X.Y.Z> [--tag vX.Y.Z] --assets-dir <dir> [--out-dir <dir>]" >&2
  exit 2
}

VERSION="${VERSION#v}"
VERSION="${VERSION#V}"
[[ -n "$TAG" ]] || TAG="v${VERSION}"
[[ -n "$OUT_DIR" ]] || OUT_DIR="$ASSETS_DIR"
mkdir -p "$OUT_DIR"

REL_DATE="$(date -u +%Y-%m-%d)"
SUMS_FILE="$OUT_DIR/SHA256SUMS"
MANIFEST_FILE="$OUT_DIR/manifest.json"
: > "$SUMS_FILE"

hash_file() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | awk '{print tolower($1)}'
  elif command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$1" | awk '{print tolower($1)}'
  else
    openssl dgst -sha256 "$1" | awk '{print tolower($NF)}'
  fi
}

describe_asset() {
  case "$1" in
    Funtime-Windows-x64-Setup.exe)
      echo "windows|x64|installer-exe|Windows 10 (64-bit)|None (self-contained)" ;;
    Funtime-Windows-x64-Portable.zip)
      echo "windows|x64|portable-zip|Windows 10 (64-bit)|None (self-contained)" ;;
    Funtime-macOS-AppleSilicon.dmg)
      echo "macos|arm64|dmg|macOS 11.0 Big Sur|None" ;;
    Funtime-macOS-AppleSilicon-Portable.tar.gz)
      echo "macos|arm64|portable-tar-gz|macOS 11.0 Big Sur|None" ;;
    Funtime-macOS-Intel.dmg)
      echo "macos|x64|dmg|macOS 11.0 Big Sur|None" ;;
    Funtime-macOS-Intel-Portable.tar.gz)
      echo "macos|x64|portable-tar-gz|macOS 11.0 Big Sur|None" ;;
    Funtime-Linux-x64.AppImage)
      echo "linux|x64|appimage|Ubuntu 22.04+ (GLIBC 2.35+)|libasound2, libx11, libgl1" ;;
    Funtime-Linux-x64.deb)
      echo "linux|x64|deb|Ubuntu 22.04+ / Debian 12+|libc6, libasound2|libasound2t64, libx11-6, libxi6, libxcursor1, libgl1" ;;
    Funtime-Linux-x64-Portable.tar.gz)
      echo "linux|x64|portable-tar-gz|Ubuntu 22.04+ (GLIBC 2.35+)|libasound2, libx11, libxi6, libxcursor1, libgl1" ;;
    Funtime-Android.apk)
      echo "android|universal|apk|Android 7.0 (API 24)|Release-signed APK" ;;
    Funtime-Android-debug.apk)
      echo "android|universal|apk-debug|Android 7.0 (API 24)|Debug-signed installable APK" ;;
    Funtime-Web-WASM.zip)
      echo "web|wasm32|web-zip|Modern WebAssembly browser|None (static web server)" ;;
    *)
      return 1 ;;
  esac
}

{
  echo "{"
  echo "  \"product\": \"Funtime\","
  echo "  \"version\": \"${VERSION}\","
  echo "  \"tag\": \"${TAG}\","
  echo "  \"release_date\": \"${REL_DATE}\","
  echo "  \"assets\": ["
} > "$MANIFEST_FILE"

FIRST=1
while IFS= read -r filepath; do
  fname="$(basename "$filepath")"
  [[ "$fname" == "SHA256SUMS" || "$fname" == "manifest.json" ]] && continue
  meta="$(describe_asset "$fname" || true)"
  [[ -z "$meta" ]] && continue

  IFS='|' read -r A_OS A_ARCH A_FMT A_MIN A_DEPS <<< "$meta"
  SHA="$(hash_file "$filepath")"
  printf '%s  %s\n' "$SHA" "$fname" >> "$SUMS_FILE"

  URL="https://github.com/${REPO_OWNER}/${REPO_NAME}/releases/download/${TAG}/${fname}"
  if [[ "$FIRST" -eq 0 ]]; then
    echo "    ," >> "$MANIFEST_FILE"
  fi
  FIRST=0
  cat >> "$MANIFEST_FILE" <<EOF
    {
      "os": "${A_OS}",
      "arch": "${A_ARCH}",
      "format": "${A_FMT}",
      "filename": "${fname}",
      "url": "${URL}",
      "sha256": "${SHA}",
      "min_os": "${A_MIN}",
      "dependencies": "${A_DEPS}"
    }
EOF
done < <(find "$ASSETS_DIR" -maxdepth 1 -type f | sort)

{
  echo "  ]"
  echo "}"
} >> "$MANIFEST_FILE"

echo "Generated $SUMS_FILE and $MANIFEST_FILE"
