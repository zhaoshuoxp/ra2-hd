# Phase 2 (W5): the playable RA2 HD build on Windows, the counterpart of the
# macOS RA2HD.app. Assembles a folder that starts the game directly with the
# HD mod and keeps its settings, saves and logs between sessions:
#
#   RA2HD-Play\RA2HD.exe       the VERA20K build (windows\vera20k.exe)
#   RA2HD-Play\Mods\RA2HD      a junction to common\mods\RA2HD (no copy)
#   RA2HD-Play\config.toml     game folder, the HD mod, settings beside it
#   RA2HD-Play\VERA.INI        the first settings (as the macOS app's)
#   RA2HD-Play\RA2HD-Movies    a junction to RA2HD-Movies (the HD movies), if any
#
# config.toml and VERA.INI are written only when missing, so running this
# again after a new build replaces RA2HD.exe and keeps everything else.
# Builds windows\vera20k.exe first when it is missing (build.ps1).
#
#   powershell -ExecutionPolicy Bypass -File windows\playable.ps1
#   ... -GameDir "D:\Games\Yuri's Revenge"   another Yuri's Revenge folder
#                                            (default: common\yr)
#   ... -Out "D:\RA2HD-Play"                 another folder
#   ... -NoShortcut                          no desktop shortcut
param(
    [string]$GameDir = '',
    [string]$Out = '',
    [switch]$NoShortcut
)
$ErrorActionPreference = 'Stop'
$here = Split-Path -Parent $MyInvocation.MyCommand.Path
$root = Split-Path -Parent $here
if (-not $Out) { $Out = Join-Path $root 'RA2HD-Play' }
$mod = Join-Path $root 'common\mods\RA2HD'
if (-not (Test-Path (Join-Path $mod 'artmd.ini'))) { throw "No HD mod at $mod" }

$exe = Join-Path $here 'vera20k.exe'
if (-not (Test-Path $exe)) {
    Write-Host 'No windows\vera20k.exe yet: building it (10-30 minutes the first time).'
    & powershell -ExecutionPolicy Bypass -File (Join-Path $here 'build.ps1')
    if ($LASTEXITCODE -ne 0) { throw "build.ps1 failed ($LASTEXITCODE)" }
}

New-Item -ItemType Directory -Force $Out | Out-Null
$Out = (Resolve-Path $Out).Path
# Replace the program only once the copy is complete.
Copy-Item $exe (Join-Path $Out 'RA2HD.exe.new') -Force
Move-Item (Join-Path $Out 'RA2HD.exe.new') (Join-Path $Out 'RA2HD.exe') -Force

# The mod: a junction to the package's copy. A real folder there is the
# player's own and is left alone.
$mods = Join-Path $Out 'Mods'
New-Item -ItemType Directory -Force $mods | Out-Null
$link = Join-Path $mods 'RA2HD'
$item = Get-Item $link -ErrorAction SilentlyContinue
if ($item -and $item.LinkType -eq 'Junction') {
    if ($item.Target -ne $mod) {
        cmd /c rmdir "$link" | Out-Null
        New-Item -ItemType Junction -Path $link -Target $mod | Out-Null
        Write-Host "Mod link now $mod"
    }
} elseif ($item) {
    Write-Host "$link is a folder; kept"
} else {
    New-Item -ItemType Junction -Path $link -Target $mod | Out-Null
    Write-Host "Mod linked to $mod"
}

# Phase 3 (W3): the HD movie pack. The game finds a folder RA2HD-Movies
# beside it or in a parent folder; the play folder gets a junction to the
# package's copy, so another -Out folder finds it too.
$movies = Join-Path $root 'RA2HD-Movies'
$movieLink = Join-Path $Out 'RA2HD-Movies'
if ((Test-Path (Join-Path $movies 'manifest.json')) -and -not (Test-Path $movieLink)) {
    New-Item -ItemType Junction -Path $movieLink -Target $movies | Out-Null
    Write-Host "HD movies linked to $movies"
}

# Red Alert 2 mode mounts a mod's numbered archives as expandNN.mix, Yuri's
# Revenge as expandmdNN.mix: a hard link gives the packed 2x pictures the
# RA2 name too (no copy; Yuri's Revenge mode ignores it).
$yrMix = Join-Path $mod 'expandmd90.mix'
$ra2Mix = Join-Path $mod 'expand90.mix'
$have = Get-Item $ra2Mix -ErrorAction SilentlyContinue
$want = Get-Item $yrMix
if ($have -and ($have.Length -ne $want.Length -or $have.LastWriteTime -ne $want.LastWriteTime)) {
    Remove-Item $ra2Mix
    $have = $null
}
if (-not $have) {
    try {
        New-Item -ItemType HardLink -Path $ra2Mix -Target $yrMix | Out-Null
    } catch {
        Write-Warning "No hard link ($($_.Exception.Message)); copying expandmd90.mix instead"
        Copy-Item $yrMix $ra2Mix
    }
    Write-Host 'Red Alert 2 mode archive: expand90.mix'
}

# config.toml: the game folder, settings beside the program, the HD mod.
$config = Join-Path $Out 'config.toml'
if ($GameDir -or -not (Test-Path $config)) {
    if (-not $GameDir) { $GameDir = Join-Path $root 'common\yr' }
    if (-not (Test-Path (Join-Path $GameDir 'ra2md.mix'))) { throw "No Yuri's Revenge (ra2md.mix) in $GameDir" }
    $yr = (Resolve-Path $GameDir).Path -replace '\\', '/'
    if (Test-Path $config) {
        # Keep the player's other settings; only the game folder changes.
        $lines = Get-Content $config | ForEach-Object {
            if ($_ -match '^\s*ra2_dir\s*=') { "ra2_dir = `"$yr`"" } else { $_ }
        }
        $lines | Set-Content -Encoding ascii $config
        Write-Host "Game folder now $yr"
    } else {
        @('# RA2 HD fork: the playable build''s config (windows\playable.ps1).',
          '[paths]', "ra2_dir = `"$yr`"", 'settings_dir = "."', 'mod = "RA2HD"',
          '[ini]', 'profile = "yr"') | Set-Content -Encoding ascii $config
        Write-Host "First config.toml, game folder $yr"
    }
}

# VERA.INI: the macOS app's first settings (src/util/ra2hd_app.rs,
# FIRST_SETTINGS): HD art at 2x, the Widescreen Menus, the HD radar, VSync,
# an autosave every ten minutes, the original game's AI. Ares=Off as the
# benchmark runs: the package's game folder carries Ares.dll.
$settings = Join-Path $Out 'VERA.INI'
if (-not (Test-Path $settings)) {
    @('; RA2 HD fork: the playable build''s first settings (windows\playable.ps1).',
      '[VERA]', 'HdArt=yes', 'HdArtDensity=2', 'WideMainMenu=yes', 'HdRadar=yes', 'VSync=yes',
      'AutosaveMinutes=10', 'OriginalAI=yes', 'Ares=Off') | Set-Content -Encoding ascii $settings
    Write-Host 'First VERA.INI, HD art on'
}

if (-not $NoShortcut) {
    $desktop = [Environment]::GetFolderPath('Desktop')
    $shell = New-Object -ComObject WScript.Shell
    $shortcut = $shell.CreateShortcut((Join-Path $desktop 'RA2HD.lnk'))
    $shortcut.TargetPath = Join-Path $Out 'RA2HD.exe'
    $shortcut.WorkingDirectory = $Out
    $shortcut.Save()
    Write-Host "Desktop shortcut: $(Join-Path $desktop 'RA2HD.lnk')"
}
Write-Host ''
Write-Host "Ready: $(Join-Path $Out 'RA2HD.exe') (double-click it, or the desktop shortcut)."
