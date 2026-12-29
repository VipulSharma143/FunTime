# PIXEL RAID — Pure Rust Cross-Platform Port

A 100% pure-Rust port of **PIXEL RAID** (the original React + TypeScript version in `../retro-pixel-platformer-game/` is left untouched), engineered from a single shared core crate (`pixel_raid_core`) to run across:

- **Windows Desktop App** (`pixel-raid-app.exe`)
- **Linux Desktop App** (`pixel-raid-app`)
- **Android App APK** (`android/app/build/outputs/apk/debug/app-debug.apk`)
- **Web (WebAssembly + WebGL + WebAudio)** (`web/index.html` + `web/pixel_raid_app.wasm`)
- **Terminal TUI Game** (`pixel-raid-tui` — playable 24-bit RGB half-block graphics right inside your terminal!)

---

## Paste-and-Run Terminal Commands

Once installed via `scripts/install-cli.ps1` (or `scripts/install-cli.sh`), paste any of these commands into your terminal:

```powershell
# Open the Desktop GUI game immediately:
pixel-raid

# Play directly inside the Terminal (24-bit RGB pixel art + audio):
pixel-raid --terminal

# Serve & open the WebAssembly version in your browser:
pixel-raid --web
```

Or run directly from this repository without installing:

### PowerShell (Windows)
```powershell
& "D:\Hello World\retro-pixel-platformer-game\pixel-raid-rust\scripts\run-windows.ps1"
```
Terminal version in PowerShell:
```powershell
& "D:\Hello World\retro-pixel-platformer-game\pixel-raid-rust\scripts\run-terminal.ps1"
```
Web version in PowerShell:
```powershell
& "D:\Hello World\retro-pixel-platformer-game\pixel-raid-rust\scripts\run-web.ps1"
```
Build Android APK in PowerShell:
```powershell
& "D:\Hello World\retro-pixel-platformer-game\pixel-raid-rust\scripts\build-apk.ps1"
```

### Bash / Linux / Git Bash / MSYS2
```bash
bash ./scripts/run-linux.sh       # Native Linux GUI (or Linux target check on Windows)
bash ./scripts/run-windows.sh     # Windows GUI from Git Bash / MSYS2
bash ./scripts/run-terminal.sh    # Play inside the terminal
bash ./scripts/run-web.sh         # Build WASM + open in browser
bash ./scripts/build-apk.sh       # Build Android .apk
bash ./scripts/install-cli.sh     # Install global `pixel-raid` commands
```

---

## Controls

| Action | Desktop / Web | Terminal TUI | Touch / Android |
|---|---|---|---|
| Move | `←` `→` or `A` `D` | `←` `→` or `A` `D` | Left / Right D-pad |
| Jump | `Space` / `↑` / `W` / `K` | `Space` / `↑` / `W` / `K` | `JUMP` pad |
| Drop through platform | `↓` / `S` | `↓` / `S` | `↓` pad |
| Fire | `J` / `Z` / `X` / `Shift` | `J` / `Z` / `X` / `F` (`C` toggles Auto-Fire) | `FIRE` pad |
| Pause / Resume | `Esc` / `P` | `Esc` / `P` | Top-right `=` button |
| Graphics Menu | `G` (or `GFX` button) | `G` | Top-right `GFX` button |
| Sound Mute | `M` | `M` | Top-right `M` button |
| Fullscreen | `F11` / `F` | — | Automatic fullscreen |
| Toggle Touch Overlay | `T` | — | Automatic on touch |
| Quit | Close window | `Q` or `Ctrl+C` | Back / Home |

---

## Workspace Structure

```text
pixel-raid-rust/
├── Cargo.toml
├── crates/
│   ├── core/       # Simulation, level generator, sprites, pixel font, synth WAVs, 480x270 renderer
│   ├── app/        # Cross-platform GUI (Windows, Linux, Android APK, WebAssembly)
│   ├── tui/        # Terminal half-block RGB playable game + audio
│   └── launcher/   # Unified `pixel-raid` CLI (--terminal, --web, default GUI)
├── web/            # HTML/JS WASM runner (index.html, mq_js_bundle.js, pixel_raid_app.wasm)
├── android/        # Gradle project producing signed debug APK with arm64-v8a / armeabi-v7a / x86_64
└── scripts/        # .ps1 and .sh runners for every platform
```
