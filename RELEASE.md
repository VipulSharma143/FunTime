# Release & Distribution Guide

**Funtime** builds and distributes packages using **GitHub Actions** and **GitHub Releases**:
- [`.github/workflows/ci-cd.yml`](.github/workflows/ci-cd.yml): Immediately builds and publishes **Windows, Linux, Android APK, and Web** plus `SHA256SUMS` and `manifest.json`, and dispatches the macOS job asynchronously so macOS runner queue congestion never blocks other platforms.
- [`.github/workflows/macos-release.yml`](.github/workflows/macos-release.yml): Runs on `macos-latest`, validates Apple Silicon & Intel `.dmg`/`.app` builds, attaches them to the release (`--clobber`), and refreshes `SHA256SUMS` & `manifest.json`. Can also be retried manually anytime from the **Actions** tab.

---

## Version Sync & CHANGELOG Gate

`CHANGELOG.md` at the repository root is the single source of truth for releases:

1. Add a new version section at the top of `CHANGELOG.md` (or run `sync-version.ps1` / `sync-version.sh`), then run the automatic changelog sync script:
   ```powershell
   .\scripts\sync-changelog.ps1
   ```
   ```bash
   bash scripts/sync-changelog.sh
   ```
   Or watch `CHANGELOG.md` automatically on every save (`-Watch` / `--watch`) or install a Git pre-commit hook once (`-InstallHook` / `--install-hook`) so it runs and stages synced files automatically whenever `CHANGELOG.md` changes.

2. Manual bump helper (if you don't want to write the heading yourself):
   ```powershell
   .\Funtime\scripts\sync-version.ps1 0.1.1 -Notes "Summary of player-facing changes."
   ```
   ```bash
   bash Funtime/scripts/sync-version.sh 0.1.1 "Summary of player-facing changes."
   ```
3. When `CHANGELOG.md` changes, `sync-changelog` automatically updates and verifies:
   - `Funtime/Cargo.toml` (`[workspace.package].version`)
   - `Funtime/Cargo.lock` (local crate versions)
   - `Funtime/android/app/build.gradle` (`versionCode` & `versionName`)
   - `RELEASE.md` & `scripts/install.sh` version hints
   - `Funtime/web/pixel_raid_app.wasm` (rebuilds so Web builds show updated notes & version)
   - `tests::test_in_game_changelog_matches_app_version` (verifies in-game **NOTES** UI matches)
   - If `CHANGELOG.md` has not changed and everything matches, `sync-changelog` exits immediately with nothing to do.

3. Push to `main`:
   - If `v<version>` tag **already exists** on `origin`, CI validates tests (`test` job) and skips creating duplicate releases.
   - If `v<version>` tag is **new**, `ci-cd.yml` runs `build-web`, `build-windows`, `build-linux`, and `build-android`, generates `SHA256SUMS` and `manifest.json`, publishes **`Funtime v<version>`** right away, and dispatches `macos-release.yml` to attach macOS assets when ready.

---

## Published Release Assets

| Asset Filename | Platform / Arch | Validation in CI |
| :--- | :--- | :--- |
| `Funtime-Windows-x64-Setup.exe` | Windows x64 | Silent install (`/VERYSILENT`), Start Menu shortcut check, `funtime.exe version` / `help`, silent uninstall check |
| `Funtime-macOS-AppleSilicon.dmg` | macOS arm64 | `plutil -lint Info.plist`, `file` binary arch verify, `hdiutil verify` |
| `Funtime-macOS-Intel.dmg` | macOS x64 | `plutil -lint Info.plist`, `file` binary arch verify, `hdiutil verify` |
| `Funtime-Linux-x64.AppImage` | Linux x64 (Ubuntu 22.04 baseline) | `--appimage-extract-and-run version` execution test |
| `Funtime-Linux-x64.deb` | Linux x64 (`amd64`) | `sudo dpkg -i`, `/usr/bin/funtime version`, `.desktop`/icon checks, `sudo dpkg -r` |
| `Funtime.apk` *(or `Funtime-Android-debug.apk` if keystore secrets unset)* | Android (`arm64-v8a`, `armeabi-v7a`, `x86_64`) | `aapt2 dump badging` (`application-label:'Funtime'`), `apksigner verify --verbose`, NDK `.so` check |
| `SHA256SUMS` | All | Verified via `sha256sum -c SHA256SUMS` before release creation |
| `manifest.json` | All | Consumed by `scripts/install.sh`, `scripts/install.ps1`, and `funtime update` |

---

## Optional Signing Secrets (GitHub Repository Settings → Secrets and variables → Actions)

Never commit keystores, certificates, or passwords into the repository. Configure these GitHub Secrets to enable production signing:

### Android Production APK Signing (`Funtime.apk`)
If omitted, Android falls back to `Funtime-Android-debug.apk` (with `--release` native Rust libraries + Android's debug certificate so devices can still install & test). To produce production-signed **`Funtime.apk`** cleanly on every release:

1. Generate one permanent `.jks` keystore outside the git repo:
   ```powershell
   # Windows PowerShell (uses installed JDK keytool)
   keytool -genkey -v -keystore "$HOME\funtime-release.jks" -keyalg RSA -keysize 2048 -validity 10000 -alias funtime
   [Convert]::ToBase64String([IO.File]::ReadAllBytes("$HOME\funtime-release.jks")) | Set-Clipboard
   ```
   ```bash
   # macOS / Linux
   keytool -genkey -v -keystore ~/funtime-release.jks -keyalg RSA -keysize 2048 -validity 10000 -alias funtime
   base64 -w0 ~/funtime-release.jks   # (macOS: base64 -i ~/funtime-release.jks | tr -d '\n')
   ```
2. Add these 4 repository secrets under **Settings → Secrets and variables → Actions**:

| Secret Name | Value |
| :--- | :--- |
| `ANDROID_KEYSTORE_BASE64` | Base64 string copied above |
| `ANDROID_KEYSTORE_PASSWORD` | Keystore password you entered |
| `ANDROID_KEY_ALIAS` | `funtime` (matching `-alias`) |
| `ANDROID_KEY_PASSWORD` | Key password you entered |

> Keep the same keystore permanently for future releases so Android devices can upgrade in-place over previous versions.

### macOS Developer ID Signing & Notarization
If omitted, CI produces unsigned `Funtime.app` and `.dmg` packages and warns in build logs. Configure these secrets to enable `codesign` + `xcrun notarytool` + `xcrun stapler`:

| Secret Name | Value |
| :--- | :--- |
| `MACOS_SIGNING_CERT_P12` | Base64-encoded Developer ID Application `.p12` certificate |
| `MACOS_SIGNING_CERT_PASSWORD` | Password protecting the `.p12` certificate |
| `MACOS_SIGNING_IDENTITY` | Identity string, e.g. `Developer ID Application: Your Name (TEAMID)` |
| `APPLE_ID` | Apple Developer email (optional, enables notarization) |
| `APPLE_APP_PASSWORD` | App-specific password for `notarytool` |
| `APPLE_TEAM_ID` | 10-character Apple Developer Team ID |
