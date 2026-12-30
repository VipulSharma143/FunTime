# Funtime — Pure Rust Workspace (`pixel-raid-rust`)

This directory contains the pure-Rust **Funtime** multi-game emulator workspace (`pixel_raid_core`, `pixel_raid_android`/`pixel-raid-app`, `pixel_raid_tui`, and `funtime` CLI). The original React + TypeScript version in `../retro-pixel-platformer-game/` is left untouched.

## End Users

If you just want to play **Funtime** without installing Rust or Cargo, see **[../INSTALL.md](../INSTALL.md)** or download a prebuilt package from **[GitHub Releases](https://github.com/VipulSharma143/FunTime/releases)**.

## Developers

See **[../DEVELOPMENT.md](../DEVELOPMENT.md)** for source build requirements and workspace layout, and **[../RELEASE.md](../RELEASE.md)** for packaging and GitHub Actions CI/CD release instructions.

### Quick Developer Build & Test

```powershell
# Windows
.\scripts\run-windows.ps1
.\scripts\package-windows.ps1
cargo test --workspace
```

```bash
# Linux / macOS
./scripts/run-linux.sh          # or ./scripts/package-macos.sh
./scripts/package-linux.sh
cargo test --workspace
```
