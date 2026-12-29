param(
    [switch]$NoAudio,
    [switch]$BuildOnly
)
. "$PSScriptRoot\_env.ps1"
Initialize-WindowsToolchain
Push-Location $Script:RootDir
try {
    if ($BuildOnly) {
        cargo build --release -p pixel_raid_tui --bin pixel-raid-tui
        exit $LASTEXITCODE
    }
    if ($NoAudio) {
        cargo run --release -p pixel_raid_tui --bin pixel-raid-tui -- --no-audio
    } else {
        cargo run --release -p pixel_raid_tui --bin pixel-raid-tui
    }
    exit $LASTEXITCODE
} finally {
    Pop-Location
}
