# Funtime — Pure Rust Multi-Game Workspace

This directory is the main **Funtime** pure-Rust project root (`Funtime/`).

## Folder Structure

```text
Funtime/
├── Games/
│   ├── Sector Raid/   (Source/, Assets/, Config/)   -> `sector_raid`
│   └── Astro Viper/   (Source/, Assets/, Config/)   -> `astro_viper`
├── Engine/
│   ├── Core/                                        -> Console Boot, CD Deck, Catalog, Session (`funtime_core`)
│   ├── Common/                                      -> Shared ArcadeGame trait, Controls, Synth, UI (`funtime_common`)
│   └── Utilities/                                   -> FrameBuffer, Bloom, Font, RNG, Icons (`funtime_utilities`)
├── app/               -> Desktop, WebAssembly & Android Macroquad host
├── tui/               -> 24-bit RGB terminal renderer + audio
├── cli/               -> Unified `funtime` launcher CLI & updater
├── packaging/         -> Shared icons, Inno Setup script, Linux/macOS metadata
├── web/               -> WebAssembly shell & bundle
└── android/           -> Android Gradle wrapper project (`Funtime.apk`)
```

Each game under `Games/` depends only on `Engine/Common` and `Engine/Utilities` so changes to one game cannot break another.

## End Users

If you want to play **Funtime** without installing Rust or Cargo, see **[../INSTALL.md](../INSTALL.md)** or download a prebuilt setup from **[GitHub Releases](https://github.com/VipulSharma143/FunTime/releases)**.

## Developers

See **[../DEVELOPMENT.md](../DEVELOPMENT.md)** for prerequisites and workspace layout, and **[../RELEASE.md](../RELEASE.md)** for versioning and CI/CD releases.

### Quick Build & Test

```powershell
# Windows (run inside Funtime/)
.\scripts\run-windows.ps1
.\scripts\package-windows.ps1
cargo test --workspace
```

```bash
# Linux / macOS (run inside Funtime/)
./scripts/run-linux.sh          # or ./scripts/package-macos.sh
./scripts/package-linux.sh
cargo test --workspace
```
