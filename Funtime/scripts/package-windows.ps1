param(
    [string]$Version = "",
    [string]$OutDir = "",
    [switch]$SkipWeb,
    [switch]$SkipInstaller,
    [switch]$PortableZip
)

$ErrorActionPreference = "Stop"
$RustRoot = Split-Path -Parent $PSScriptRoot
$RepoRoot = Split-Path -Parent $RustRoot
. (Join-Path $PSScriptRoot "_env.ps1")
Initialize-WindowsToolchain

if ([string]::IsNullOrWhiteSpace($Version)) {
    $CargoToml = [System.IO.File]::ReadAllText((Join-Path $RustRoot "Cargo.toml"), [System.Text.Encoding]::UTF8)
    $m = [regex]::Match($CargoToml, '(?m)^version\s*=\s*"([^"]+)"')
    $Version = if ($m.Success) { $m.Groups[1].Value } else { "0.0.1" }
}
$Version = $Version.TrimStart("v", "V")

if ([string]::IsNullOrWhiteSpace($OutDir)) {
    $OutDir = Join-Path $RustRoot "dist"
}
$StageDir = Join-Path $OutDir "windows-stage"

Push-Location $RustRoot
try {
    Write-Host "==> Building Funtime v$Version for Windows x64..."
    $cargoArgs = @("build", "--release", "-p", "pixel_raid_app", "-p", "pixel_raid_launcher")
    if ($env:CARGO_NET_OFFLINE -eq "true") {
        $cargoArgs += "--offline"
    }
    & cargo @cargoArgs
    if ($LASTEXITCODE -ne 0) {
        throw "cargo build --release failed with exit code $LASTEXITCODE"
    }

    if (-not $SkipWeb) {
        $targets = (& rustup target list --installed) -join "`n"
        if ($targets -match "wasm32-unknown-unknown") {
            Write-Host "==> Building WebAssembly bundle..."
            $wasmArgs = @("build", "--release", "--target", "wasm32-unknown-unknown", "-p", "pixel_raid_app", "--bin", "pixel-raid-app")
            if ($env:CARGO_NET_OFFLINE -eq "true") { $wasmArgs += "--offline" }
            & cargo @wasmArgs
            if ($LASTEXITCODE -eq 0) {
                $wasmSrc = Join-Path $RustRoot "target\wasm32-unknown-unknown\release\pixel-raid-app.wasm"
                if (Test-Path $wasmSrc) {
                    Copy-Item $wasmSrc (Join-Path $RustRoot "web\pixel_raid_app.wasm") -Force
                }
            }
        }
    }

    if (Test-Path $StageDir) { Remove-Item $StageDir -Recurse -Force }
    New-Item -ItemType Directory -Path $StageDir -Force | Out-Null
    New-Item -ItemType Directory -Path $OutDir -Force | Out-Null

    $guiSrc = Join-Path $RustRoot "target\release\pixel-raid-app.exe"
    $cliSrc = Join-Path $RustRoot "target\release\funtime.exe"
    if (-not (Test-Path $guiSrc)) { throw "Missing built binary: $guiSrc" }
    if (-not (Test-Path $cliSrc)) { throw "Missing built binary: $cliSrc" }

    $StageBinDir = Join-Path $StageDir "bin"
    New-Item -ItemType Directory -Path $StageBinDir -Force | Out-Null
    Copy-Item $guiSrc (Join-Path $StageDir "Funtime.exe") -Force
    Copy-Item $cliSrc (Join-Path $StageBinDir "funtime.exe") -Force

    if ((Test-Path (Join-Path $RustRoot "web\index.html")) -and (Test-Path (Join-Path $RustRoot "web\pixel_raid_app.wasm"))) {
        $stageWeb = Join-Path $StageDir "web"
        New-Item -ItemType Directory -Path $stageWeb -Force | Out-Null
        Copy-Item (Join-Path $RustRoot "web\index.html") $stageWeb -Force
        Copy-Item (Join-Path $RustRoot "web\pixel_raid_app.wasm") $stageWeb -Force
        if (Test-Path (Join-Path $RustRoot "web\mq_js_bundle.js")) {
            Copy-Item (Join-Path $RustRoot "web\mq_js_bundle.js") $stageWeb -Force
        }
    }

    if ($PortableZip) {
        $portableZipPath = Join-Path $OutDir "Funtime-Windows-x64-Portable.zip"
        if (Test-Path $portableZipPath) { Remove-Item $portableZipPath -Force }

        Add-Type -AssemblyName System.IO.Compression
        Add-Type -AssemblyName System.IO.Compression.FileSystem
        $zip = [System.IO.Compression.ZipFile]::Open($portableZipPath, [System.IO.Compression.ZipArchiveMode]::Create)
        try {
            $stagePrefixLen = $StageDir.TrimEnd('\', '/').Length + 1
            Get-ChildItem -Path $StageDir -Recurse -File | ForEach-Object {
                $rel = $_.FullName.Substring($stagePrefixLen).Replace('\', '/')
                [System.IO.Compression.ZipFileExtensions]::CreateEntryFromFile(
                    $zip,
                    $_.FullName,
                    $rel,
                    [System.IO.Compression.CompressionLevel]::Optimal
                ) | Out-Null
            }
        } finally {
            $zip.Dispose()
        }
        Write-Host "Created optional portable package: $portableZipPath"
    }

    if (-not $SkipInstaller) {
        $iscc = $null
        $cmd = Get-Command "ISCC.exe" -ErrorAction SilentlyContinue
        if ($cmd) {
            $iscc = $cmd.Source
        } else {
            foreach ($cand in @(
                "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe",
                "$env:ProgramFiles\Inno Setup 6\ISCC.exe",
                "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe"
            )) {
                if (Test-Path $cand) { $iscc = $cand; break }
            }
        }

        if ($iscc) {
            $issPath = Join-Path $RustRoot "packaging\windows\funtime.iss"
            Write-Host "==> Compiling native installer with Inno Setup: $iscc"
            & $iscc `
                "/DMyAppVersion=$Version" `
                "/DStageDir=$StageDir" `
                "/DOutDir=$OutDir" `
                "/DRepoRoot=$RepoRoot" `
                $issPath
            if ($LASTEXITCODE -ne 0) {
                throw "Inno Setup ISCC.exe failed with exit code $LASTEXITCODE"
            }
            Write-Host "Created installer: $(Join-Path $OutDir 'Funtime-Windows-x64-Setup.exe')"
        } else {
            Write-Host "Note: Inno Setup (ISCC.exe) is not installed locally; Funtime-Windows-x64-Setup.exe is built automatically in GitHub Actions CI or when Inno Setup 6 is installed."
        }
    }
} finally {
    Pop-Location
}
