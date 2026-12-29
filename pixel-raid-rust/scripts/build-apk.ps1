param(
    [switch]$Install,
    [switch]$Arm64Only
)
. "$PSScriptRoot\_env.ps1"
Initialize-WindowsToolchain

if (-not $env:ANDROID_HOME) {
    $cand = "$env:LOCALAPPDATA\Android\Sdk"
    if (Test-Path $cand) { $env:ANDROID_HOME = $cand }
}
if (-not $env:ANDROID_HOME -or -not (Test-Path $env:ANDROID_HOME)) {
    throw "ANDROID_HOME not found. Install Android SDK first."
}
if (-not $env:ANDROID_NDK_HOME) {
    $ndk = Get-ChildItem "$env:ANDROID_HOME\ndk" -ErrorAction SilentlyContinue | Sort-Object Name -Descending | Select-Object -First 1
    if ($ndk) { $env:ANDROID_NDK_HOME = $ndk.FullName }
}
if (-not $env:ANDROID_NDK_HOME) {
    throw "Android NDK not found under $($env:ANDROID_HOME)\ndk"
}
if (-not $env:JAVA_HOME) {
    $jdk = Get-ChildItem "C:\Program Files\Java" -Filter "jdk*" -ErrorAction SilentlyContinue | Sort-Object Name -Descending | Select-Object -First 1
    if ($jdk) { $env:JAVA_HOME = $jdk.FullName }
}
if (-not $env:JAVA_HOME) {
    throw "JAVA_HOME not found."
}

$gradleCmd = $null
$cand94 = Get-ChildItem "$env:USERPROFILE\.gradle\wrapper\dists\gradle-9.4.1-bin\*\gradle-9.4.1\bin\gradle.bat" -ErrorAction SilentlyContinue | Select-Object -First 1
if ($cand94) { $gradleCmd = $cand94.FullName }
if (-not $gradleCmd) {
    $gradleCmd = (Get-Command gradle -ErrorAction SilentlyContinue).Source
}
if (-not $gradleCmd) {
    $candGradle = Get-ChildItem "C:\Gradle\*\bin\gradle.bat" -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($candGradle) { $gradleCmd = $candGradle.FullName }
}
if (-not $gradleCmd) {
    throw "gradle not found. Install Gradle 9.4.1+ or add it to PATH."
}

Push-Location $Script:RootDir
try {
    $jniOut = Join-Path $Script:RootDir "android\app\src\main\jniLibs"
    New-Item -ItemType Directory -Force -Path $jniOut | Out-Null

    if ($Arm64Only) {
        cargo ndk -t arm64-v8a -o $jniOut build --release --lib -p pixel_raid_app
    } else {
        cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 -o $jniOut build --release --lib -p pixel_raid_app
    }
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

    $sdkEscaped = $env:ANDROID_HOME.Replace("\", "\\").Replace(":", "\:")
    Set-Content -Path (Join-Path $Script:RootDir "android\local.properties") -Value "sdk.dir=$sdkEscaped" -Encoding ASCII

    Push-Location (Join-Path $Script:RootDir "android")
    try {
        & $gradleCmd assembleDebug
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    } finally {
        Pop-Location
    }

    $apk = Join-Path $Script:RootDir "android\app\build\outputs\apk\debug\app-debug.apk"
    Write-Host "APK built successfully: $apk"

    if ($Install) {
        $adb = Join-Path $env:ANDROID_HOME "platform-tools\adb.exe"
        if (Test-Path $adb) {
            & $adb install -r $apk
            & $adb shell am start -n "com.pixelraid.game/.MainActivity"
        } else {
            Write-Warning "adb.exe not found under $($env:ANDROID_HOME)\platform-tools"
        }
    }
} finally {
    Pop-Location
}
