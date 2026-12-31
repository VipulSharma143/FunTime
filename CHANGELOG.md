# Changelog

All notable player-facing updates to **Funtime** are documented in this file.

## [0.0.5] - 2026-12-31
### Changed
- **Unified Pure-Rust Workspace (`Funtime/`):** Consolidated the codebase into a clean modular workspace separating core engine crates (`Utilities`, `Common`, `Core`) from independent game discs (`Sector Raid`, `Astro Viper`) and removed legacy duplicate project folders.
- **Refreshed CI/CD & Packaging Workflows:** Updated multi-platform GitHub Actions pipelines, build scripts, and documentation for the unified `Funtime/` structure.

## [0.0.4] - 2026-12-30
### Improved
- **Streamlined Setup-Only Releases:** Removed redundant `.zip` and `.tar.gz` archive clutter so each platform ships clean, ready-to-run downloads (`Funtime-Windows-x64-Setup.exe`, `Funtime-Linux-x64.AppImage`, `Funtime-Linux-x64.deb`, macOS `.dmg`, and `Funtime.apk` when Android release signing is configured).
- **Direct Installer-Based Terminal Updates:** Both the one-command terminal installers and `funtime update` now install and update directly using each platform's verified native installer (`Setup.exe` on Windows, `AppImage` on Linux, `.dmg` on macOS) without separate archive downloads.
- **Faster Non-Blocking Releases:** Separated the macOS build workflow so Windows, Linux, Android, and Web releases publish immediately even when GitHub's macOS runners are queued.

## [0.0.3] - 2026-12-30
### Added
- **Android Virtual Analog Joystick:** Smooth 8-directional thumb joystick for running and aiming across all angles (Up, Down, Left, Right, and all four diagonals) alongside responsive multi-touch **JUMP** and **FIRE** buttons.
- **On-Screen Touch Layout Editor:** Open **CONTROLS** from the Main CD Screen or Pause Menu to drag the joystick, **JUMP**, and **FIRE** buttons anywhere on screen, shrink or enlarge their sizes (`55%`–`165%`), swap Left/Right sides (`SWAP L/R`), flip stick X-axis, or swap button positions.
- **Per-Game Controls Remapping Across All Platforms:** Choose which game (`Sector Raid`, `Astro Viper`, or future discs) you want to configure — every game saves its own separate key bindings (Move Left/Right, Aim Up/Down, Jump, Fire) for Windows, macOS, Linux, Web, and Terminal, plus its own Android touch layout.
- **Android Control & Score Persistence:** Custom Android joystick layouts, key mappings, and high scores now save automatically inside app storage and stay preserved across app restarts.

## [0.0.2] - 2026-12-30
### Added
- **One-Command Terminal Install & Play:** Download, verify, and launch **Funtime** directly from a single command in Windows PowerShell or macOS/Linux Terminal — no programming tools or compilers needed.
- **Native Installers & Zero-Install Packages:**
  - **Windows:** Standard setup installer with Start Menu & Desktop shortcuts and Settings uninstaller, plus a portable ZIP option.
  - **macOS:** Downloadable DMG installer with `Funtime.app` (Apple Silicon & Intel Macs) plus a portable archive.
  - **Linux:** Double-clickable `AppImage` and `.deb` desktop package with application launcher shortcut and icon.
- **Permanent `funtime` Command & Built-In Updater:** Open Funtime anytime (`funtime`), play directly in your terminal (`funtime --terminal`), launch in a browser (`funtime --web`), check for updates (`funtime check-update`), update in-place (`funtime update`), or uninstall (`funtime uninstall`).
- **Automatic Download Verification:** Every release download and update is verified automatically before running.

### Improved
- **Unified "Funtime" Name & Pixel Icon:** Consistent **Funtime** branding and hero icon across app windows, shortcuts, macOS Dock, Linux app menu, Android launcher, and browser tab.
- **Safer Player Saves & Automatic Carryover:** High scores and settings now stay separated from app binaries, remain protected across upgrades and uninstalls, and automatically migrate from earlier versions.
- **Updated Android APK Support:** Renamed app label to **Funtime** and refreshed multi-device Android APK packaging.

## [0.0.1] - 2026-12-29
### Added
- **Retro Boot Screen & CD Player Hub:** Power-on CRT boot animation leading into an interactive **CD Player Deck** where you browse game discs, spin up cartridges, and jump back to the disc library anytime (`Tab` or **CD PLAYER** button).
- **Disc 01 — Sector Raid (Run & Gun Platformer):**
  - Multi-tier vertical levels with stacked bridges, towers, bunkers, and elevated catwalks where you can jump up and drop down (`↓ + Space`).
  - Full **8-directional aiming** — shoot straight up (`↑`/`W`), straight down (`↓`/`S`), left/right, and all four 45° diagonals using Pulse, Spread, and Laser weapons.
  - Boss encounters every 3rd stage, shield/rapid-fire/weapon power-up pods, checkpoints, and saved high scores.
- **Disc 02 — Astro Viper (Space Shooter):** Arcade alien-wave shooter featuring nebula skies, shield & twin-laser upgrades, and high-score tracking.
- **Upgraded Visuals & Audio:** Soft neon bloom lighting, live rippling water reflections, day/sunset/night sky cycles, rain & snow weather effects, shadows, customizable Graphics Settings (`G`), and retro synth music & sound effects.
- **Cross-Platform Play (Single-Player):** Native Windows, Linux, and macOS builds, Android APK with touch D-pad & 8-way aim controls, Web browser edition, and 24-bit color Terminal mode.
