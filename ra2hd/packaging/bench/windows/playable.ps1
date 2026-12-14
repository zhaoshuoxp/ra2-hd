# Saved as UTF-8 with a BOM: Windows PowerShell 5.1 reads a script without
# one in the system code page, and the dialogs carry Chinese text.
# Phase 2 (W5): the playable RA2 HD build on Windows, the counterpart of the
# macOS RA2HD.app. Assembles a folder that starts the game directly with the
# HD mod and keeps its settings, saves and logs between sessions:
#
#   RA2HD-Play\RA2HD.exe       the VERA20K build (windows\vera20k.exe)
#   RA2HD-Play\Mods\RA2HD      a junction to common\mods\RA2HD (no copy)
#   RA2HD-Play\VERA.INI        game folder and the HD mod ([Paths]) and the
#                              first settings (as the macOS app's)
#   RA2HD-Play\RA2HD-Movies    a junction to RA2HD-Movies (the HD movies), if any
#
# Since VERA20K v0.5.0 VERA.INI holds the startup paths too; there is no
# config.toml (a folder from RA2 HD 1.0.0 still has one, which the game
# imports into VERA.INI once). VERA.INI is written only when missing, so running this
# again after a new build replaces RA2HD.exe and keeps everything else.
# Builds windows\vera20k.exe first when it is missing (build.ps1).
#
#   powershell -ExecutionPolicy Bypass -File windows\playable.ps1
#   ... -GameDir "D:\Games\Yuri's Revenge"   another Yuri's Revenge folder
#                                            (default: common\yr, else the
#                                            installation found or chosen)
#
# Phase 4 (topic 44), the public edition: the package carries no game files
# and no mod. The mod is the shared mod volumes unpacked into RA2HD-Mod and
# the HD movies into RA2HD-Movies, beside this package's folder or inside
# it. Without -GameDir and common\yr, the script looks where EA App, Origin,
# Steam and the CD installs put Red Alert 2 and Yuri's Revenge (registry
# keys and common folders), offers the folder it finds, else opens a folder
# chooser; the game folder is read in place, nothing is copied.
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
# The mod: the bench package's copy, else the public edition's RA2HD-Mod.
function Test-HdMod([string]$folder) {
    (Test-Path (Join-Path $folder 'hd_art')) -and
        ((Test-Path (Join-Path $folder 'expandmd90.mix')) -or (Test-Path (Join-Path $folder 'artmd.ini')))
}
$parent = Split-Path -Parent $root
$mod = @((Join-Path $root 'common\mods\RA2HD'), (Join-Path $root 'RA2HD-Mod'), (Join-Path $parent 'RA2HD-Mod')) |
    Where-Object { Test-HdMod $_ } | Select-Object -First 1
if (-not $mod) { throw "No HD mod: unpack the mod volumes into $(Join-Path $parent 'RA2HD-Mod')" }
$mod = (Resolve-Path $mod).Path

# The game folder (phase 4, topic 44): Red Alert 2 and Yuri's Revenge, both
# archives in one folder, as every release installs them.
function Test-GameFolder([string]$folder) {
    $folder -and (Test-Path -LiteralPath (Join-Path $folder 'ra2md.mix')) -and
        (Test-Path -LiteralPath (Join-Path $folder 'ra2.mix'))
}
function Find-GameFolders {
    $found = New-Object System.Collections.Generic.List[string]
    $keys = @(
        @('HKLM:\SOFTWARE\WOW6432Node\Electronic Arts\EA Games\Command and Conquer Red Alert II', 'Install Dir'),
        @('HKLM:\SOFTWARE\WOW6432Node\Electronic Arts\EA Games\Yuri''s Revenge', 'Install Dir'),
        @('HKLM:\SOFTWARE\Electronic Arts\EA Games\Command and Conquer Red Alert II', 'Install Dir'),
        @('HKLM:\SOFTWARE\WOW6432Node\Westwood\Yuri''s Revenge', 'InstallPath'),
        @('HKLM:\SOFTWARE\WOW6432Node\Westwood\Red Alert 2', 'InstallPath'),
        @('HKLM:\SOFTWARE\Westwood\Yuri''s Revenge', 'InstallPath'),
        @('HKLM:\SOFTWARE\Westwood\Red Alert 2', 'InstallPath')
    )
    foreach ($key in $keys) {
        $value = (Get-ItemProperty -LiteralPath $key[0] -Name $key[1] -ErrorAction SilentlyContinue).($key[1])
        if ($value) {
            # Westwood's InstallPath names the program, EA's Install Dir the folder.
            if ($value -match '\.exe$') { $value = Split-Path -Parent $value }
            $found.Add($value.Trim('"'))
        }
    }
    $steam = (Get-ItemProperty -LiteralPath 'HKCU:\Software\Valve\Steam' -Name SteamPath -ErrorAction SilentlyContinue).SteamPath
    $libraries = @()
    if ($steam) {
        $libraries += $steam
        $vdf = Join-Path $steam 'steamapps\libraryfolders.vdf'
        if (Test-Path -LiteralPath $vdf) {
            $libraries += Select-String -LiteralPath $vdf -Pattern '"path"\s+"([^"]+)"' |
                ForEach-Object { $_.Matches[0].Groups[1].Value -replace '\\\\', '\' }
        }
    }
    foreach ($library in $libraries) {
        $found.Add((Join-Path $library 'steamapps\common\Command & Conquer Red Alert II'))
    }
    foreach ($base in @(${env:ProgramFiles(x86)}, $env:ProgramFiles) | Where-Object { $_ }) {
        foreach ($folder in @('EA Games\Command and Conquer Red Alert II', 'Origin Games\Command and Conquer Red Alert II',
                              'EA Games\Command & Conquer The First Decade\Command & Conquer(tm) Red Alert(tm) II',
                              'Westwood\RA2', 'Steam\steamapps\common\Command & Conquer Red Alert II')) {
            $found.Add((Join-Path $base $folder))
        }
    }
    $found | Where-Object { Test-GameFolder $_ } | ForEach-Object { (Resolve-Path -LiteralPath $_).Path } |
        Select-Object -Unique
}
function Select-GameFolder {
    Add-Type -AssemblyName System.Windows.Forms
    $found = @(Find-GameFolders)
    Write-Host "Game folders found: $($found -join '; ')"
    if ($found.Count -gt 0) {
        $answer = [System.Windows.Forms.MessageBox]::Show(
            "Use this Red Alert 2 / Yuri's Revenge folder?`n使用这个游戏文件夹吗？`n`n$($found[0])`n`nNo / 否: choose another folder / 选择其他文件夹",
            'RA2 HD', 'YesNoCancel', 'Question')
        if ($answer -eq 'Yes') { return $found[0] }
        if ($answer -eq 'Cancel') { return $null }
    }
    $dialog = New-Object System.Windows.Forms.FolderBrowserDialog
    $dialog.Description = "Choose the folder with ra2.mix and ra2md.mix / 选择含有 ra2.mix 和 ra2md.mix 的游戏文件夹"
    if ($found.Count -gt 0) { $dialog.SelectedPath = Split-Path -Parent $found[0] }
    while ($dialog.ShowDialog() -eq 'OK') {
        if (Test-GameFolder $dialog.SelectedPath) { return $dialog.SelectedPath }
        [System.Windows.Forms.MessageBox]::Show(
            "No ra2.mix and ra2md.mix in this folder.`n这个文件夹里没有 ra2.mix 和 ra2md.mix。`n`n$($dialog.SelectedPath)",
            'RA2 HD', 'OK', 'Warning') | Out-Null
    }
    return $null
}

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
# package's copy, so another -Out folder finds it too. The public edition's
# pack sits beside the package folder (topic 44).
$movies = @((Join-Path $root 'RA2HD-Movies'), (Join-Path $parent 'RA2HD-Movies')) |
    Where-Object { Test-Path (Join-Path $_ 'manifest.json') } | Select-Object -First 1
$movieLink = Join-Path $Out 'RA2HD-Movies'
if ($movies -and -not (Test-Path $movieLink)) {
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

# VERA.INI: the game folder and the HD mod ([Paths]), then the macOS app's
# first settings (src/util/ra2hd_app.rs, FIRST_SETTINGS): HD art at 2x, the
# Widescreen Menus, the HD radar, VSync, an autosave every ten minutes, the
# original game's AI. Ares=Off as the benchmark runs: the package's game
# folder carries Ares.dll. Written as UTF-8 without a BOM, so a game folder
# with Chinese in its path is kept.
$settings = Join-Path $Out 'VERA.INI'
$legacy = Join-Path $Out 'config.toml'
$utf8 = New-Object System.Text.UTF8Encoding($false)
# The folder's VERA.INI with [Paths] GameDir set to $folder: the first
# GameDir line of [Paths] replaced, else one added under the section, else
# the section added on top. Every other line stays as written.
function Set-GameDir([string[]]$lines, [string]$folder) {
    $result = New-Object System.Collections.Generic.List[string]
    $inPaths = $false
    $hasPaths = $false
    $done = $false
    foreach ($line in $lines) {
        if ($line -match '^\s*\[(.+)\]\s*$') {
            $inPaths = ($Matches[1].Trim() -ieq 'Paths')
            $result.Add($line)
            if ($inPaths -and -not $hasPaths) { $hasPaths = $true }
            continue
        }
        if ($inPaths -and -not $done -and $line -match '^\s*GameDir\s*=') {
            $result.Add("GameDir=$folder")
            $done = $true
            continue
        }
        $result.Add($line)
    }
    if (-not $done) {
        if ($hasPaths) {
            $at = 0
            for ($i = 0; $i -lt $result.Count; $i++) {
                if ($result[$i] -match '^\s*\[\s*Paths\s*\]\s*$') { $at = $i + 1; break }
            }
            $result.Insert($at, "GameDir=$folder")
        } else {
            $result.Insert(0, '[Paths]')
            $result.Insert(1, "GameDir=$folder")
            $result.Insert(2, 'Mod=RA2HD')
        }
    }
    return ,$result.ToArray()
}
# A play folder from RA2 HD 1.0.0 names its game folder in config.toml,
# which the game imports into VERA.INI on its next start: nothing to ask.
$imports = (Test-Path $settings) -and (Test-Path $legacy) -and
    -not (Select-String -Path $settings -Pattern '^\s*GameDir\s*=' -Quiet)
$named = (Test-Path $settings) -and (Select-String -Path $settings -Pattern '^\s*GameDir\s*=' -Quiet)
if ($GameDir -or -not ($named -or $imports)) {
    if (-not $GameDir) {
        $GameDir = Join-Path $root 'common\yr'
        if (-not (Test-GameFolder $GameDir)) { $GameDir = Select-GameFolder }
        if (-not $GameDir) { throw 'No game folder chosen' }
    }
    if (-not (Test-Path -LiteralPath (Join-Path $GameDir 'ra2md.mix'))) { throw "No Yuri's Revenge (ra2md.mix) in $GameDir" }
    $yr = (Resolve-Path -LiteralPath $GameDir).Path
    if (Test-Path $settings) {
        # Keep the player's other settings; only the game folder changes.
        $lines = [System.IO.File]::ReadAllLines($settings)
        [System.IO.File]::WriteAllLines($settings, (Set-GameDir $lines $yr), $utf8)
        Write-Host "Game folder now $yr"
    } else {
        $lines = @('; RA2 HD fork: the playable build''s first settings (windows\playable.ps1).',
          '[Paths]', "GameDir=$yr", 'Mod=RA2HD',
          '[INI]', 'Profile=yr',
          '[VERA]', 'HdArt=yes', 'HdArtDensity=2', 'WideMainMenu=yes', 'HdRadar=yes', 'VSync=yes',
          'AutosaveMinutes=10', 'OriginalAI=yes', 'Ares=Off')
        [System.IO.File]::WriteAllLines($settings, [string[]]$lines, $utf8)
        Write-Host "First VERA.INI, game folder $yr, HD art on"
    }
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
