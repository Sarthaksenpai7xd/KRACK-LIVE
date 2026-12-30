param(
    [string]$OutDir = 'target\release'
)
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path "$PSScriptRoot\..\..").Path
Set-Location $root

$env:RUSTFLAGS = '-C target-feature=+crt-static'
New-Item -ItemType Directory -Path $OutDir -Force | Out-Null

Write-Host '=== Building KRACK release workspace (static CRT) ==='
cargo build --release --workspace
if ($LASTEXITCODE -ne 0) { throw 'Release workspace build failed' }
Write-Host 'RELEASE_BUILD_OK'
