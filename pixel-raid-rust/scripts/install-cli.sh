#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/_env.sh"
init_windows_msvc_for_bash
cd "$ROOT_DIR"

cargo build --release --workspace
cargo build -p pixel_raid_app --bin pixel-raid-app --target wasm32-unknown-unknown --release
cp "target/wasm32-unknown-unknown/release/pixel-raid-app.wasm" "web/pixel_raid_app.wasm"

BIN_DIR="$HOME/.cargo/bin"
mkdir -p "$BIN_DIR"
EXT=""
if is_windows_shell; then EXT=".exe"; fi

cp "target/release/funtime$EXT" "$BIN_DIR/funtime$EXT"
cp "target/release/pixel-raid-app$EXT" "$BIN_DIR/funtime-gui$EXT"
cp "target/release/pixel-raid-app$EXT" "$BIN_DIR/pixel-raid-app$EXT"
cp "target/release/pixel-raid-tui$EXT" "$BIN_DIR/pixel-raid-tui$EXT"
cp "target/release/pixel-raid$EXT" "$BIN_DIR/pixel-raid$EXT"
chmod +x \
  "$BIN_DIR/funtime$EXT" \
  "$BIN_DIR/funtime-gui$EXT" \
  "$BIN_DIR/pixel-raid-app$EXT" \
  "$BIN_DIR/pixel-raid-tui$EXT" \
  "$BIN_DIR/pixel-raid$EXT"

echo "Installed funtime, funtime-gui, pixel-raid-app, pixel-raid-tui, and pixel-raid to $BIN_DIR"
