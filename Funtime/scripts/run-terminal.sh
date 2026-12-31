#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/_env.sh"
init_windows_msvc_for_bash
cd "$ROOT_DIR"

if [ "${1:-}" = "--build-only" ]; then
  cargo build --release -p pixel_raid_tui --bin pixel-raid-tui
else
  cargo run --release -p pixel_raid_tui --bin pixel-raid-tui -- "$@"
fi
