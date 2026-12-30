<div align="center">

<img src="assets/funtime-banner.gif" alt="Funtime Pixel Emulator Banner" width="840" style="image-rendering: pixelated;" />

# Funtime

[![CI/CD Pipeline](https://github.com/VipulSharma143/FunTime/actions/workflows/ci-cd.yml/badge.svg)](https://github.com/VipulSharma143/FunTime/actions/workflows/ci-cd.yml)
![Engine](https://img.shields.io/badge/Engine-Pure_Rust-e8453c?style=for-the-badge&logo=rust&logoColor=white)
![Player Mode](https://img.shields.io/badge/Mode-1P_Now_·_Multiplayer_Planned-4de2ff?style=for-the-badge&labelColor=0e0b1c)
![Platforms](https://img.shields.io/badge/Platforms-Windows_·_macOS_·_Linux_·_Android-ffe45c?style=for-the-badge&labelColor=0e0b1c)

**Funtime** is a pure-Rust retro **Multi-Game CD Arcade Emulator** built around a custom `480x270` software rasterizer, procedural FM/chiptune audio synthesizer, interactive spinning CD launcher deck, and pluggable arcade game catalog.

**Normal users do not need Rust, Cargo, Node.js, Git, or compilers.** Download a precompiled installer or run a single terminal command to launch Funtime immediately.

</div>

---

## Install & Play (End Users)

### Option 1: One-Command Terminal Launcher (Downloads Precompiled Binaries)

Detects your OS and CPU architecture automatically, fetches the latest verified release from [GitHub Releases](https://github.com/VipulSharma143/FunTime/releases), checks the **SHA-256 checksum**, installs user-locally without admin/sudo, and launches **Funtime**:

**Windows (PowerShell):**
```powershell
irm https://raw.githubusercontent.com/VipulSharma143/FunTime/main/scripts/install.ps1 | iex
```

**macOS & Linux (Terminal):**
```bash
curl -fsSL https://raw.githubusercontent.com/VipulSharma143/FunTime/main/scripts/install.sh | bash
```

### Option 2: Download Native Installers & Packages

Download precompiled packages directly from **[GitHub Releases](https://github.com/VipulSharma143/FunTime/releases)**:

| Platform | Architecture | Packages | Notes |
| :--- | :--- | :--- | :--- |
| **Windows** | `x64` | `Funtime-Windows-x64-Setup.exe`<br>`Funtime-Windows-x64-Portable.zip` | Native installer creates Start Menu & Desktop shortcuts and registers `funtime` CLI + Add/Remove Programs uninstaller. Portable ZIP runs without installation. |
| **macOS** | Apple Silicon (`arm64`)<br>Intel (`x64`) | `Funtime-macOS-AppleSilicon.dmg` (`-Portable.tar.gz`)<br>`Funtime-macOS-Intel.dmg` (`-Portable.tar.gz`) | Drag `Funtime.app` into `Applications`. Unsigned unless Apple Developer signing secrets are configured (see [INSTALL.md](INSTALL.md)). |
| **Linux** | `x64` (`Ubuntu 22.04+`) | `Funtime-Linux-x64.AppImage`<br>`Funtime-Linux-x64.deb`<br>`Funtime-Linux-x64-Portable.tar.gz` | AppImage runs cleanly with `chmod +x Funtime-Linux-x64.AppImage`. DEB integrates desktop icon, app launcher entry, and `/usr/bin/funtime`. |
| **Android** | `arm64-v8a`, `armeabi-v7a`, `x86_64` | `Funtime-Android.apk` (or `Funtime-Android-debug.apk` if unsigned keystore) | Install directly on Android 7.0+ with full touch controls. See [INSTALL.md](INSTALL.md) for unknown-sources prompt steps. |
| **Web (WASM)** | `wasm32` | `Funtime-Web-WASM.zip` | Static WebAssembly bundle served via `funtime --web` or GitHub Pages. |

Every release also publishes **`SHA256SUMS`** and **`manifest.json`** for automated cryptographic verification.

---

## Permanent `funtime` Terminal Command

Once installed via Setup or the one-command launcher, use `funtime` from any terminal:

```text
funtime                     Launch Funtime desktop application
funtime launch              Launch Funtime desktop application
funtime --terminal          Play inside this terminal (24-bit RGB ASCII/half-block mode)
funtime --web               Serve & open the WebAssembly version in your browser
funtime --no-audio          Mute terminal audio (combine with --terminal)
funtime version             Show installed version and user directory paths
funtime check-update        Check GitHub Releases for a newer version
funtime update              Download, verify SHA-256, and update while keeping save files
funtime uninstall           Remove application files & caches (preserves player saves)
funtime uninstall --purge-data   Remove everything including player saves
funtime help                Show command reference
```

---

## Live System Boot & CD Player Deck

<div align="center">
  <img src="assets/funtime-boot-cd.gif" alt="Funtime Boot Screen and Spinning CD Player Deck" width="720" style="image-rendering: pixelated;" />
</div>

## Playable Game Discs

<table>
  <tr>
    <td width="50%" align="center">
      <h3>DISC 01 · SECTOR RAID</h3>
      <img src="assets/funtime-pixel-raid.gif" alt="Sector Raid Run and Gun gameplay with Bloom and Water Reflections" width="420" style="image-rendering: pixelated;" />
      <p>
        <b>Run &amp; Gun Platformer</b><br/>
        Multi-tier vertical bridges &amp; drop-through catwalks (<code>↓ + Space</code>) · Full 8-directional aiming · Pulse, Spread &amp; Laser weapons · Boss encounters every 3rd stage · Dynamic Day/Sunset/Night skies, Rain/Snow weather &amp; Water Reflections.
      </p>
    </td>
    <td width="50%" align="center">
      <h3>DISC 02 · ASTRO VIPER</h3>
      <img src="assets/funtime-astro-viper.gif" alt="Astro Viper Space Shooter gameplay" width="420" style="image-rendering: pixelated;" />
      <p>
        <b>Arcade Galactic Wave Shooter</b><br/>
        Drifting nebula clouds &amp; ringed horizon · Escalating alien formations · Twin-laser &amp; energy shield pickups · Instant hot-swapping via the Funtime CD Deck.
      </p>
    </td>
  </tr>
</table>

---

## Controls

| Action | Desktop / Web Keyboard | Terminal Mode | Android Touch |
| :--- | :--- | :--- | :--- |
| **Move / Fly** | `A` / `D` or `←` / `→` *(Customizable)* | `A` / `D` or `←` / `→` *(Customizable)* | Virtual Analog Joystick |
| **8-Way Aim** | `W`/`S` or `↑`/`↓` (+ diagonals) | `W`/`S` or `↑`/`↓` (+ diagonals) | 360° -> 8-Way Thumb Joystick |
| **Jump** | `Space` / `K` *(Customizable)* | `Space` / `K` *(Customizable)* | Movable/Resizable `JUMP` Button |
| **Drop Down Bridge** | `↓ + Space` | `↓ + Space` | Stick Down + `JUMP` |
| **Fire Weapon** | `J` / `Z` / `X` / `Shift` *(Customizable)* | `J` / `Z` / `X` / `C` (Auto-Fire) | Movable/Resizable `FIRE` Button |
| **Pause / GFX / Mute** | `Esc`/`P` · `G` (Graphics) · `M` (Mute) · `F11` | `Esc`/`P` · `G` · `M` · `Q` (Quit) | HUD `GFX` / `=` / `M` |
| **CD Deck / Controls** | `Tab` (Eject) · `CONTROLS` button (`C`) | `Tab` · `CONTROLS` button | **CD PLAYER** · **⚙ CONTROLS** |

---

## Updates, Saves & Uninstallation

- **Save Data Location:** Your high scores and graphics/audio settings are stored separately from application executables and are **preserved across upgrades, reinstallations, cache cleanups, and default uninstalls**:
  - Windows: `%LOCALAPPDATA%\Funtime\data\save.json`
  - macOS: `~/Library/Application Support/Funtime/data/save.json`
  - Linux: `${XDG_DATA_HOME:-$HOME/.local/share}/funtime/data/save.json`
  *(Existing saves from earlier `PixelRaid` / `pixel-raid` folders are migrated automatically.)*
- **Updating & Uninstalling:** See [INSTALL.md](INSTALL.md) for platform-specific update, uninstall, and troubleshooting instructions.

---

## Documentation Index

- **[INSTALL.md](INSTALL.md)** — Detailed end-user install, update, APK installation, uninstall, and troubleshooting guide.
- **[DEVELOPMENT.md](DEVELOPMENT.md)** — Developer prerequisites, building from source, running tests, and adding new game discs.
- **[RELEASE.md](RELEASE.md)** — Release workflow, `CHANGELOG.md` gate, GitHub Actions CI/CD, and signing secrets configuration.
- **[CHANGELOG.md](CHANGELOG.md)** — User-facing release history.
