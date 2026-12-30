#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/_env.sh"
init_windows_msvc_for_bash
cd "$ROOT_DIR"

if [ -z "${ANDROID_HOME:-}" ]; then
  if [ -d "${LOCALAPPDATA:-}/Android/Sdk" ]; then
    ANDROID_HOME="$LOCALAPPDATA/Android/Sdk"
  elif [ -d "$HOME/Android/Sdk" ]; then
    ANDROID_HOME="$HOME/Android/Sdk"
  fi
fi
export ANDROID_HOME

if [ -z "${ANDROID_NDK_HOME:-}" ] && [ -d "$ANDROID_HOME/ndk" ]; then
  ANDROID_NDK_HOME="$ANDROID_HOME/ndk/$(ls -1 "$ANDROID_HOME/ndk" | sort -V | tail -n 1)"
fi
export ANDROID_NDK_HOME

if [ -z "${JAVA_HOME:-}" ] && [ -d "/c/Program Files/Java" ]; then
  JAVA_HOME="/c/Program Files/Java/$(ls -1 "/c/Program Files/Java" | grep '^jdk' | sort -V | tail -n 1)"
  export JAVA_HOME
fi

JNI_DIR="$ROOT_DIR/android/app/src/main/jniLibs"
mkdir -p "$JNI_DIR"

if [ "${1:-}" = "--arm64-only" ]; then
  cargo ndk -t arm64-v8a -o "$JNI_DIR" build --release --lib -p pixel_raid_app
else
  cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 -o "$JNI_DIR" build --release --lib -p pixel_raid_app
fi

if is_windows_shell; then
  SDK_WIN="$(cygpath -w "$ANDROID_HOME" | sed 's/\\/\\\\/g; s/:/\\:/g')"
  echo "sdk.dir=$SDK_WIN" > "$ROOT_DIR/android/local.properties"
else
  echo "sdk.dir=$ANDROID_HOME" > "$ROOT_DIR/android/local.properties"
fi

GRADLE_BIN="${GRADLE_BIN:-}"
if [ -z "$GRADLE_BIN" ]; then
  GRADLE_BIN="$(find "$HOME/.gradle/wrapper/dists" -name 'gradle' -o -name 'gradle.bat' 2>/dev/null | grep '9\.4\.1' | head -n 1 || true)"
fi
if [ -z "$GRADLE_BIN" ]; then
  GRADLE_BIN="$(command -v gradle || true)"
fi
if [ -z "$GRADLE_BIN" ] && [ -f "/c/Gradle/gradle-9.2.1/bin/gradle.bat" ]; then
  GRADLE_BIN="/c/Gradle/gradle-9.2.1/bin/gradle.bat"
fi

BUILD_TASK="assembleDebug"
APK_PATH="$ROOT_DIR/android/app/build/outputs/apk/debug/app-debug.apk"
if [ -n "${FUNTIME_KEYSTORE_PATH:-}" ] && [ -f "${FUNTIME_KEYSTORE_PATH:-}" ]; then
  BUILD_TASK="assembleRelease"
  APK_PATH="$ROOT_DIR/android/app/build/outputs/apk/release/app-release.apk"
fi

(cd "$ROOT_DIR/android" && "$GRADLE_BIN" "$BUILD_TASK")

echo "APK built successfully: $APK_PATH"

if [ "${1:-}" = "--install" ] || [ "${2:-}" = "--install" ]; then
  adb install -r "$APK_PATH"
  adb shell am start -n com.pixelraid.game/.MainActivity
fi
