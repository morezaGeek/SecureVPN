<#
.SYNOPSIS
    Builds the Secure VPN modern frameless Windows installer by compiling the Tauri NSIS
    payload and packing it into the custom WebView2 Setup executable with SHA-256 verification.
#>
param(
    [switch]$SkipTauriBuild,
    [string]$OutPath
)

$ErrorActionPreference = 'Stop'
$appRoot = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
$workspaceRoot = [IO.Path]::GetFullPath((Join-Path $appRoot '..'))
$pkg = Get-Content (Join-Path $appRoot 'package.json') -Raw | ConvertFrom-Json
$version = [string]$pkg.version

if (-not $OutPath) {
    $OutPath = Join-Path $workspaceRoot "scratch\SecureVPN-v$version-Setup.exe"
}

Write-Host "=== Building Secure VPN v$version Modern Installer ===" -ForegroundColor Cyan

if (-not $SkipTauriBuild) {
    Write-Host "[1/3] Building Tauri app & NSIS payload..." -ForegroundColor Yellow
    Push-Location $appRoot
    try {
        & npx.cmd tauri build --bundles nsis
        if ($LASTEXITCODE -ne 0) { throw "Tauri NSIS build failed with exit code $LASTEXITCODE" }
    } finally {
        Pop-Location
    }
}

$nsisPayload = Join-Path $appRoot "src-tauri\target\release\bundle\nsis\Secure VPN_${version}_x64-setup.exe"
if (-not (Test-Path -LiteralPath $nsisPayload)) {
    throw "NSIS payload not found at: $nsisPayload"
}

Write-Host "[2/3] Compiling frameless custom installer UI..." -ForegroundColor Yellow
$installerUiDir = Join-Path $appRoot 'installer-ui'
Push-Location $installerUiDir
try {
    & cargo build --release
    if ($LASTEXITCODE -ne 0) { throw "installer-ui cargo build failed with exit code $LASTEXITCODE" }
} finally {
    Pop-Location
}

$stubExe = Join-Path $installerUiDir 'target\release\secure-vpn-setup.exe'
if (-not (Test-Path -LiteralPath $stubExe)) {
    throw "Stub executable not found at: $stubExe"
}

Write-Host "[3/3] Packing single-file Setup EXE with SHA-256 footer..." -ForegroundColor Yellow
$outDir = Split-Path -Parent $OutPath
New-Item -ItemType Directory -Force -Path $outDir | Out-Null

$sha256Alg = [System.Security.Cryptography.SHA256]::Create()
$payloadStream = [System.IO.File]::OpenRead($nsisPayload)
try {
    $payloadDigest = $sha256Alg.ComputeHash($payloadStream)
    $payloadLen = [uint64]$payloadStream.Length
} finally {
    $payloadStream.Dispose()
    $sha256Alg.Dispose()
}

$outStream = [System.IO.File]::Create($OutPath)
try {
    $stubStream = [System.IO.File]::OpenRead($stubExe)
    try { $stubStream.CopyTo($outStream) } finally { $stubStream.Dispose() }

    $pStream = [System.IO.File]::OpenRead($nsisPayload)
    try { $pStream.CopyTo($outStream) } finally { $pStream.Dispose() }

    # 48-byte footer: [32-byte SHA-256][u64 LE length][8-byte MAGIC "SVPNSET1"]
    $outStream.Write($payloadDigest, 0, 32)
    $lenBytes = [BitConverter]::GetBytes($payloadLen)
    $outStream.Write($lenBytes, 0, 8)
    $magicBytes = [System.Text.Encoding]::ASCII.GetBytes('SVPNSET1')
    $outStream.Write($magicBytes, 0, 8)
    $outStream.Flush()
} finally {
    $outStream.Dispose()
}

$finalInfo = Get-Item -LiteralPath $OutPath
$finalHash = (Get-FileHash -LiteralPath $OutPath -Algorithm SHA256).Hash.ToLowerInvariant()
Write-Host ""
Write-Host "SUCCESS: Built $OutPath" -ForegroundColor Green
Write-Host "  Size   : $($finalInfo.Length) bytes ($([Math]::Round($finalInfo.Length / 1MB, 2)) MB)"
Write-Host "  SHA256 : $finalHash"
