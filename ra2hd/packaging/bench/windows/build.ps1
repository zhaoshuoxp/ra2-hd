# Phase 2 benchmark: build the VERA20K measurement build (RA2 HD fork,
# branch ra2hd/phase1, 38d4c420a) for this machine. Takes 10-30 minutes the first time.
# powershell -ExecutionPolicy Bypass -File windows\build.ps1
$ErrorActionPreference = 'Stop'
$here = Split-Path -Parent $MyInvocation.MyCommand.Path
Push-Location (Join-Path $here 'vera20k-src')
try {
    & cargo build --release --bin vera20k
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed ($LASTEXITCODE)" }
    Copy-Item 'target\release\vera20k.exe' (Join-Path $here 'vera20k.exe') -Force
    Write-Host "Built: $(Join-Path $here 'vera20k.exe')"
} finally {
    Pop-Location
}
