# Changelog

All notable player-facing updates to **Funtime** are documented in this file.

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
- **Updated Android APK Support:** Renamed app label to **Funtime** and refreshed multi-device Android APK packaging and controls.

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
