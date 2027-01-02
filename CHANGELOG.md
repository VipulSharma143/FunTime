# Changelog

All notable player-facing updates to **Funtime** are documented in this file.

## [0.1.2] - 2027-01-02
### Improved
- **Simple 4-Letter Room Cards Only:** Cleaned up the Multiplayer Room Card screen to use **just a 4-letter Room Code** (`CREATE ROOM` / enter 4 letters / tap an open Room Card) without relay address boxes or technical clutter.
- **Full-Size Readable Mobile Keyboard & Responsive Tap Controls:** Typing your name or 4-letter Room Code on a mobile phone no longer pops up a system keyboard that shrinks the game screen into an unreadable strip — instead it opens a full-panel, big-button touch keypad at full 16:9 size, with responsive single-tap touch detection across Android and mobile browsers.

### Fixed
- **Reliable Same-Code Room Card Joining on Wi-Fi & Android:** Added Android Wi-Fi multicast locking, 4x faster LAN room discovery beacons, parallel local network probing (even when routers block broadcasts), and non-blocking room lookup so entering the same 4-letter Room Code connects cleanly without freezing.

## [0.1.1] - 2027-01-02
### Added
- **Play With Room Cards From Anywhere, Anytime:** Room Cards now support **Drop-In Mid-Match** (friends can join an open slot even after a mission has already started), **Direct Internet UPnP/STUN Hosting** (automatic router port-mapping with shareable `CODE@IP:PORT` Room Cards when no relay server is set), and **One-Click Copy / Paste Room Cards** (`COPY CARD`, `PASTE`, and `Ctrl+V`).
- **Custom In-Game Relay URL Support:** Added a quick **RELAY** bar in the Multiplayer screen (plus `?relay=` and `?room=` invite link parameters in the Web edition) so players can connect through any Relay Server anytime without reinstalling.
- **Dedicated Engine Networking Layer (`Funtime/Engine/networking`):** Consolidated all WebSocket, NAT traversal, room card resolution, relay hosting, and direct peer hosting logic into a modular `Engine/networking` package.

### Fixed
- **Android Multiplayer Network Permissions:** Enabled Android Internet, Wi-Fi state, and LAN multicast permissions plus soft-keyboard & clipboard integration so Android players can host and join Room Cards seamlessly.
- **Web Browser Room Discovery & Multi-Socket Stability:** Fixed WebAssembly Open Rooms scanning and isolated WebSocket handles so refreshing room lists never drops an active room connection.
- **Live Disconnect Cleanup & Auto-Reconnect:** Dropping players no longer freeze co-op camera scroll or ghost-fire, and remote players automatically attempt reconnection on brief network hiccups; non-blocking handshakes, fragmented frame reassembly, and ping keepalives prevent slow probes from stalling matches.

## [0.1.0] - 2027-01-01
### Added
- **2-to-4 Player Co-op Multiplayer (Sector Raid):** Team up with 2 to 4 players in the new **MULTIPLAYER** screen — just create a room and share the 4-letter **Room Code**, or enter a friend's Room Code to jump straight in (no technical addresses or port setup shown).
- **Custom Hero Avatars & Live Pilot Names:** Pick from 6 color-themed Hero Avatars (`Striker`, `Cobalt`, `Viper`, `Solar`, `Phantom`, `Blaze`) and set your own pilot name, shown live on all connected lobby screens and above teammates in combat.
- **All-Ready Check Before Launch:** Missions wait in the lobby until 2 to 4 players are connected and everyone presses **READY**, so no teammate starts early.
- **Co-op Lives, Spectator View & Team Difficulty Scaling:** Every teammate gets 3 hearts and 2-to-4 lives; eliminated players watch allies via Spectator Camera until revived on stage clear, while enemy and boss strength scales automatically for 2, 3, or 4 players.
- **Instant Drop-In Rooms (Nothing Saved):** Multiplayer rooms, names, avatars, and co-op scores stay strictly in memory and never change your solo progress.

### Improved
- **Smoother Play on Older & Budget Devices:** Funtime now watches frame pacing automatically and dials back heavy effects and excess particles on slower phones, laptops, or Web browsers so controls stay crisp.
- **Faster Rendering & Fluid Online Sync:** Pre-baked hero skins, faster lighting effects, smooth movement prediction between network updates, and lower background CPU/battery usage make co-op smoother everywhere.

## [0.0.9] - 2026-12-31
### Added
- **Adaptive Difficulty Engine Improvements & Player Performance Tracking**: Upgraded the shared engine difficulty system with `PerformanceMetrics` tracking deaths, damage taken and dealt, enemies defeated, evasion rating, struggle ratio, and combat score to automatically adjust difficulty smoothly with cooldowns.
- **Separate 2-to-4 Lives System & HUD Enhancements**: Implemented dedicated lives tracking (`2` starting lives, up to `4` max with extra-life pickups and score milestones) alongside shared `HudVfx` rendering `3` animated hearts, smooth health-loss drain feedback, and a separate lives badge with `-1 LIFE` callouts across Sector Raid and Astro Viper.

### Changed
- **Fixed 3-Point Health System**: Standardized starting and maximum health to `3` in both games with exactly `1` HP removed per valid unshielded hit, restoring to `3` HP on respawn when consuming a life, and triggering Game Over at `0` lives; disabled health regeneration, health upgrades, and health pickups.
- **Improved Enemy AI, Spawning & Beginner Experience**: Connected adaptive difficulty outputs (`lead_target`, `volley_count`, `effective_speed`, `encounter_complexity`, simultaneous-attacker and flank limits) into enemy behaviors, and lowered Stage 1 / Wave 1 initial enemy density and spawn cadence for a fairer beginner experience.
- **Weapon Visual Synchronisation**: Synchronised equipped weapon state, held weapon / wing-pod visuals, attack patterns, and default `Pulse` unarmed state so weapon drops immediately remove held weapon visuals until recollected.

### Fixed
- **Hit-Triggered Weapon & Power-Up Dropping (3-Second Window)**: Receiving a valid unshielded hit now drops the active weapon or power-up cleanly onto the battlefield for `3.0` seconds for single-collection recovery before expiring, while shielded, invulnerable, or unarmed hits never trigger spurious drops.
- **Performance Improvements & Bug Fixes**: Removed obsolete `LostPowerUp` and health-pickup code paths in favor of pooled field pickups, capped extra-life gains at `4`, and aligned showcase defaults.

## [0.0.8] - 2026-12-31
### Added
- **Shared Adaptive Difficulty Engine (`Funtime/Engine`):** Introduced a reusable performance-aware difficulty manager with 6 smooth internal tiers (**Beginner**, **Easy**, **Normal**, **Challenging**, **Hard**, **Expert**) shared across both **Sector Raid** and **Astro Viper**.
- **Multi-Factor Player Performance Tracking:** Continuously monitors deaths, consecutive failures, stage/wave completion speed, remaining HP, damage received/dealt, shot accuracy, enemies defeated, and evaded attacks over cooldown-gated rolling windows without sudden spikes.
- **Held Weapon Sprites & Attack Visuals:** Replaced bare-hand visuals in **Sector Raid** with 15 pre-baked 8-way directional weapon sprites (`Pulse`, `Spread`, `Laser`), matching recoil kickback, barrel-aligned muzzle flashes, Rapid Overclock core glow, and weapon-switch shimmer; added wing/nose weapon pods (`Pulse`, `Twin`, `Spread`) and thruster/muzzle animations to **Astro Viper**.
- **Instant Weapon Switching:** Unlock and equip weapons immediately on pickup, or cycle unlocked weapons mid-fight via `E` or clicking the HUD weapon badge cleanly in both games.

### Improved
- **Approachable Level 1 & Controlled Enemy Spawning:** Lowered Stage 1 / Wave 1 initial enemy density, enforced total active enemy caps and simultaneous attacker budgets, and eliminated early rear-ambush spawns so beginners aren't surrounded from every angle while skilled players gradually earn tougher combinations.
- **Struggle & Repeated-Death Recovery:** Automatically eases enemy spawn pressure, attack cadence, projectile speed, and boss telegraph windows while granting post-respawn and post-retry breathing room so struggling players can learn and progress.
- **Defeated-Enemy Power-Up Drops & 3-Second Pickups:** Regular defeated enemies and heavy foes now reliably drop power-ups onto the field with notice effects, an exact 3-second collection window, blink/timer countdown feedback, and strict single-collection handling.
- **Performance & Bug Fixes:** Kept weapon sprites pre-baked at startup (zero per-frame allocations), updated shields so absorbed hits preserve equipped weapons, clamped dropped pickups safely inside playable bounds, and confirmed `v0.0.8` inside the CLI and in-game **NOTES** changelog viewer.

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
