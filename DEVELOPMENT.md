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

## Workspace Architecture (`Funtime/`)

```text
Funtime/
├── Games/
│   ├── Sector Raid/   (Source/, Assets/, Config/)   -> `sector_raid`
│   └── Astro Viper/   (Source/, Assets/, Config/)   -> `astro_viper`
├── Engine/
│   ├── Core/                                        -> `funtime_core` (boot, CD Deck, multiplayer lobby, catalog, showcase/)
│   ├── networking/                                  -> `funtime_networking` (WebSocket RFC 6455, NAT/UPnP/STUN, Room Cards, Relay & Direct Host)
│   ├── Common/                                      -> `funtime_common` (ArcadeGame, difficulty/, multiplayer/, perf, controls, synth)
│   └── Utilities/                                   -> `funtime_utilities` (FrameBuffer, BloomBuffer, font, RNG, tools/gen_icons)
├── app/               (`pixel_raid_android` cdylib + `pixel-raid-app` bin) -> Desktop/Web/Android Macroquad host
├── tui/               (`pixel_raid_tui`)            -> 24-bit RGB ANSI half-block terminal renderer + audio
├── cli/               (`funtime` CLI)               -> Unified terminal CLI, SHA-256 updater & archive extractor
├── packaging/                                       -> Shared icons (`funtime.{png,ico,icns}`), Inno Setup `.iss`, `.desktop`, `Info.plist`
├── web/                                             -> WebAssembly shell (`index.html`, `mq_js_bundle.js`, built `.wasm`)
└── android/                                         -> Gradle project (`com.pixelraid.game`) & `jniLibs/` compiled by `cargo-ndk`
```
---

## Common Developer Commands

Run inside `Funtime/`:

```powershell
# Windows (runs MSVC toolchain setup automatically)
.\scripts\run-windows.ps1       # Build & launch GUI
.\scripts\run-terminal.ps1      # Build & run 24-bit RGB terminal TUI
.\scripts\run-web.ps1           # Build WASM + launch local web preview
.\scripts\package-windows.ps1   # Build Funtime-Windows-x64-Setup.exe
.\scripts\build-apk.ps1         # Build Android APK via cargo-ndk + Gradle
cargo test --workspace          # Run tests across Engine, Games, CLI & TUI
```

```bash
# Linux / macOS
./scripts/run-linux.sh          # Linux GUI
./scripts/run-terminal.sh       # Terminal TUI
./scripts/run-web.sh            # Web WASM preview
./scripts/package-linux.sh      # Linux AppImage + DEB
./scripts/package-macos.sh aarch64-apple-darwin  # macOS .app + .dmg
./scripts/build-apk.sh          # Android APK
cargo test --workspace          # Unit tests
```

Regenerate crisp icons and README showcase GIFs cleanly from Engine code:
```bash
cd Funtime
cargo run --release -p funtime_utilities --example gen_icons
cargo run --release -p funtime_core --example render_showcase
```

Auto-sync versions, Android Gradle, docs & WebAssembly after editing `CHANGELOG.md`:
```powershell
.\scripts\sync-changelog.ps1              # Detects CHANGELOG changes and syncs automatically
.\scripts\sync-changelog.ps1 -Watch       # Watches CHANGELOG.md and syncs on every save
.\scripts\sync-changelog.ps1 -InstallHook # Auto-syncs on git commit when CHANGELOG.md changes
```
```bash
bash scripts/sync-changelog.sh              # Detects CHANGELOG changes (supports --watch, --install-hook)
```

---

## Adding a New Game Disc

1. Create a new folder `Funtime/Games/<Game Name>/` with `Config/`, `Assets/`, and `Source/` implementing [`ArcadeGame`](Funtime/Engine/Common/src/arcade.rs) (`Sector Raid` and `Astro Viper` remain independent of each other).
2. Export `pub const DISC: DiscInfo` and `pub fn create(seed: u64, save: &SaveData) -> Box<dyn ArcadeGame>`.
3. Register the path dependency in `Funtime/Engine/Core/Cargo.toml` and append a `DiscEntry` to `GAME_CATALOG` in `Funtime/Engine/Core/src/catalog.rs`.

Your game immediately appears inside the Boot/CD Player Deck across Desktop, Android, Web, and Terminal targets.
