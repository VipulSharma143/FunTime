#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"

if [ -d "$HOME/.cargo/bin" ]; then
  export PATH="$HOME/.cargo/bin:$PATH"
fi

is_windows_shell() {
  case "$(uname -s 2>/dev/null || echo unknown)" in
    MINGW*|MSYS*|CYGWIN*) return 0 ;;
    *) return 1 ;;
  esac
}

init_windows_msvc_for_bash() {
  if ! is_windows_shell; then
    return 0
  fi
  local vs_base="/c/Program Files (x86)/Microsoft Visual Studio/2022/BuildTools/VC/Tools/MSVC"
  if [ ! -d "$vs_base" ]; then
    vs_base="/c/Program Files/Microsoft Visual Studio/2022/Community/VC/Tools/MSVC"
  fi
  if [ -d "$vs_base" ]; then
    local ver
    ver="$(ls -1 "$vs_base" | sort -V | tail -n 1)"
    if [ -n "$ver" ] && [ -d "$vs_base/$ver/bin/Hostx64/x64" ]; then
      export PATH="$vs_base/$ver/bin/Hostx64/x64:$PATH"
      local sdk_base="/c/Program Files (x86)/Windows Kits/10/Lib"
      if [ -d "$sdk_base" ]; then
        local sdk_ver
        sdk_ver="$(ls -1 "$sdk_base" | sort -V | tail -n 1)"
        local vc_lib_win sdk_lib_win
        vc_lib_win="$(cygpath -w "$vs_base/$ver/lib/x64")"
        sdk_lib_win="$(cygpath -w "$sdk_base/$sdk_ver")"
        export LIB="$vc_lib_win;$sdk_lib_win\\um\\x64;$sdk_lib_win\\ucrt\\x64;${LIB:-}"
      fi
    fi
  fi
}
