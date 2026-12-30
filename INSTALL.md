# Installing & Updating Funtime

This guide is for **players (end users)**. You do **not** need Rust, Cargo, Node.js, Git, or any compiler to install or play **Funtime**.

All official downloads come from **[GitHub Releases](https://github.com/VipulSharma143/FunTime/releases)**.

---

## Quick Terminal Install (Windows, macOS, Linux)

### Windows (PowerShell)
Open PowerShell and run:
```powershell
irm https://raw.githubusercontent.com/VipulSharma143/FunTime/main/scripts/install.ps1 | iex
```
This downloads `Funtime-Windows-x64-Portable.zip`, verifies its SHA-256 checksum, extracts `Funtime.exe` into `%LOCALAPPDATA%\Funtime\app`, installs the permanent `funtime` command into `%LOCALAPPDATA%\Funtime\bin` (added to your User `PATH`), and launches Funtime. No administrator prompt is required.

### macOS & Linux (Bash)
Open Terminal and run:
```bash
curl -fsSL https://raw.githubusercontent.com/VipulSharma143/FunTime/main/scripts/install.sh | bash
```
- **macOS:** Detects Apple Silicon (`arm64`) or Intel (`x64`), verifies SHA-256, installs `Funtime.app` into `~/Applications/Funtime.app` and `funtime` into `~/.local/bin/funtime`, then launches Funtime.
- **Linux (`x64`):** Verifies SHA-256, installs into `~/.local/share/funtime/app` and `~/.local/bin/funtime`, creates `~/.local/share/applications/funtime.desktop`, and launches Funtime.

> Tip: If `~/.local/bin` is not yet in your shell `PATH`, add `export PATH="$HOME/.local/bin:$PATH"` to `~/.bashrc` or `~/.zshrc`.

---

## Platform Installers

### Windows (`x64`)
1. Download **`Funtime-Windows-x64-Setup.exe`** from GitHub Releases.
2. Double-click the installer:
   - Installs Funtime into `%LOCALAPPDATA%\Funtime\app` (per-user, no UAC prompt required).
   - Registers **Funtime** in the Start Menu and (optionally) Desktop shortcut.
   - Adds `funtime` CLI command to your User `PATH`.
   - Registers **Funtime** cleanly in **Windows Settings → Apps → Installed apps**.
3. Open **Funtime** from your Start Menu, Desktop shortcut, or run `funtime` in PowerShell / Command Prompt.

**Windows Portable Option:** Download `Funtime-Windows-x64-Portable.zip`, extract anywhere, and double-click `Funtime.exe`.

**SmartScreen Note:** If Windows Defender SmartScreen displays *"Windows protected your PC"* because the release executable is not Authenticode-signed with an EV certificate, click **More info → Run anyway** after verifying the `SHA256SUMS` hash.

---

### macOS (Apple Silicon `arm64` & Intel `x64`)
1. Download the DMG matching your Mac:
   - Apple Silicon (M1/M2/M3/M4): **`Funtime-macOS-AppleSilicon.dmg`**
   - Intel Mac: **`Funtime-macOS-Intel.dmg`**
2. Open the DMG and drag **`Funtime.app`** into **`Applications`**.
3. Launch **Funtime** from Finder, Launchpad, Spotlight, or the Dock.

**Gatekeeper Note (Unsigned Builds):** If an Apple Developer ID certificate is not configured in GitHub Secrets when a release is built, the DMG is unsigned/un-notarized. On first launch, macOS may block opening it from Finder — right-click (Control-click) `Funtime.app` in `Applications` → **Open**, or run:
```bash
xattr -dr com.apple.quarantine /Applications/Funtime.app
```

---

### Linux (`x64` — Ubuntu 22.04+, Debian 12+, Fedora, Arch)

#### Option A: AppImage (Portable Single File)
1. Download **`Funtime-Linux-x64.AppImage`**.
2. Make it executable and launch:
   ```bash
   chmod +x Funtime-Linux-x64.AppImage
   ./Funtime-Linux-x64.AppImage
   ```
   > On Ubuntu 22.04+/Debian without FUSE2 (`libfuse2`), run `./Funtime-Linux-x64.AppImage --appimage-extract-and-run` (or install `libfuse2t64` / `libfuse2`).

#### Option B: Debian / Ubuntu `.deb` Package
1. Download **`Funtime-Linux-x64.deb`**.
2. Install with `apt` (automatically resolves runtime libraries):
   ```bash
   sudo apt install ./Funtime-Linux-x64.deb
   ```
3. Launch **Funtime** from your desktop application menu or run `funtime` in a terminal.

Runtime libraries required on Linux desktop hosts: `libc6` (`GLIBC 2.35+`), `libasound2` (or `libasound2t64`), `libx11-6`, `libxi6`, `libxcursor1`, `libgl1`.

---

### Android (`.apk`, Android 7.0+)
1. On your Android device, open the **[Funtime GitHub Releases](https://github.com/VipulSharma143/FunTime/releases)** page.
2. Download **`Funtime-Android.apk`** (or **`Funtime-Android-debug.apk`** if release keystore secrets are not yet configured — see [RELEASE.md](RELEASE.md)).
3. Tap the downloaded `.apk`. When Android asks permission to install apps from your browser/file manager, allow **"Install unknown apps"** for that browser/manager, then tap **Install**.
4. Open **Funtime** from your Android home screen or app drawer.

---

## Updating Funtime

- **Permanent CLI / Portable Install:**
  ```bash
  funtime check-update
  funtime update
  ```
  Close any running Funtime window before running `funtime update` on Windows. Your save file is never touched.
- **Windows Setup Installer:** Download the newer `Funtime-Windows-x64-Setup.exe` and run it over the existing installation — upgrades preserve `%LOCALAPPDATA%\Funtime\data`.
- **Debian / Ubuntu `.deb`:** Download the newer `.deb` and run `sudo apt install ./Funtime-Linux-x64.deb`.
- **Android:** Install the newer APK signed with the same key cleanly over the existing app to keep app data. *(Note: switching from a debug-signed APK to a release-signed APK requires uninstalling the debug APK first.)*

---

## Uninstalling Funtime

Your game saves and settings are kept safe by default during uninstallation unless you explicitly purge them:

- **Terminal / Portable (`Windows`, `macOS`, `Linux`):**
  ```bash
  funtime uninstall
  ```
  To remove **save data and config** as well:
  ```bash
  funtime uninstall --purge-data
  ```
- **Windows Setup Installer:** Uninstall **Funtime** via **Windows Settings → Apps → Installed apps** (or run `funtime uninstall`). User save data remains in `%LOCALAPPDATA%\Funtime\data`.
- **macOS App Bundle:** Move `/Applications/Funtime.app` (or `~/Applications/Funtime.app`) to Trash, and optionally remove `~/.local/bin/funtime` and `~/Library/Application Support/Funtime/app` (keeping `~/Library/Application Support/Funtime/data` for saves).
- **Linux `.deb`:**
  ```bash
  sudo apt remove funtime
  ```
  Saves in `~/.local/share/funtime/data` remain intact.

---

## Troubleshooting

- **Command `funtime` not found after install:** Close and reopen your terminal so the updated `PATH` takes effect, or run:
  - Windows: `$env:LOCALAPPDATA\Funtime\bin\funtime.exe`
  - macOS/Linux: `~/.local/bin/funtime`
- **SHA-256 verification failed during download:** Delete cached partial files if any exist and retry `funtime update`; never run an archive whose SHA-256 fails verification.
- **Headless Linux / SSH without desktop display:** Run `funtime --terminal` to play Funtime's 24-bit RGB terminal mode right inside SSH!
- **Audio missing in Linux VM / container:** Run `funtime --terminal --no-audio` or install ALSA output backend packages (`alsa-utils` / PulseAudio/PipeWire ALSA plugin `pipewire-alsa`).
