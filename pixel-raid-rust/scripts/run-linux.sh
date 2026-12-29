#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/_env.sh"
cd "$ROOT_DIR"

if is_windows_shell; then
  init_windows_msvc_for_bash
  echo "Detected Windows shell: checking Linux target compilation (x86_64-unknown-linux-gnu)..."
  echo "(Note: run this script on a Linux machine or WSL2 with libx11-dev, libxi-dev, libgl-dev, libasound2-dev to launch the native Linux GUI window.)"
  cargo check -p pixel_raid_app -p pixel_raid_tui -p pixel_raid_launcher --target x86_64-unknown-linux-gnu
  exit 0
fi

if [ "${1:-}" = "--build-only" ]; then
  cargo build --release -p pixel_raid_app --bin pixel-raid-app
else
  cargo run --release -p pixel_raid_app --bin pixel-raid-app
fi
