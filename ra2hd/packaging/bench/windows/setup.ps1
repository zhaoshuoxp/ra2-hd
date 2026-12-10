# Phase 1 benchmark: one-time setup on Windows (x64).
# Installs, with winget: Rust (rustup, stable MSVC toolchain), Visual Studio
# 2022 Build Tools with the C++ workload (the linker Rust needs), and Node.js
# LTS (runs the RA2 HD harness and the result scripts).
# Run from an elevated PowerShell:  powershell -ExecutionPolicy Bypass -File windows\setup.ps1
$ErrorActionPreference = 'Stop'

function Install-Package($id, $extra) {
    Write-Host "== $id"
    $wargs = @('install', '--id', $id, '-e', '--accept-package-agreements', '--accept-source-agreements')
    if ($extra) { $wargs += $extra }
    & winget @wargs
    if ($LASTEXITCODE -ne 0 -and $LASTEXITCODE -ne -1978335189) {  # -1978335189: already installed
        Write-Warning "winget exited with $LASTEXITCODE for $id"
    }
}

if (-not (Get-Command winget -ErrorAction SilentlyContinue)) {
    throw 'winget is not available. Install "App Installer" from the Microsoft Store first.'
}
Install-Package 'Microsoft.VisualStudio.2022.BuildTools' @('--override',
    '--quiet --wait --norestart --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended')
Install-Package 'Rustlang.Rustup' $null
Install-Package 'OpenJS.NodeJS.LTS' $null

# Pick up the new PATH entries in this session.
$env:Path = [Environment]::GetEnvironmentVariable('Path', 'Machine') + ';' +
            [Environment]::GetEnvironmentVariable('Path', 'User')
& rustup default stable-x86_64-pc-windows-msvc
& rustc --version
& cargo --version
& node --version
Write-Host ''
Write-Host 'Setup done. Next: powershell -ExecutionPolicy Bypass -File windows\build.ps1'
