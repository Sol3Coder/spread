#!/usr/bin/env pwsh
# Build the release binary for Windows.
#
# `gpui` compiles its HLSL shaders at build time with the DirectX shader
# compiler (`fxc.exe`) from the Windows 10/11 SDK. That tool is not on PATH in
# a normal Rust MSVC setup, so this script locates it and exports
# `GPUI_FXC_PATH` before running cargo.
[CmdletBinding()]
param(
    # Optional Rust target triple, for example x86_64-pc-windows-msvc.
    [string]$Target
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

function Find-FxcCompiler {
    if ($env:GPUI_FXC_PATH -and (Test-Path -LiteralPath $env:GPUI_FXC_PATH)) {
        return $env:GPUI_FXC_PATH
    }

    $onPath = Get-Command 'fxc.exe' -ErrorAction SilentlyContinue
    if ($onPath) {
        return $onPath.Source
    }

    $programFilesX86 = [Environment]::GetEnvironmentVariable('ProgramFiles(x86)')
    if (-not $programFilesX86) {
        return $null
    }

    $kitsBin = Join-Path $programFilesX86 'Windows Kits/10/bin'
    if (-not (Test-Path -LiteralPath $kitsBin)) {
        return $null
    }

    # Prefer the newest installed SDK, matching how the SDK ships fxc.exe.
    $sdks = Get-ChildItem -LiteralPath $kitsBin -Directory | Sort-Object -Property Name -Descending
    foreach ($sdk in $sdks) {
        $candidate = Join-Path $sdk.FullName 'x64/fxc.exe'
        if (Test-Path -LiteralPath $candidate) {
            return $candidate
        }
    }

    return $null
}

$repoRoot = Split-Path -Parent $PSScriptRoot
Push-Location -LiteralPath $repoRoot
try {
    $fxc = Find-FxcCompiler
    if (-not $fxc) {
        throw @'
fxc.exe was not found.

gpui compiles its DirectX shaders during the build, which needs the DirectX
shader compiler from the Windows 10/11 SDK:

  1. Install the Windows SDK (the "Windows 10/11 SDK" workload in the Visual
     Studio Installer, or the standalone SDK installer).
  2. Either put fxc.exe on PATH, set GPUI_FXC_PATH to its full path, or re-run
     this script so it discovers the SDK automatically.
'@
    }

    Write-Host "Using fxc.exe: $fxc"
    $env:GPUI_FXC_PATH = $fxc

    $cargoArgs = @('build', '--release', '--locked')
    if ($Target) {
        $cargoArgs += @('--target', $Target)
    }

    & cargo @cargoArgs
    if ($LASTEXITCODE -ne 0) {
        throw "cargo build failed with exit code $LASTEXITCODE"
    }

    $exe = if ($Target) {
        Join-Path $repoRoot "target/$Target/release/spread.exe"
    } else {
        Join-Path $repoRoot 'target/release/spread.exe'
    }
    $info = Get-Item -LiteralPath $exe
    $version = $info.VersionInfo.FileVersion
    Write-Host ''
    Write-Host "Built $($info.FullName) ($([math]::Round($info.Length / 1MB, 1)) MB, version $version)"
}
finally {
    Pop-Location
}
