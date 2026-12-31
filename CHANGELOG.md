# Changelog

All notable player-facing updates to **Funtime** are documented in this file.

## [0.0.7] - 2026-12-31
### Added
- **Complete Enemy Overhaul Across Both Games:** Replaced repetitive enemies with distinct creature rosters spanning **Monsters**, **Aliens**, **Humanoids**, **Mechanical**, and **Mutated** categories:
  - **Sector Raid:** `Trooper` (visor soldier), `Shadow Blade` (agile catwalk-leaping ninja), `Pyro Heavy` (napalm lobber), `Tunnel Hound` (crawling ambush beast), `Abyssal Stalker` (pouncing predator with claw shockwaves & enrage), `Void Mite` (erratic hopping parasite with acid burst), `Astral Watcher` (hovering psychic eye with neural tentacles), `Aegis Turret` (shielded railgun platform), `Hunter Drone` (flanking mine-dropper), `Blight Hulk` (heavy toxic slam mutant), `Chimera Wasp` (dive-swooping winged mutant), plus `Supply Pod`.
  - **Astro Viper:** `Xeno Scout`, `Void Weaver`, `Nebula Jelly`, `Star Leech`, `Gorgon Eye`, `Blight Pod`, `Bio Mite`, `Corsair Ace`, `Aegis Drone`, and `Rail Probe`, plus collectible space upgrades (`Twin Laser`, `Spread Cannon`, `Shield Cell`, `Hull Repair`, `Overdrive`).
- **8 Completely Unique Boss Battles:**
  - **Sector Raid Bosses:** `IRON COLOSSUS` (laser sweeps, cluster missiles & rocket slam), `GORGON MAW` (tentacle bio-leviathan floor stampedes, acid mortars & mite summons), `VOID ARCHITECT` (phase teleports, orbiting crystals, psychic shield & plasma columns), and `CRIMSON COMMANDER` (winged cyber-warlord dash-slashes & bouncing chakrams).
  - **Astro Viper Bosses:** `DREADNOUGHT MK-IX`, `LEVIATHAN HYDRA`, `ASTRAL OVERMIND`, and `VALKYRIE PRIME` with multi-phase mechanics and distinct telegraphs.
- **In-Game Changelog Viewer:** Added a **NOTES** button on the CD Player Deck so players can browse release notes and confirm the active `v0.0.7` build directly inside Funtime.

### Improved
- **Distinct AI, Movement & Telegraphs:** Enemies now crouch-brace, backflip-dodge incoming fire, phase-blink, cycle directional shields, project red laser sight lines, stalk and pounce across catwalks, swoop-dive, and escalate across levels and sectors.
- **Animations, Combat & Performance:** Added multi-frame pose animations, procedural tentacles/afterimages/ship-banking, category-matched hit reactions and multi-stage death collapses, new procedural SFX (`Dash`, `ShieldBlock`, `Charge`, `BeamFire`, `BossRoar`), and zero-allocation sprite baking with bounded particle pools.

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
