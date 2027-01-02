#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
RUST_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
REPO_ROOT="$(cd "$RUST_ROOT/.." && pwd)"

CHANGELOG="$REPO_ROOT/CHANGELOG.md"
CARGO_TOML="$RUST_ROOT/Cargo.toml"
CARGO_LOCK="$RUST_ROOT/Cargo.lock"
GRADLE_FILE="$RUST_ROOT/android/app/build.gradle"

if [[ ! -f "$CHANGELOG" ]]; then
  echo "CHANGELOG.md not found at $CHANGELOG" >&2
  exit 1
fi

BUMP="${1:-}"
NOTES="${2:-Gameplay improvements and fixes.}"

if [[ -n "$BUMP" ]]; then
  CLEAN_VER="${BUMP#v}"
  CLEAN_VER="${CLEAN_VER#V}"
  if [[ ! "$CLEAN_VER" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
    echo "Version must be semantic X.Y.Z (e.g. 0.0.2). Got: $BUMP" >&2
    exit 1
  fi
  if ! grep -qE "^##[[:space:]]+\[$CLEAN_VER\]" "$CHANGELOG"; then
    TODAY="$(date +%Y-%m-%d)"
    TMP_FILE="$(mktemp)"
    awk -v ver="$CLEAN_VER" -v dt="$TODAY" -v notes="$NOTES" '
      !inserted && /^##[[:space:]]+\[/ {
        print "## [" ver "] - " dt
        print "### Changed"
        print "- " notes
        print ""
        inserted=1
      }
      { print }
      END {
        if (!inserted) {
          print ""
          print "## [" ver "] - " dt
          print "### Changed"
          print "- " notes
        }
      }
    ' "$CHANGELOG" > "$TMP_FILE"
    mv "$TMP_FILE" "$CHANGELOG"
    echo "Added v$CLEAN_VER ($TODAY) to CHANGELOG.md"
  fi
fi

VER="$(grep -m1 -oE '^##[[:space:]]+\[?v?[0-9]+\.[0-9]+\.[0-9]+\]?' "$CHANGELOG" | grep -oE '[0-9]+\.[0-9]+\.[0-9]+')"
if [[ -z "$VER" ]]; then
  echo "Could not find a version heading in CHANGELOG.md" >&2
  exit 1
fi

IFS='.' read -r MAJOR MINOR PATCH <<< "$VER"
VER_CODE=$((10#$MAJOR * 10000 + 10#$MINOR * 100 + 10#$PATCH))
if (( VER_CODE < 1 )); then VER_CODE=1; fi

# 1. Sync Cargo.toml workspace version
TMP_CARGO="$(mktemp)"
awk -v ver="$VER" '
  /^\[workspace\.package\]/ { in_wp=1 }
  in_wp && /^version[[:space:]]*=/ {
    sub(/"[^"]+"/, "\"" ver "\"")
    in_wp=0
  }
  { print }
' "$CARGO_TOML" > "$TMP_CARGO"
mv "$TMP_CARGO" "$CARGO_TOML"

# 2. Sync android/app/build.gradle versionCode & versionName
TMP_GRADLE="$(mktemp)"
sed -E \
  -e "s/^([[:space:]]*versionCode[[:space:]]+)[0-9]+/\1$VER_CODE/" \
  -e "s/^([[:space:]]*versionName[[:space:]]+\")[^\"]+(\")/\1$VER\2/" \
  "$GRADLE_FILE" > "$TMP_GRADLE"
mv "$TMP_GRADLE" "$GRADLE_FILE"

# 3. Sync workspace packages inside Cargo.lock cleanly
if [[ -f "$CARGO_LOCK" ]]; then
  TMP_LOCK="$(mktemp)"
  awk -v ver="$VER" '
    /^name = "(funtime_utilities|funtime_common|funtime_networking|sector_raid|astro_viper|funtime_core|pixel_raid_app|pixel_raid_tui|pixel_raid_launcher)"$/ { upd=1 }
    upd && /^version = / {
      sub(/"[^"]+"/, "\"" ver "\"")
      upd=0
    }
    { print }
  ' "$CARGO_LOCK" > "$TMP_LOCK"
  mv "$TMP_LOCK" "$CARGO_LOCK"
fi

# 4. Sync version hints in RELEASE.md and scripts/install.sh
if [[ -f "$REPO_ROOT/RELEASE.md" ]]; then
  TMP_REL="$(mktemp)"
  sed -E "s/(sync-version\.(ps1|sh)[[:space:]]+)[0-9]+\.[0-9]+\.[0-9]+/\1$VER/g" "$REPO_ROOT/RELEASE.md" > "$TMP_REL"
  mv "$TMP_REL" "$REPO_ROOT/RELEASE.md"
fi

if [[ -f "$REPO_ROOT/scripts/install.sh" ]]; then
  TMP_ISH="$(mktemp)"
  sed -E "s/(\[--version v)[0-9]+\.[0-9]+\.[0-9]+(\])/\1$VER\2/g" "$REPO_ROOT/scripts/install.sh" > "$TMP_ISH"
  mv "$TMP_ISH" "$REPO_ROOT/scripts/install.sh"
fi

echo "Synced Funtime version v$VER (Android versionCode=$VER_CODE) across Cargo.toml, Cargo.lock, android/app/build.gradle, RELEASE.md, and scripts/install.sh"
