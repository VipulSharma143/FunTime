<div align="center">

<img src="assets/funtime-banner.gif" alt="FunTime Pixel Emulator Banner" width="840" style="image-rendering: pixelated;" />

# FUNTIME — Retro Multi-Game CD Console Emulator

[![CI/CD Pipeline](https://github.com/VipulSharma143/FunTime/actions/workflows/ci-cd.yml/badge.svg)](https://github.com/VipulSharma143/FunTime/actions/workflows/ci-cd.yml)
![Engine](https://img.shields.io/badge/Engine-Pure_Rust-e8453c?style=for-the-badge&logo=rust&logoColor=white)
![Player Mode](https://img.shields.io/badge/Mode-1P_Now_·_Multiplayer_Soon-4de2ff?style=for-the-badge&labelColor=0e0b1c)
![Platforms](https://img.shields.io/badge/Platforms-Win_·_Linux_·_macOS_·_Android_·_Web_·_TUI-ffe45c?style=for-the-badge&labelColor=0e0b1c)

**FunTime** is a pure-Rust retro **CD / Cartridge Arcade Emulator (`PIXEL-CD SYSTEM v1.0`)** built around a custom `480x270` software rasterizer, procedural FM/chiptune audio synthesizer, spinning CD launcher deck, and pluggable multi-game architecture.

**Single-Player playable today across 6 platforms · Local Co-Op / Versus & Netplay Multiplayer planned next!**

</div>

---

## Live System Boot & CD Player Deck

Turn on **FunTime** to experience a CRT BIOS power-on sequence followed by an interactive **CD Player Deck** where you swap spinning discs, preview track telemetry & VFD spectrum bars, and launch any installed game.

<div align="center">
  <img src="assets/funtime-boot-cd.gif" alt="FunTime Boot Screen and Spinning CD Player Deck" width="720" style="image-rendering: pixelated;" />
</div>

---

## Playable Game Discs (`Single-Player Today · Extensible Catalog`)

Every game implements the [`ArcadeGame`](pixel-raid-rust/crates/core/src/arcade.rs) trait and registers inside [`GAME_CATALOG`](pixel-raid-rust/crates/core/src/games/mod.rs). Switch discs anytime with **`◄ / ►`** in the CD Deck or press **`Tab`** / **`Backspace`** in-game to eject!

<table>
  <tr>
    <td width="50%" align="center">
      <h3>DISC 01 · PIXEL RAID</h3>
      <img src="assets/funtime-pixel-raid.gif" alt="Pixel Raid Contra-style gameplay with Bloom and Water Reflections" width="420" style="image-rendering: pixelated;" />
      <p>
        <b>Contra-Style Run &amp; Gun Platformer</b><br/>
        5-tier vertical bridges &amp; drop-through catwalks · 8-directional aiming (<code>↑/↓/←/→</code> + diagonals) · Pulse, Spread &amp; Laser weapons · Boss fights every 3rd stage · Dynamic Day/Sunset/Night, Rain/Snow, Real-Time Water Reflections, Ambient Occlusion &amp; Bloom.
      </p>
    </td>
    <td width="50%" align="center">
      <h3>DISC 02 · ASTRO VIPER</h3>
      <img src="assets/funtime-astro-viper.gif" alt="Astro Viper Retro Space Shooter gameplay" width="420" style="image-rendering: pixelated;" />
      <p>
        <b>Arcade Galactic Wave Shooter (Bonus Disc)</b><br/>
        Drifting nebula clouds &amp; ringed horizon · Escalating alien formations · Twin-laser &amp; energy shield pickups · Demonstrates plug-and-play multi-game disc switching on Desktop, Android, Web &amp; TUI.
      </p>
    </td>
  </tr>
</table>

---

## Platform Matrix & Roadmap

| Platform | Target / Format | Status | Multiplayer Roadmap |
| :--- | :--- | :--- | :--- |
| **Windows** | `pixel-raid.exe` / `pixel-raid-app.exe` (Desktop GUI) | Ready (1-Player) | Local Shared-Keyboard Co-Op + LAN/Netplay Planned |
| **Linux** | `pixel-raid` / `pixel-raid-app` (X11/OpenGL/ALSA) | Ready (1-Player) | Local Co-Op + LAN/Netplay Planned |
| **macOS** | Native macOS Binary (built via CI/Cargo) | Ready (1-Player) | Local Co-Op + LAN/Netplay Planned |
| **Android** | Signed/Debug `.apk` (`arm64-v8a`, `armeabi-v7a`, `x86_64`) | Ready (1-Player + Touch D-Pad) | Bluetooth Gamepad + Wi-Fi Co-Op Planned |
| **Web (WASM)** | `wasm32-unknown-unknown` + HTML5 Canvas | Ready (1-Player in Browser) | WebRTC Peer-to-Peer Co-Op Planned |
| **Terminal TUI** | `pixel-raid --terminal` (`24-bit` RGB ANSI half-blocks) | Ready (1-Player over CLI/SSH) | Turn/Relay Lobby Planned |

> **Multiplayer Vision:** Right now **FunTime** focuses on polished **1-Player** arcade gameplay. Next milestones expand `InputState` into `InputState[MAX_PLAYERS]` (`Player 1` + `Player 2` shared keyboard / controller split, plus lightweight rollback/state-sync netplay inside `pixel_raid_core`).

---

## Controls

### Pixel Raid (`Disc 01`) & Universal Shortcuts
| Action | Desktop / Web Keyboard | Terminal TUI | Android Touch |
| :--- | :--- | :--- | :--- |
| **Run / Move** | `A` / `D` or `←` / `→` | `A` / `D` or `←` / `→` | Left Touch `←` / `→` |
| **8-Way Contra Aim** | `W`/`S` or `↑`/`↓` (+ `←`/`→` for diagonals!) | `W`/`S` or `↑`/`↓` (+ `←`/`→`) | Touch `↑` / `↓` + `←` / `→` |
| **Jump** | `Space` / `K` | `Space` / `K` | `JUMP` Pad |
| **Drop Down Bridge** | `↓ + Space` (or tap `↓` cleanly on platform) | `↓ + Space` | `↓ + JUMP` |
| **Fire Weapon** | `J` / `Z` / `X` / `Shift` | `J` / `Z` / `X` / `C` (Auto-Fire toggle) | `FIRE` Pad |
| **Pause / GFX / Mute** | `Esc`/`P` · `G` (Graphics) · `M` (Mute) · `F11` | `Esc`/`P` · `G` · `M` · `Q` (Quit) | HUD `GFX` / `=` / `M` |
| **CD Deck / Eject** | `Tab` / `Backspace` or **CD PLAYER** button | `Tab` / `Backspace` | **CD PLAYER** button |

### Boot Screen & CD Player Deck
- `Enter` / `Space` / Tap during **Boot Screen** skips straight to the **CD Player**.
- `←` / `→` / `A` / `D` or clicking slot pills switches between discs (`Disc 01`, `Disc 02`, ...).
- `Enter` / `Space` or clicking **PLAY DISC ▶** / clicking the spinning CD launches that game.

---

## Quick Start (Run Any Version Locally)

### Using Global CLI Commands (After Install)
```powershell
pixel-raid                # Launch Desktop GUI (Boot Screen -> CD Player -> Games)
pixel-raid --terminal     # Play right inside your terminal (24-bit RGB TUI)
pixel-raid --web          # Serve & open WebAssembly build at http://127.0.0.1:4173/
```

### From Source (`pixel-raid-rust/`)
```powershell
# Windows Desktop / Terminal / Web / APK / Global Install
.\pixel-raid-rust\scripts\run-windows.ps1
.\pixel-raid-rust\scripts\run-terminal.ps1
.\pixel-raid-rust\scripts\run-web.ps1
.\pixel-raid-rust\scripts\build-apk.ps1
.\pixel-raid-rust\scripts\install-cli.ps1
```
```bash
# Linux / macOS
./pixel-raid-rust/scripts/run-linux.sh
./pixel-raid-rust/scripts/run-terminal.sh
./pixel-raid-rust/scripts/run-web.sh
./pixel-raid-rust/scripts/build-apk.sh
./pixel-raid-rust/scripts/install-cli.sh
```

---

## Adding Future Games to FunTime

**FunTime** is designed as a modular multi-game console host so adding your next game takes 3 steps:
1. Create `pixel-raid-rust/crates/core/src/games/my_game.rs` implementing [`ArcadeGame`](pixel-raid-rust/crates/core/src/arcade.rs).
2. Define `pub const DISC: DiscInfo` (disc colors, title, genre, summary) and `pub fn create(seed: u64, save: &SaveData) -> Box<dyn ArcadeGame>`.
3. Register `DiscEntry` in [`GAME_CATALOG`](pixel-raid-rust/crates/core/src/games/mod.rs) — your game automatically appears as a new spinning disc in the **CD Player Deck** and runs identically on **Windows, Linux, macOS, Android, Web, and Terminal TUI**!

---

## Automated Releases, Versioning & CI/CD

See [CHANGELOG.md](CHANGELOG.md) for user-friendly release notes (starting with **`v0.0.1`**).

- **Sync Version Everywhere:** Update [CHANGELOG.md](CHANGELOG.md) or run the version sync script so the version automatically appears on the Boot Screen, CD Player Deck, Pixel Raid Title, Terminal TUI, CLI (`pixel-raid --version`), and Android APK:
  ```powershell
  # Windows (reads CHANGELOG.md, or pass 0.0.2 to bump + sync)
  .\pixel-raid-rust\scripts\sync-version.ps1
  .\pixel-raid-rust\scripts\sync-version.ps1 0.0.2 -Notes "Added co-op mode and new stage."
  ```
  ```bash
  # Linux / macOS
  ./pixel-raid-rust/scripts/sync-version.sh
  ./pixel-raid-rust/scripts/sync-version.sh 0.0.2 "Added co-op mode and new stage."
  ```
- **Smart Release Gate ([`.github/workflows/ci-cd.yml`](.github/workflows/ci-cd.yml)):**
  - Committing code on an **already-released version** (e.g., staying on `0.0.1`) runs tests without overwriting the existing release or rebuilding setup packages.
  - Bumping `CHANGELOG.md` to a **new version** (e.g., `0.0.2`) and pushing to `main` automatically builds all setups (**Windows**, **Linux**, **macOS**, **Web WASM**, **Android APK**, and **Terminal TUI/CLI**), creates tag `v0.0.2`, and publishes a new **GitHub Release** with notes straight from `CHANGELOG.md`!
- **Optional Web Hosting ([`.github/workflows/web-pages.yml`](.github/workflows/web-pages.yml)):** Deploys the WASM web build to **GitHub Pages**.

---

## Repository Layout

- `pixel-raid-rust/` — **FunTime** Pure-Rust Emulator Workspace (`core`, `app`, `tui`, `launcher`, `web`, `android`, `scripts`)
- `retro-pixel-platformer-game/` — Original TypeScript/React web game preserved intact
- `assets/` — Animated showcase GIFs rendered directly from `pixel_raid_core` (`cargo run --example render_showcase`)
- `.github/workflows/` — Automated multi-platform CI/CD pipelines (`ci-cd.yml`, `web-pages.yml`)
