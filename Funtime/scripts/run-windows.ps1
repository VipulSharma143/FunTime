param(
    [switch]$BuildOnly
)
. "$PSScriptRoot\_env.ps1"
Initialize-WindowsToolchain
Push-Location $Script:RootDir
try {
    if ($BuildOnly) {
        cargo build --release -p pixel_raid_app --bin pixel-raid-app
    } else {
        cargo run --release -p pixel_raid_app --bin pixel-raid-app
    }
    exit $LASTEXITCODE
} finally {
    Pop-Location
}
