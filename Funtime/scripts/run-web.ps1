param(
    [switch]$BuildOnly
)
. "$PSScriptRoot\_env.ps1"
Initialize-WindowsToolchain
Push-Location $Script:RootDir
try {
    cargo build -p pixel_raid_app --bin pixel-raid-app --target wasm32-unknown-unknown --release
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    Copy-Item "target\wasm32-unknown-unknown\release\pixel-raid-app.wasm" "web\pixel_raid_app.wasm" -Force
    Write-Host "Built web\pixel_raid_app.wasm"
    if (-not $BuildOnly) {
        cargo run --release -p pixel_raid_launcher --bin pixel-raid -- --web
        exit $LASTEXITCODE
    }
} finally {
    Pop-Location
}
