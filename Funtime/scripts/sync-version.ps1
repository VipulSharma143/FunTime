param(
    [Parameter(Position = 0)]
    [string]$Bump = "",
    [string]$Notes = "Gameplay improvements and fixes.",
    [switch]$Rebuild
)

$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$RustRoot = Split-Path -Parent $PSScriptRoot
$ChangelogPath = Join-Path $RepoRoot "CHANGELOG.md"
$CargoTomlPath = Join-Path $RustRoot "Cargo.toml"
$CargoLockPath = Join-Path $RustRoot "Cargo.lock"
$GradlePath = Join-Path $RustRoot "android\app\build.gradle"

$utf8NoBom = [System.Text.UTF8Encoding]::new($false)

function Read-Utf8([string]$Path) {
    [System.IO.File]::ReadAllText($Path, [System.Text.Encoding]::UTF8)
}

function Write-Utf8NoBom([string]$Path, [string]$Text) {
    [System.IO.File]::WriteAllText($Path, $Text, $utf8NoBom)
}

if (-not (Test-Path $ChangelogPath)) {
    throw "CHANGELOG.md not found at $ChangelogPath"
}

$changelog = Read-Utf8 $ChangelogPath

if ($Bump -ne "") {
    $cleanVer = $Bump.TrimStart("v", "V")
    if ($cleanVer -notmatch '^\d+\.\d+\.\d+$') {
        throw "Version must be semantic X.Y.Z (for example: 0.0.2). Got: $Bump"
    }
    if ($changelog -notmatch "(?m)^##\s+\[$([regex]::Escape($cleanVer))\]") {
        $today = Get-Date -Format "yyyy-MM-dd"
        $entry = "## [$cleanVer] - $today`r`n### Changed`r`n- $Notes`r`n"
        if ($changelog -match "(?ms)(^##\s+\[)") {
            $changelog = $changelog -replace "(?ms)(^##\s+\[)", "$entry`r`n`$1"
        } else {
            $changelog = $changelog.TrimEnd() + "`r`n`r`n$entry"
        }
        Write-Utf8NoBom $ChangelogPath $changelog
        Write-Host "Added v$cleanVer ($today) to CHANGELOG.md"
    } else {
        Write-Host "CHANGELOG.md already contains [$cleanVer]; syncing it."
    }
}

$m = [regex]::Match($changelog, '(?m)^##\s+\[?v?(\d+\.\d+\.\d+)\]?')
if (-not $m.Success) {
    throw "Could not find a version heading like '## [0.0.1] - YYYY-MM-DD' in CHANGELOG.md"
}
$ver = $m.Groups[1].Value
$parts = $ver.Split('.')
$verCode = ([int]$parts[0]) * 10000 + ([int]$parts[1]) * 100 + ([int]$parts[2])
if ($verCode -lt 1) { $verCode = 1 }

# Rewrite CHANGELOG without BOM if present
Write-Utf8NoBom $ChangelogPath $changelog

# 1. Sync Cargo.toml [workspace.package] version
$cargoToml = Read-Utf8 $CargoTomlPath
$cargoTomlUpdated = [regex]::Replace(
    $cargoToml,
    '(?ms)(\[workspace\.package\]\s+version\s*=\s*")[^"]+(")',
    "`${1}$ver`${2}"
)
Write-Utf8NoBom $CargoTomlPath $cargoTomlUpdated

# 2. Sync android/app/build.gradle versionCode & versionName
$gradle = Read-Utf8 $GradlePath
$gradle = [regex]::Replace($gradle, '(?m)^(\s*versionCode\s+)\d+', "`${1}$verCode")
$gradle = [regex]::Replace($gradle, '(?m)^(\s*versionName\s+")[^"]+(")', "`${1}$ver`${2}")
Write-Utf8NoBom $GradlePath $gradle

# 3. Sync local workspace crates inside Cargo.lock (preserves offline builds)
if (Test-Path $CargoLockPath) {
    $lock = Read-Utf8 $CargoLockPath
    foreach ($pkg in @("funtime_utilities", "funtime_common", "funtime_networking", "sector_raid", "astro_viper", "funtime_core", "pixel_raid_app", "pixel_raid_tui", "pixel_raid_launcher")) {
        $pattern = "(?ms)(\[\[package\]\]\s+name\s*=\s*`"$pkg`"\s+version\s*=\s*`")[^`"]+(`")"
        $lock = [regex]::Replace($lock, $pattern, "`${1}$ver`${2}")
    }
    Write-Utf8NoBom $CargoLockPath $lock
}

# 4. Sync version hints in RELEASE.md and scripts/install.sh
$ReleaseMdPath = Join-Path $RepoRoot "RELEASE.md"
if (Test-Path $ReleaseMdPath) {
    $rel = Read-Utf8 $ReleaseMdPath
    $rel = [regex]::Replace($rel, '(sync-version\.(?:ps1|sh)\s+)\d+\.\d+\.\d+', "`${1}$ver")
    Write-Utf8NoBom $ReleaseMdPath $rel
}

$InstallShPath = Join-Path $RepoRoot "scripts\install.sh"
if (Test-Path $InstallShPath) {
    $ish = Read-Utf8 $InstallShPath
    $ish = [regex]::Replace($ish, '(\[--version v)\d+\.\d+\.\d+(\])', "`${1}$ver`${2}")
    Write-Utf8NoBom $InstallShPath $ish
}

Write-Host "Synced Funtime version v$ver (Android versionCode=$verCode) across:"
Write-Host "  - CHANGELOG.md"
Write-Host "  - Funtime/Cargo.toml & Cargo.lock"
Write-Host "  - Funtime/android/app/build.gradle"
Write-Host "  - RELEASE.md & scripts/install.sh"
Write-Host "  - Compiled automatically into Boot Screen, CD Deck, Game UI, TUI, and funtime CLI"

if ($Rebuild) {
    & (Join-Path $PSScriptRoot "install-cli.ps1")
}
