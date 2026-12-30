# Developing Funtime

This guide covers **building, testing, and extending Funtime from source**. Ordinary players do **not** need any tools listed here — see [INSTALL.md](INSTALL.md) for precompiled end-user installs.

---

## Developer Prerequisites

- **Rust** (stable toolchain, Edition 2021 via `rustup`)
- **Windows:** Visual Studio Build Tools / Windows SDK (provides MSVC `link.exe` & `rc.exe` for embedding icons + `VERSIONINFO`). Optional: **Inno Setup 6** (`ISCC.exe`) for local `.exe` installer generation.
- **Linux (`Ubuntu 22.04+` baseline):** `libasound2-dev`, `libx11-dev`, `libxi-dev`, `libxcursor-dev`, `libgl1-mesa-dev`, `libudev-dev`, `pkg-config`, `dpkg-dev`, `desktop-file-utils`.
- **macOS:** Xcode Command Line Tools (`plutil`, `hdiutil`, `codesign`), plus Rust targets `aarch64-apple-darwin` and `x86_64-apple-darwin`.
- **WebAssembly:** `rustup target add wasm32-unknown-unknown`
- **Android:** Android SDK (`platform-tools`, `platforms;android-36`, `build-tools;36.0.0`), NDK (`27.1.12297006`), Java 21, `cargo-ndk`, Gradle `9.4.1`, Rust Android targets (`aarch64-linux-android`, `armv7-linux-androideabi`, `x86_64-linux-android`).

---

## Workspace Architecture (`pixel-raid-rust/`)

- `crates/core` (`pixel_raid_core`) — Deterministic game engine, `480x270` software framebuffer & bloom/water renderer, FM/WAV chiptune synth, save persistence (`session.rs`), Boot BIOS screen, CD Player Deck, and playable cartridges (`pixel_raid.rs`, `astro_viper.rs`).
- `crates/app` (`pixel_raid_android` cdylib + `pixel-raid-app` bin) — Macroquad window/input/audio host for Windows, macOS, Linux, Android (`quad_main`), and WebAssembly. Embeds Windows `.ico` & `VERSIONINFO` via `build.rs`.
- `crates/tui` (`pixel_raid_tui`) — 24-bit RGB ANSI half-block terminal renderer (`HalfBlockRenderer`) with localized cell diffing & `quad-snd` audio.
- `crates/launcher` (`funtime` CLI + `pixel-raid` compatibility alias) — Unified CLI (`launch`, `--terminal`, `--web`, `version`, `check-update`, `update`, `uninstall`), built-in FIPS 180-4 SHA-256 verifier, path-traversal-safe `.zip`/`.tar.gz` extractor, and user directory management (`AppDirs`).
- `packaging/` — Shared generated icons (`funtime.{png,ico,icns}` via `examples/gen_icons.rs`), Inno Setup `.iss`, macOS `Info.plist.template`, and Linux `.desktop` metadata.
- `web/` — Minimal WebAssembly shell (`index.html`, `mq_js_bundle.js`, built `pixel_raid_app.wasm`).
- `android/` — Gradle project (`com.pixelraid.game`) hosting `MainActivity`, `QuadNative`, and `jniLibs/` compiled by `cargo-ndk`.
- `../retro-pixel-platformer-game/` — Original TypeScript/React reference application preserved intact.

---

## Common Developer Commands

Run inside `pixel-raid-rust/`:

```powershell
# Windows (runs MSVC toolchain setup automatically)
.\scripts\run-windows.ps1       # Build & launch GUI
.\scripts\run-terminal.ps1      # Build & run 24-bit RGB terminal TUI
.\scripts\run-web.ps1           # Build WASM + launch local web preview
.\scripts\package-windows.ps1   # Build Funtime-Windows-x64-Portable.zip (+ Setup.exe if ISCC.exe installed)
.\scripts\build-apk.ps1         # Build Android APK via cargo-ndk + Gradle
cargo test --workspace          # Run core + launcher + tui tests
```

```bash
# Linux / macOS
./scripts/run-linux.sh          # Linux GUI
./scripts/run-terminal.sh       # Terminal TUI
./scripts/run-web.sh            # Web WASM preview
./scripts/package-linux.sh      # Linux AppImage + DEB + Portable tar.gz
./scripts/package-macos.sh aarch64-apple-darwin  # macOS .app + .dmg + Portable tar.gz
./scripts/build-apk.sh          # Android APK
cargo test --workspace          # Unit tests
```

Regenerate crisp icons and README showcase GIFs cleanly from core code:
```bash
cd pixel-raid-rust
cargo run --release -p pixel_raid_core --example gen_icons
cargo run --release -p pixel_raid_core --example render_showcase
```

---

## Adding a New Game Disc

1. Add a new module under `pixel-raid-rust/crates/core/src/games/` implementing [`ArcadeGame`](pixel-raid-rust/crates/core/src/arcade.rs).
2. Export `pub const DISC: DiscInfo` and `pub fn create(seed: u64, save: &SaveData) -> Box<dyn ArcadeGame>`.
3. Register the disc in `GAME_CATALOG` in `pixel-raid-rust/crates/core/src/games/mod.rs`.

Your game immediately appears inside the Boot/CD Player Deck across Desktop, Android, Web, and Terminal targets.
