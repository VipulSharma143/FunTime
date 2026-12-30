. "$PSScriptRoot\_env.ps1"
Initialize-WindowsToolchain
Push-Location $Script:RootDir
try {
    $offlineFlag = if ($env:CARGO_NET_OFFLINE -eq "true") { "--offline" } else { $null }
    if ($offlineFlag) {
        cargo build --release --workspace --offline
    } else {
        cargo build --release --workspace
    }
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

    if ($offlineFlag) {
        cargo build -p pixel_raid_app --bin pixel-raid-app --target wasm32-unknown-unknown --release --offline
    } else {
        cargo build -p pixel_raid_app --bin pixel-raid-app --target wasm32-unknown-unknown --release
    }
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    Copy-Item "target\wasm32-unknown-unknown\release\pixel-raid-app.wasm" "web\pixel_raid_app.wasm" -Force

    $binDir = "$env:USERPROFILE\.cargo\bin"
    New-Item -ItemType Directory -Force -Path $binDir | Out-Null
    Copy-Item "target\release\funtime.exe" (Join-Path $binDir "funtime.exe") -Force
    Copy-Item "target\release\pixel-raid-app.exe" (Join-Path $binDir "pixel-raid-app.exe") -Force
    Copy-Item "target\release\pixel-raid-tui.exe" (Join-Path $binDir "pixel-raid-tui.exe") -Force
    Copy-Item "target\release\pixel-raid.exe" (Join-Path $binDir "pixel-raid.exe") -Force

    Write-Host ""
    Write-Host "Installed developer commands to $binDir :"
    Write-Host "  funtime              -> Opens Funtime Desktop GUI"
    Write-Host "  funtime --terminal   -> Opens Funtime inside terminal (24-bit RGB)"
    Write-Host "  funtime --web        -> Serves & opens WebAssembly build in browser"
    Write-Host "  funtime version      -> Shows Funtime version & directories"
} finally {
    Pop-Location
}
