#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/_env.sh"
init_windows_msvc_for_bash
cd "$ROOT_DIR"

cargo build -p pixel_raid_app --bin pixel-raid-app --target wasm32-unknown-unknown --release
cp "target/wasm32-unknown-unknown/release/pixel-raid-app.wasm" "web/pixel_raid_app.wasm"
echo "Built web/pixel_raid_app.wasm"

if [ "${1:-}" != "--build-only" ]; then
  cargo run --release -p pixel_raid_launcher --bin pixel-raid -- --web
fi
