$ErrorActionPreference = "Stop"

$RepoOwner = "VipulSharma143"
$RepoName = "FunTime"
$ManifestUrl = "https://github.com/$RepoOwner/$RepoName/releases/latest/download/manifest.json"

function Exit-FuntimeError([string]$Message) {
    Write-Error "Funtime Error: $Message"
    throw $Message
}

# 1. Detect Windows CPU architecture strictly
$archRaw = $env:PROCESSOR_ARCHITECTURE
try {
    $runtimeArch = [System.Runtime.InteropServices.RuntimeInformation]::OSArchitecture.ToString()
} catch {
    $runtimeArch = $archRaw
}

if ($runtimeArch -eq "X64" -or $archRaw -eq "AMD64") {
    $HostOs = "windows"
    $HostArch = "x64"
} else {
    Exit-FuntimeError "Unsupported Windows architecture '$runtimeArch' ($archRaw). Funtime currently provides precompiled binaries for 64-bit Windows (x64)."
}

# 2. Prepare separated user directories (never deletes user saves in DataDir)
$LocalApp = $env:LOCALAPPDATA
$RoamingApp = if ([string]::IsNullOrWhiteSpace($env:APPDATA)) { $LocalApp } else { $env:APPDATA }
$AppDir = Join-Path $LocalApp "Funtime\app"
$BinDir = Join-Path $LocalApp "Funtime\bin"
$DataDir = Join-Path $LocalApp "Funtime\data"
$ConfigDir = Join-Path $RoamingApp "Funtime\config"
$CacheDir = Join-Path $LocalApp "Funtime\cache\downloads"
$TmpDir = Join-Path $LocalApp "Funtime\cache\tmp"
$LogsDir = Join-Path $LocalApp "Funtime\logs"
$StateFile = Join-Path $ConfigDir "install-state.json"

foreach ($d in @($AppDir, $BinDir, $DataDir, $ConfigDir, $CacheDir, $TmpDir, $LogsDir)) {
    if (-not (Test-Path $d)) {
        New-Item -ItemType Directory -Path $d -Force | Out-Null
    }
}

[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

function Invoke-SafeDownload([string]$Url, [string]$DestPath) {
    if (-not $Url.StartsWith("https://")) {
        Exit-FuntimeError "Refusing non-HTTPS URL: $Url"
    }
    $part = "$DestPath.part"
    if (Test-Path $part) { Remove-Item $part -Force -ErrorAction SilentlyContinue }
    try {
        $ProgressPreference = 'SilentlyContinue'
        Invoke-WebRequest -UseBasicParsing -Uri $Url -OutFile $part -Headers @{ "User-Agent" = "Funtime-Installer/1.0" } -TimeoutSec 180
    } catch {
        Remove-Item $part -Force -ErrorAction SilentlyContinue
        $msg = $_.Exception.Message
        if ($msg -match "403|429") {
            Exit-FuntimeError "GitHub rate-limited the download request. Wait a minute and retry. ($msg)"
        } elseif ($msg -match "404") {
            Exit-FuntimeError "No published release manifest was found at $Url yet."
        } else {
            Exit-FuntimeError "Failed downloading ${Url}: $msg"
        }
    }
    if (-not (Test-Path $part) -or ((Get-Item $part).Length -le 0)) {
        Remove-Item $part -Force -ErrorAction SilentlyContinue
        Exit-FuntimeError "Downloaded file from $Url was empty."
    }
    if (Test-Path $DestPath) { Remove-Item $DestPath -Force }
    Move-Item -Path $part -Destination $DestPath -Force
}

Write-Host "Checking latest Funtime release for Windows ($HostArch)..."
$ManifestTmp = Join-Path $TmpDir "manifest.json"
Invoke-SafeDownload -Url $ManifestUrl -DestPath $ManifestTmp
$ManifestJson = [System.IO.File]::ReadAllText($ManifestTmp, [System.Text.Encoding]::UTF8)
Remove-Item $ManifestTmp -Force -ErrorAction SilentlyContinue
$Manifest = $ManifestJson | ConvertFrom-Json

if ($Manifest.product -ne "Funtime") {
    Exit-FuntimeError "Release manifest product mismatch (got '$($Manifest.product)')."
}

$Asset = $Manifest.assets | Where-Object { $_.os -eq $HostOs -and $_.arch -eq $HostArch -and $_.format -eq "portable-zip" } | Select-Object -First 1
if ($null -eq $Asset) {
    Exit-FuntimeError "Release $($Manifest.tag) does not contain a compatible Windows x64 portable package."
}

$ExpectedPrefix = "https://github.com/$RepoOwner/$RepoName/releases/download/"
if (-not $Asset.url.StartsWith($ExpectedPrefix)) {
    Exit-FuntimeError "Refusing untrusted download URL in manifest: $($Asset.url)"
}
$ExpectedSha = $Asset.sha256.Trim().ToLowerInvariant()
if ($ExpectedSha -notmatch '^[0-9a-f]{64}$') {
    Exit-FuntimeError "Invalid SHA-256 digest in release manifest for $($Asset.filename)."
}

# 3. Skip download if valid current installation already exists
$NeedInstall = $true
$GuiExe = Join-Path $AppDir "Funtime.exe"
$CliExe = Join-Path $BinDir "funtime.exe"
if ((Test-Path $StateFile) -and (Test-Path $GuiExe) -and (Test-Path $CliExe)) {
    try {
        $CurState = ([System.IO.File]::ReadAllText($StateFile, [System.Text.Encoding]::UTF8)) | ConvertFrom-Json
        if (($CurState.installed_version -eq $Manifest.version) -and ($CurState.sha256 -eq $ExpectedSha) -and ($env:FUNTIME_FORCE -ne "1")) {
            $NeedInstall = $false
            Write-Host "Funtime v$($Manifest.version) is already installed and verified."
        }
    } catch { }
}

if ($NeedInstall) {
    $ArchivePath = Join-Path $CacheDir $Asset.filename
    $HaveCached = $false
    if (Test-Path $ArchivePath) {
        $CachedSha = (Get-FileHash -Path $ArchivePath -Algorithm SHA256).Hash.ToLowerInvariant()
        if ($CachedSha -eq $ExpectedSha) {
            $HaveCached = $true
            Write-Host "Using verified cached archive: $($Asset.filename)"
        } else {
            Remove-Item $ArchivePath -Force
        }
    }

    if (-not $HaveCached) {
        Write-Host "Downloading $($Asset.filename) (v$($Manifest.version))..."
        Invoke-SafeDownload -Url $Asset.url -DestPath $ArchivePath
        $ActualSha = (Get-FileHash -Path $ArchivePath -Algorithm SHA256).Hash.ToLowerInvariant()
        if ($ActualSha -ne $ExpectedSha) {
            Remove-Item $ArchivePath -Force -ErrorAction SilentlyContinue
            Exit-FuntimeError "SHA-256 mismatch for $($Asset.filename)! Expected $ExpectedSha, got $ActualSha."
        }
    }
    Write-Host "Verified SHA-256: $ExpectedSha"

    # 4. Path-traversal-safe ZIP inspection and staged extraction
    Add-Type -AssemblyName System.IO.Compression
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $StageDir = Join-Path $TmpDir "stage"
    if (Test-Path $StageDir) { Remove-Item $StageDir -Recurse -Force }
    New-Item -ItemType Directory -Path $StageDir -Force | Out-Null

    $StageFull = [System.IO.Path]::GetFullPath($StageDir)
    $Zip = [System.IO.Compression.ZipFile]::OpenRead($ArchivePath)
    try {
        foreach ($entry in $Zip.Entries) {
            $name = $entry.FullName.Replace('/', [System.IO.Path]::DirectorySeparatorChar)
            if ($name.Contains("..") -or [System.IO.Path]::IsPathRooted($name)) {
                Exit-FuntimeError "Refusing unsafe ZIP entry path: $($entry.FullName)"
            }
            $destPath = [System.IO.Path]::GetFullPath((Join-Path $StageFull $name))
            if (-not $destPath.StartsWith($StageFull, [System.StringComparison]::OrdinalIgnoreCase)) {
                Exit-FuntimeError "Archive path escapes staging directory: $($entry.FullName)"
            }
            if ($entry.FullName.EndsWith("/") -or $entry.FullName.EndsWith("\")) {
                New-Item -ItemType Directory -Path $destPath -Force | Out-Null
            } else {
                $parent = Split-Path -Parent $destPath
                if (-not (Test-Path $parent)) { New-Item -ItemType Directory -Path $parent -Force | Out-Null }
                [System.IO.Compression.ZipFileExtensions]::ExtractToFile($entry, $destPath, $true)
            }
        }
    } finally {
        $Zip.Dispose()
    }

    $RunningGui = Get-Process -Name "Funtime" -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $GuiExe }
    if ($RunningGui) {
        Exit-FuntimeError "Funtime is currently running ($GuiExe). Close Funtime and re-run the installer."
    }

    $StagedGui = Join-Path $StageDir "Funtime.exe"
    $StagedCli = Join-Path $StageDir "bin\funtime.exe"
    if (-not (Test-Path $StagedCli)) { $StagedCli = Join-Path $StageDir "funtime.exe" }
    if (-not (Test-Path $StagedGui)) { Exit-FuntimeError "Archive missing Funtime.exe" }
    Copy-Item $StagedGui $GuiExe -Force

    if (Test-Path $StagedCli) {
        if (Test-Path $CliExe) {
            $OldCli = "$CliExe.old"
            Remove-Item $OldCli -Force -ErrorAction SilentlyContinue
            try { Rename-Item $CliExe $OldCli -Force -ErrorAction Stop } catch { }
        }
        Copy-Item $StagedCli $CliExe -Force
    }

    $StagedWeb = Join-Path $StageDir "web"
    if (Test-Path $StagedWeb) {
        $DestWeb = Join-Path $AppDir "web"
        if (Test-Path $DestWeb) { Remove-Item $DestWeb -Recurse -Force }
        Copy-Item $StagedWeb $DestWeb -Recurse -Force
    }

    # Add User PATH cleanly without duplicates
    $UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
    $Parts = @(); if ($UserPath) { $Parts = $UserPath.Split(';', [System.StringSplitOptions]::RemoveEmptyEntries) }
    $HasBin = $Parts | Where-Object { $_.TrimEnd('\') -ieq $BinDir.TrimEnd('\') }
    if (-not $HasBin) {
        $NewUserPath = if ($Parts.Count -gt 0) { ($Parts + $BinDir) -join ';' } else { $BinDir }
        [Environment]::SetEnvironmentVariable("Path", $NewUserPath, "User")
    }
    if (-not (($env:Path.Split(';') | Where-Object { $_.TrimEnd('\') -ieq $BinDir.TrimEnd('\') }))) {
        $env:Path = "$BinDir;$env:Path"
    }

    # Clean temp files and stale downloads while preserving DataDir
    Remove-Item $StageDir -Recurse -Force -ErrorAction SilentlyContinue
    Get-ChildItem $CacheDir -File | Where-Object { $_.Name -ne $Asset.filename } | Remove-Item -Force -ErrorAction SilentlyContinue

    $StateObj = [ordered]@{
        installed_version = $Manifest.version
        asset_filename    = $Asset.filename
        sha256            = $ExpectedSha
        os                = $HostOs
        arch              = $HostArch
        install_method    = "portable-script"
    } | ConvertTo-Json -Depth 3
    $Utf8NoBom = [System.Text.UTF8Encoding]::new($false)
    [System.IO.File]::WriteAllText($StateFile, $StateObj, $Utf8NoBom)

    $LogLine = "[$([DateTimeOffset]::UtcNow.ToUnixTimeSeconds())] Installed Funtime v$($Manifest.version) ($HostOs/$HostArch)"
    [System.IO.File]::AppendAllText((Join-Path $LogsDir "funtime.log"), "$LogLine`r`n", $Utf8NoBom)
    Write-Host "Installed Funtime v$($Manifest.version) successfully! Permanent command: funtime"
}

if ($env:FUNTIME_NO_LAUNCH -ne "1") {
    Write-Host "Launching Funtime..."
    Start-Process -FilePath $GuiExe -WorkingDirectory $AppDir
}
