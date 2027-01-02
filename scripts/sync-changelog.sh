#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
RUST_ROOT="$REPO_ROOT/Funtime"
CHANGELOG="$REPO_ROOT/CHANGELOG.md"
CARGO_TOML="$RUST_ROOT/Cargo.toml"
CARGO_LOCK="$RUST_ROOT/Cargo.lock"
GRADLE_FILE="$RUST_ROOT/android/app/build.gradle"
RELEASE_MD="$REPO_ROOT/RELEASE.md"
INSTALL_SH="$REPO_ROOT/scripts/install.sh"
SYNC_VERSION_SH="$RUST_ROOT/scripts/sync-version.sh"

HASH_STATE_FILE="$RUST_ROOT/target/.changelog-sync.sha256"

FORCE=0
CHECK_ONLY=0
WATCH=0
INSTALL_HOOK=0
SKIP_TEST=0
SKIP_WASM=0
INCLUDE_CLI=0
STAGE=0

while [[ $# -gt 0 ]]; do
  case "$1" in
    --force|-f) FORCE=1; shift ;;
    --check) CHECK_ONLY=1; shift ;;
    --watch|-w) WATCH=1; shift ;;
    --install-hook) INSTALL_HOOK=1; shift ;;
    --skip-test) SKIP_TEST=1; shift ;;
    --skip-wasm) SKIP_WASM=1; shift ;;
    --include-cli) INCLUDE_CLI=1; shift ;;
    --stage) STAGE=1; shift ;;
    --help|-h)
      cat <<'EOF'
Funtime Automatic Changelog Sync

Usage:
  bash scripts/sync-changelog.sh [options]

Options:
  --check         Exit non-zero if CHANGELOG.md is out of sync with workspace files
  --force, -f     Force full sync & rebuild even if unchanged
  --watch, -w     Watch CHANGELOG.md and sync automatically on save
  --install-hook  Install Git pre-commit hook to auto-sync when CHANGELOG.md changes
  --skip-test     Skip cargo test verification
  --skip-wasm     Skip WebAssembly rebuild
  --include-cli   Also rebuild release 'funtime' launcher binary
  --stage         Stage synced files with 'git add'
EOF
      exit 0
      ;;
    *) echo "Unknown option: $1" >&2; exit 2 ;;
  esac
done

compute_sha256() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | awk '{print $1}'
  elif command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$1" | awk '{print $1}'
  else
    cksum "$1" | awk '{print $1}'
  fi
}

parse_top_version() {
  if [[ ! -f "$CHANGELOG" ]]; then
    echo "CHANGELOG.md not found at $CHANGELOG" >&2
    exit 1
  fi
  TOP_VER="$(grep -m1 -oE '^##[[:space:]]+\[?v?[0-9]+\.[0-9]+\.[0-9]+\]?' "$CHANGELOG" | grep -oE '[0-9]+\.[0-9]+\.[0-9]+' || true)"
  if [[ -z "${TOP_VER:-}" ]]; then
    echo "Could not find version heading like '## [0.1.0] - YYYY-MM-DD' in CHANGELOG.md" >&2
    exit 1
  fi
  IFS='.' read -r MAJOR MINOR PATCH <<< "$TOP_VER"
  TOP_VER_CODE=$((10#$MAJOR * 10000 + 10#$MINOR * 100 + 10#$PATCH))
  if (( TOP_VER_CODE < 1 )); then TOP_VER_CODE=1; fi
  CUR_HASH="$(compute_sha256 "$CHANGELOG")"
}

collect_drift_reasons() {
  REASONS=()
  local cargo_ver gradle_ver gradle_code lock_mismatch rel_mismatch ish_mismatch stored_hash

  cargo_ver="$(awk '/^\[workspace\.package\]/{inwp=1; next} inwp && /^version[[:space:]]*=/{gsub(/.*=[[:space:]]*"|".*/, ""); print; exit}' "$CARGO_TOML")"
  if [[ "$cargo_ver" != "$TOP_VER" ]]; then
    REASONS+=("Funtime/Cargo.toml is at '${cargo_ver:-missing}' (expected '$TOP_VER')")
  fi

  if [[ -f "$GRADLE_FILE" ]]; then
    gradle_ver="$(grep -m1 -E '^[[:space:]]*versionName[[:space:]]+"' "$GRADLE_FILE" | sed -E 's/.*"([^"]+)".*/\1/' || true)"
    gradle_code="$(grep -m1 -E '^[[:space:]]*versionCode[[:space:]]+' "$GRADLE_FILE" | awk '{print $2}' || true)"
    if [[ "$gradle_ver" != "$TOP_VER" ]]; then
      REASONS+=("Funtime/android/app/build.gradle versionName != '$TOP_VER'")
    fi
    if [[ "$gradle_code" != "$TOP_VER_CODE" ]]; then
      REASONS+=("Funtime/android/app/build.gradle versionCode != $TOP_VER_CODE")
    fi
  fi

  if [[ -f "$CARGO_LOCK" ]]; then
    lock_mismatch="$(awk -v ver="$TOP_VER" '
      /^name = "(funtime_utilities|funtime_common|funtime_networking|sector_raid|astro_viper|funtime_core|pixel_raid_app|pixel_raid_tui|pixel_raid_launcher)"$/ { n=$3; gsub(/"/, "", n); upd=1; next }
      upd && /^version = / { v=$3; gsub(/"/, "", v); if (v != ver) { print n "=" v; exit } upd=0 }
    ' "$CARGO_LOCK")"
    if [[ -n "$lock_mismatch" ]]; then
      REASONS+=("Funtime/Cargo.lock crate '$lock_mismatch' != '$TOP_VER'")
    fi
  fi

  if [[ -f "$RELEASE_MD" ]]; then
    rel_mismatch="$(grep -oE 'sync-version\.(ps1|sh)[[:space:]]+[0-9]+\.[0-9]+\.[0-9]+' "$RELEASE_MD" | awk '{print $2}' | grep -vx "$TOP_VER" | head -n1 || true)"
    if [[ -n "$rel_mismatch" ]]; then
      REASONS+=("RELEASE.md example references '$rel_mismatch'")
    fi
  fi

  if [[ -f "$INSTALL_SH" ]]; then
    ish_mismatch="$(grep -oE '\[--version v[0-9]+\.[0-9]+\.[0-9]+\]' "$INSTALL_SH" | grep -oE '[0-9]+\.[0-9]+\.[0-9]+' | grep -vx "$TOP_VER" | head -n1 || true)"
    if [[ -n "$ish_mismatch" ]]; then
      REASONS+=("scripts/install.sh help references 'v$ish_mismatch'")
    fi
  fi

  stored_hash=""
  if [[ -f "$HASH_STATE_FILE" ]]; then
    stored_hash="$(tr -d '[:space:]' < "$HASH_STATE_FILE")"
  fi
  if [[ -z "$stored_hash" ]]; then
    REASONS+=("No prior CHANGELOG.md sync snapshot recorded")
  elif [[ "$stored_hash" != "$CUR_HASH" ]]; then
    REASONS+=("CHANGELOG.md content changed since last sync")
  fi
}

run_sync() {
  parse_top_version
  collect_drift_reasons

  if [[ "$CHECK_ONLY" -eq 1 ]]; then
    if (( ${#REASONS[@]} == 0 )); then
      echo "[OK] CHANGELOG.md (v$TOP_VER) is in sync across all files."
      return 0
    fi
    echo "[OUT OF SYNC] CHANGELOG.md v$TOP_VER needs syncing:"
    for r in "${REASONS[@]}"; do echo "  - $r"; done
    return 1
  fi

  if [[ "$FORCE" -eq 0 ]] && (( ${#REASONS[@]} == 0 )); then
    echo "[OK] CHANGELOG.md has not changed; everything is already synced at v$TOP_VER."
    return 0
  fi

  echo "==> Detected CHANGELOG.md changes (target v$TOP_VER):"
  if [[ "$FORCE" -eq 1 ]] && (( ${#REASONS[@]} == 0 )); then
    echo "  - Forced sync requested (--force)"
  else
    for r in "${REASONS[@]}"; do echo "  - $r"; done
  fi

  echo
  echo "[1/3] Syncing version & docs..."
  bash "$SYNC_VERSION_SH"

  # Source environment helpers for Linux/macOS/Git-Bash on Windows
  # shellcheck source=../Funtime/scripts/_env.sh
  source "$RUST_ROOT/scripts/_env.sh"
  init_windows_msvc_for_bash

  (
    cd "$RUST_ROOT"
    if [[ "$SKIP_TEST" -eq 0 ]]; then
      echo
      echo "[2/3] Verifying in-game CHANGELOG & APP_VERSION match..."
      cargo test -p funtime_core tests::test_in_game_changelog_matches_app_version --quiet
      echo "  - Verified in-game NOTES viewer and APP_VERSION match v$TOP_VER"
    else
      echo
      echo "[2/3] Skipping cargo changelog verification (--skip-test)"
    fi

    if [[ "$SKIP_WASM" -eq 0 ]]; then
      if rustup target list --installed 2>/dev/null | grep -q 'wasm32-unknown-unknown'; then
        echo
        echo "[3/3] Rebuilding WebAssembly bundle (bakes updated CHANGELOG.md)..."
        cargo build -p pixel_raid_app --bin pixel-raid-app --target wasm32-unknown-unknown --release --quiet
        cp "target/wasm32-unknown-unknown/release/pixel-raid-app.wasm" "web/pixel_raid_app.wasm"
        echo "  - Updated Funtime/web/pixel_raid_app.wasm"
      else
        echo
        echo "[3/3] Skipping WebAssembly rebuild (target 'wasm32-unknown-unknown' not installed)"
      fi
    else
      echo
      echo "[3/3] Skipping WebAssembly rebuild (--skip-wasm)"
    fi

    if [[ "$INCLUDE_CLI" -eq 1 ]]; then
      echo
      echo "[+] Rebuilding native 'funtime' launcher CLI..."
      cargo build --release -p pixel_raid_launcher --bin funtime --quiet
    fi
  )

  mkdir -p "$(dirname "$HASH_STATE_FILE")"
  printf '%s' "$CUR_HASH" > "$HASH_STATE_FILE"

  if [[ "$STAGE" -eq 1 ]] && command -v git >/dev/null 2>&1; then
    (
      cd "$REPO_ROOT"
      git add -- CHANGELOG.md RELEASE.md scripts/install.sh Funtime/Cargo.toml Funtime/Cargo.lock Funtime/android/app/build.gradle Funtime/web/pixel_raid_app.wasm 2>/dev/null || true
      echo "  - Staged synced files in git"
    )
  fi

  echo
  echo "[DONE] v$TOP_VER is synced and ready."
}

install_git_hook() {
  if [[ ! -d "$REPO_ROOT/.git" ]]; then
    echo ".git directory not found at $REPO_ROOT" >&2
    exit 1
  fi
  mkdir -p "$REPO_ROOT/.git/hooks"
  local hook="$REPO_ROOT/.git/hooks/pre-commit"
  cat <<'EOF' > "$hook"
#!/usr/bin/env sh
set -eu
if git diff --cached --name-only | grep -qx 'CHANGELOG.md'; then
  echo "[funtime] CHANGELOG.md changed in staged commit -> syncing versions & assets..."
  if command -v pwsh >/dev/null 2>&1; then
    pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/sync-changelog.ps1 -Stage
  elif command -v powershell.exe >/dev/null 2>&1; then
    powershell.exe -NoProfile -ExecutionPolicy Bypass -File scripts/sync-changelog.ps1 -Stage
  else
    bash scripts/sync-changelog.sh --stage
  fi
fi
EOF
  chmod +x "$hook"
  echo "[OK] Installed pre-commit hook at .git/hooks/pre-commit"
}

if [[ "$INSTALL_HOOK" -eq 1 ]]; then
  install_git_hook
  exit 0
fi

if [[ "$WATCH" -eq 1 ]]; then
  echo "Watching CHANGELOG.md for saves (Ctrl+C to stop)..."
  run_sync
  LAST_HASH="$(compute_sha256 "$CHANGELOG")"
  while true; do
    sleep 1
    if [[ -f "$CHANGELOG" ]]; then
      NEXT_HASH="$(compute_sha256 "$CHANGELOG")"
      if [[ "$NEXT_HASH" != "$LAST_HASH" ]]; then
        LAST_HASH="$NEXT_HASH"
        echo
        echo "[Watch] Change detected in CHANGELOG.md..."
        run_sync || true
      fi
    fi
  done
else
  run_sync
fi
