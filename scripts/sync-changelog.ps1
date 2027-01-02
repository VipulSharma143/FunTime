<#
.SYNOPSIS
    Detects changes in CHANGELOG.md and automatically syncs all Funtime version
    references, verifies the in-game changelog, and rebuilds the WebAssembly bundle.

.EXAMPLE
    .\scripts\sync-changelog.ps1
    Checks if CHANGELOG.md changed (or any target file is out of date) and runs
    the required updates automatically.

.EXAMPLE
    .\scripts\sync-changelog.ps1 -Watch
    Continuously watches CHANGELOG.md and syncs automatically on every save.

.EXAMPLE
    .\scripts\sync-changelog.ps1 -InstallHook
    Installs a Git pre-commit hook that automatically syncs & stages files whenever
    CHANGELOG.md is modified before a commit.
#>
param(
    [switch]$Force,
    [switch]$Check,
    [switch]$Watch,
    [switch]$InstallHook,
    [switch]$SkipTest,
    [switch]$SkipWasm,
    [switch]$IncludeCli,
    [switch]$Stage
)

$ErrorActionPreference = "Stop"

$RepoRoot = Split-Path -Parent $PSScriptRoot
$RustRoot = Join-Path $RepoRoot "Funtime"
$ChangelogPath = Join-Path $RepoRoot "CHANGELOG.md"
$CargoTomlPath = Join-Path $RustRoot "Cargo.toml"
$CargoLockPath = Join-Path $RustRoot "Cargo.lock"
$GradlePath = Join-Path $RustRoot "android\app\build.gradle"
$ReleaseMdPath = Join-Path $RepoRoot "RELEASE.md"
$InstallShPath = Join-Path $RepoRoot "scripts\install.sh"
$SyncVersionScript = Join-Path $RustRoot "scripts\sync-version.ps1"
$HashDir = Join-Path $RustRoot "target"
$HashStateFile = Join-Path $HashDir ".changelog-sync.sha256"

function Read-Utf8([string]$Path) {
    [System.IO.File]::ReadAllText($Path, [System.Text.Encoding]::UTF8)
}

function Write-Utf8NoBom([string]$Path, [string]$Text) {
    $parent = Split-Path -Parent $Path
    if (-not [string]::IsNullOrWhiteSpace($parent) -and -not (Test-Path $parent)) {
        New-Item -ItemType Directory -Path $parent -Force | Out-Null
    }
    $utf8 = [System.Text.UTF8Encoding]::new($false)
    [System.IO.File]::WriteAllText($Path, $Text, $utf8)
}

function Get-TopChangelogInfo {
    if (-not (Test-Path $ChangelogPath)) {
        throw "CHANGELOG.md not found at $ChangelogPath"
    }
    $text = Read-Utf8 $ChangelogPath
    $m = [regex]::Match($text, '(?m)^##\s+\[?v?(\d+\.\d+\.\d+)\]?')
    if (-not $m.Success) {
        throw "Could not find a version heading like '## [0.1.0] - YYYY-MM-DD' in CHANGELOG.md"
    }
    $ver = $m.Groups[1].Value
    $parts = $ver.Split('.')
    $verCode = ([int]$parts[0]) * 10000 + ([int]$parts[1]) * 100 + ([int]$parts[2])
    if ($verCode -lt 1) { $verCode = 1 }

    $sectionMatch = [regex]::Match($text, '(?ms)^##\s+\[?v?\d+\.\d+\.\d+\]?[^\r\n]*\r?\n(.*?)(?=^##\s+\[|\z)')
    $notesBody = if ($sectionMatch.Success) { $sectionMatch.Groups[1].Value } else { "" }
    $hash = (Get-FileHash -Path $ChangelogPath -Algorithm SHA256).Hash.ToLowerInvariant()

    [pscustomobject]@{
        Version     = $ver
        VersionCode = $verCode
        Hash        = $hash
        NotesBody   = $notesBody
    }
}

function Get-DriftReasons($Info) {
    $reasons = New-Object System.Collections.Generic.List[string]
    $ver = $Info.Version
    $verCode = $Info.VersionCode

    $cargoToml = Read-Utf8 $CargoTomlPath
    $cm = [regex]::Match($cargoToml, '(?ms)\[workspace\.package\]\s+version\s*=\s*"([^"]+)"')
    if (-not $cm.Success -or $cm.Groups[1].Value -ne $ver) {
        $cur = if ($cm.Success) { $cm.Groups[1].Value } else { "missing" }
        $reasons.Add("Funtime/Cargo.toml is at '$cur' (expected '$ver')")
    }

    if (Test-Path $GradlePath) {
        $gradle = Read-Utf8 $GradlePath
        $gmVer = [regex]::Match($gradle, '(?m)^\s*versionName\s+"([^"]+)"')
        $gmCode = [regex]::Match($gradle, '(?m)^\s*versionCode\s+(\d+)')
        if (-not $gmVer.Success -or $gmVer.Groups[1].Value -ne $ver) {
            $reasons.Add("Funtime/android/app/build.gradle versionName != '$ver'")
        }
        if (-not $gmCode.Success -or [int]$gmCode.Groups[1].Value -ne $verCode) {
            $reasons.Add("Funtime/android/app/build.gradle versionCode != $verCode")
        }
    }

    if (Test-Path $CargoLockPath) {
        $lock = Read-Utf8 $CargoLockPath
        foreach ($pkg in @("funtime_utilities", "funtime_common", "funtime_networking", "sector_raid", "astro_viper", "funtime_core", "pixel_raid_app", "pixel_raid_tui", "pixel_raid_launcher")) {
            $lm = [regex]::Match($lock, "(?ms)\[\[package\]\]\s+name\s*=\s*`"$pkg`"\s+version\s*=\s*`"([^`"]+)`"")
            if ($lm.Success -and $lm.Groups[1].Value -ne $ver) {
                $reasons.Add("Funtime/Cargo.lock crate '$pkg' is at '$($lm.Groups[1].Value)'")
                break
            }
        }
    }

    if (Test-Path $ReleaseMdPath) {
        $rel = Read-Utf8 $ReleaseMdPath
        $rm = [regex]::Matches($rel, 'sync-version\.(?:ps1|sh)\s+(\d+\.\d+\.\d+)')
        foreach ($m in $rm) {
            if ($m.Groups[1].Value -ne $ver) {
                $reasons.Add("RELEASE.md example references '$($m.Groups[1].Value)'")
                break
            }
        }
    }

    if (Test-Path $InstallShPath) {
        $ish = Read-Utf8 $InstallShPath
        $im = [regex]::Match($ish, '\[--version v(\d+\.\d+\.\d+)\]')
        if ($im.Success -and $im.Groups[1].Value -ne $ver) {
            $reasons.Add("scripts/install.sh help references 'v$($im.Groups[1].Value)'")
        }
    }

    $storedHash = if (Test-Path $HashStateFile) { (Read-Utf8 $HashStateFile).Trim().ToLowerInvariant() } else { "" }
    if ($storedHash -eq "") {
        $reasons.Add("No prior CHANGELOG.md sync snapshot recorded")
    } elseif ($storedHash -ne $Info.Hash) {
        $reasons.Add("CHANGELOG.md content changed since last sync")
    }

    if (Get-Command git -ErrorAction SilentlyContinue) {
        Push-Location $RepoRoot
        try {
            $gitDirty = & git status --porcelain -- CHANGELOG.md 2>$null
            if ($LASTEXITCODE -eq 0 -and -not [string]::IsNullOrWhiteSpace(($gitDirty -join "")) -and $storedHash -ne $Info.Hash) {
                if (-not ($reasons -contains "CHANGELOG.md content changed since last sync")) {
                    $reasons.Add("CHANGELOG.md has unsynced git edits")
                }
            }
        } finally {
            Pop-Location
        }
    }

    $reasons
}

function Initialize-ToolchainSafe {
    . (Join-Path $RustRoot "scripts\_env.ps1")
    Initialize-WindowsToolchain
    # Ensure MSVC link.exe takes precedence if msys64 is in PATH
    $env:PATH = (($env:PATH -split ';' | Where-Object { $_ -and $_ -notmatch 'msys64' }) -join ';')
}

function Warn-IfTechnicalNotes($Info) {
    $body = $Info.NotesBody
    if ([string]::IsNullOrWhiteSpace($body)) {
        Write-Warning "Top CHANGELOG entry [v$($Info.Version)] has an empty body. Add player-friendly notes!"
        return
    }
    $scrubbed = $body -replace '\b(WebAssembly|JavaScript|GitHub|AppImage|macOS|Android)\b', ''
    if ($scrubbed -cmatch '\b[A-Z][a-z]+[A-Z][A-Za-z0-9_]*\b' -or $scrubbed -cmatch '`[a-z_]+_[a-z_]+`') {
        Write-Host "  [tip] Top CHANGELOG entry may contain code identifiers; keep notes player-friendly where possible." -ForegroundColor Yellow
    }
}

function Invoke-ChangelogSync {
    $info = Get-TopChangelogInfo
    $reasons = Get-DriftReasons $info

    if ($Check) {
        if ($reasons.Count -eq 0) {
            Write-Host "[OK] CHANGELOG.md (v$($info.Version)) is in sync across all files." -ForegroundColor Green
            return
        }
        Write-Host "[OUT OF SYNC] CHANGELOG.md v$($info.Version) needs syncing:" -ForegroundColor Yellow
        foreach ($r in $reasons) { Write-Host "  - $r" -ForegroundColor Yellow }
        exit 1
    }

    if (-not $Force -and $reasons.Count -eq 0) {
        Write-Host "[OK] CHANGELOG.md has not changed; everything is already synced at v$($info.Version)." -ForegroundColor Cyan
        return
    }

    Write-Host "==> Detected CHANGELOG.md changes (target v$($info.Version)):" -ForegroundColor Cyan
    if ($Force -and $reasons.Count -eq 0) {
        Write-Host "  - Forced sync requested (-Force)"
    } else {
        foreach ($r in $reasons) { Write-Host "  - $r" }
    }
    Warn-IfTechnicalNotes $info

    Write-Host "`n[1/3] Syncing version & docs..." -ForegroundColor Cyan
    & $SyncVersionScript
    if ($LASTEXITCODE -ne 0) {
        throw "sync-version.ps1 exited with $LASTEXITCODE"
    }

    if (-not $SkipTest -or -not $SkipWasm -or $IncludeCli) {
        Initialize-ToolchainSafe
    }

    Push-Location $RustRoot
    try {
        if (-not $SkipTest) {
            Write-Host "`n[2/3] Verifying in-game CHANGELOG & APP_VERSION match..." -ForegroundColor Cyan
            & cargo test -p funtime_core tests::test_in_game_changelog_matches_app_version --quiet
            if ($LASTEXITCODE -ne 0) {
                throw "In-game changelog check failed with exit code $LASTEXITCODE"
            }
            Write-Host "  - Verified in-game NOTES viewer and APP_VERSION match v$($info.Version)"
        } else {
            Write-Host "`n[2/3] Skipping cargo changelog verification (-SkipTest)"
        }

        if (-not $SkipWasm) {
            $targets = ((& rustup target list --installed) 2>$null) -join "`n"
            if ($targets -match 'wasm32-unknown-unknown') {
                Write-Host "`n[3/3] Rebuilding WebAssembly bundle (bakes updated CHANGELOG.md)..." -ForegroundColor Cyan
                & cargo build -p pixel_raid_app --bin pixel-raid-app --target wasm32-unknown-unknown --release --quiet
                if ($LASTEXITCODE -ne 0) {
                    throw "WASM build failed with exit code $LASTEXITCODE"
                }
                $wasmSrc = Join-Path $RustRoot "target\wasm32-unknown-unknown\release\pixel-raid-app.wasm"
                $wasmDst = Join-Path $RustRoot "web\pixel_raid_app.wasm"
                Copy-Item $wasmSrc $wasmDst -Force
                Write-Host "  - Updated Funtime/web/pixel_raid_app.wasm"
            } else {
                Write-Host "`n[3/3] Skipping WebAssembly rebuild (target 'wasm32-unknown-unknown' not installed)" -ForegroundColor Yellow
            }
        } else {
            Write-Host "`n[3/3] Skipping WebAssembly rebuild (-SkipWasm)"
        }

        if ($IncludeCli) {
            Write-Host "`n[+] Rebuilding native 'funtime' launcher CLI..." -ForegroundColor Cyan
            & cargo build --release -p pixel_raid_launcher --bin funtime --quiet
            if ($LASTEXITCODE -ne 0) {
                throw "Launcher CLI build failed with exit code $LASTEXITCODE"
            }
        }
    } finally {
        Pop-Location
    }

    Write-Utf8NoBom $HashStateFile $info.Hash

    if ($Stage -and (Get-Command git -ErrorAction SilentlyContinue)) {
        Push-Location $RepoRoot
        try {
            $stageFiles = @(
                "CHANGELOG.md",
                "RELEASE.md",
                "scripts/install.sh",
                "Funtime/Cargo.toml",
                "Funtime/Cargo.lock",
                "Funtime/android/app/build.gradle",
                "Funtime/web/pixel_raid_app.wasm"
            ) | Where-Object { Test-Path (Join-Path $RepoRoot $_) }
            & git add -- @stageFiles
            Write-Host "  - Staged synced files in git"
        } finally {
            Pop-Location
        }
    }

    Write-Host "`n[DONE] v$($info.Version) is synced and ready." -ForegroundColor Green
}

function Install-GitHook {
    $gitDir = Join-Path $RepoRoot ".git"
    if (-not (Test-Path $gitDir)) {
        throw ".git directory not found at $gitDir"
    }
    $hooksDir = Join-Path $gitDir "hooks"
    if (-not (Test-Path $hooksDir)) {
        New-Item -ItemType Directory -Path $hooksDir -Force | Out-Null
    }
    $hookPath = Join-Path $hooksDir "pre-commit"
    $hookContent = @"
#!/usr/bin/env sh
set -eu
if git diff --cached --name-only | grep -qx 'CHANGELOG.md'; then
  echo "[funtime] CHANGELOG.md changed in staged commit -> syncing versions & assets..."
  if command -v pwsh >/dev/null 2>&1; then
    pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/sync-changelog.ps1 -Stage
  elif command -v powershell.exe >/dev/null 2>&1; then
    powershell.exe -NoProfile -ExecutionPolicy Bypass -File scripts/sync-changelog.ps1 -Stage
  else
    bash scripts/sync-changelog.sh --stage
  fi
fi
"@
    $hookContent = $hookContent -replace "`r`n", "`n"
    try {
        Write-Utf8NoBom $hookPath $hookContent
        Write-Host "[OK] Installed pre-commit hook at .git/hooks/pre-commit" -ForegroundColor Green
        Write-Host "Whenever you stage CHANGELOG.md and commit, all dependent files & WASM sync automatically."
    } catch {
        throw "Could not write '$hookPath' ($($_.Exception.Message)). Re-run -InstallHook from your regular terminal."
    }
}

if ($InstallHook) {
    Install-GitHook
    exit 0
}

if ($Watch) {
    Write-Host "Watching CHANGELOG.md for saves (Ctrl+C to stop)..." -ForegroundColor Cyan
    Invoke-ChangelogSync
    $lastHash = (Get-FileHash -Path $ChangelogPath -Algorithm SHA256).Hash.ToLowerInvariant()
    while ($true) {
        Start-Sleep -Milliseconds 900
        if (Test-Path $ChangelogPath) {
            $curHash = (Get-FileHash -Path $ChangelogPath -Algorithm SHA256).Hash.ToLowerInvariant()
            if ($curHash -ne $lastHash) {
                $lastHash = $curHash
                Write-Host "`n[Watch] Change detected in CHANGELOG.md..." -ForegroundColor Cyan
                try {
                    Invoke-ChangelogSync
                } catch {
                    Write-Host "[Watch Error] $_" -ForegroundColor Red
                }
            }
        }
    }
} else {
    Invoke-ChangelogSync
}
