. "$PSScriptRoot\_env.ps1"
Initialize-WindowsToolchain
Push-Location $Script:RootDir
try {
    cargo build --release --workspace
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

    cargo build -p pixel_raid_app --bin pixel-raid-app --target wasm32-unknown-unknown --release
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    Copy-Item "target\wasm32-unknown-unknown\release\pixel-raid-app.wasm" "web\pixel_raid_app.wasm" -Force

    $binDir = "$env:USERPROFILE\.cargo\bin"
    New-Item -ItemType Directory -Force -Path $binDir | Out-Null
    Copy-Item "target\release\pixel-raid-app.exe" (Join-Path $binDir "pixel-raid-app.exe") -Force
    Copy-Item "target\release\pixel-raid-tui.exe" (Join-Path $binDir "pixel-raid-tui.exe") -Force
    Copy-Item "target\release\pixel-raid.exe" (Join-Path $binDir "pixel-raid.exe") -Force

    Write-Host ""
    Write-Host "Installed global terminal commands to $binDir :"
    Write-Host "  pixel-raid              -> Opens Desktop GUI game"
    Write-Host "  pixel-raid --terminal   -> Opens Terminal TUI game right here"
    Write-Host "  pixel-raid --web        -> Serves & opens Web WASM game in browser"
    Write-Host "  pixel-raid-tui          -> Direct Terminal TUI game"
} finally {
    Pop-Location
}
