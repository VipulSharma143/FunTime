$ErrorActionPreference = "Stop"

$Script:RootDir = Split-Path -Parent $PSScriptRoot
if (Test-Path "$env:USERPROFILE\.cargo\bin") {
    $env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
}

function Initialize-WindowsToolchain {
    $vswhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
    $vsRoot = $null
    if (Test-Path $vswhere) {
        $vsRoot = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath 2>$null | Select-Object -First 1
    }
    if (-not $vsRoot) {
        foreach ($cand in @(
            "${env:ProgramFiles(x86)}\Microsoft Visual Studio\2022\BuildTools",
            "${env:ProgramFiles}\Microsoft Visual Studio\2022\Community",
            "${env:ProgramFiles}\Microsoft Visual Studio\2022\Professional",
            "${env:ProgramFiles}\Microsoft Visual Studio\2022\Enterprise"
        )) {
            if (Test-Path "$cand\VC\Tools\MSVC") { $vsRoot = $cand; break }
        }
    }
    if ($vsRoot -and (Test-Path "$vsRoot\VC\Tools\MSVC")) {
        $msvcVer = Get-ChildItem "$vsRoot\VC\Tools\MSVC" | Sort-Object Name -Descending | Select-Object -First 1
        if ($msvcVer) {
            $vcBin = "$($msvcVer.FullName)\bin\Hostx64\x64"
            $vcLib = "$($msvcVer.FullName)\lib\x64"
            if (Test-Path $vcBin) {
                $env:PATH = "$vcBin;$env:PATH"
            }
            $sdkBase = "${env:ProgramFiles(x86)}\Windows Kits\10\Lib"
            if (Test-Path $sdkBase) {
                $sdkVer = Get-ChildItem $sdkBase | Where-Object { Test-Path "$($_.FullName)\um\x64\kernel32.lib" } | Sort-Object Name -Descending | Select-Object -First 1
                if ($sdkVer) {
                    $env:LIB = "$vcLib;$($sdkVer.FullName)\um\x64;$($sdkVer.FullName)\ucrt\x64;$env:LIB"
                }
            }
        }
    }
}
