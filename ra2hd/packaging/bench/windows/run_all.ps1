# Phase 1: RA2 HD (Electron) vs VERA20K on this Windows PC's main display.
#
#   powershell -ExecutionPolicy Bypass -File windows\run_all.ps1 -App "D:\RA2-HD-v0.5-Windows-x64-full"
#   ... -Passes 'uncapped capped'   also the VSync-on pass (default: VSync off,
#                                   the default play setting)
#   ... -Passes 'uncapped vrr'      also VSync on + high refresh in battle, the
#                                   G-SYNC / FreeSync setting (VERA20K only)
#   ... -Look              look check (no -App needed): HD dense for 45 s with
#                          VSync off, then with VSync on + high refresh
#   ... -ZoomPercent 200   VERA20K zoom in percent instead of the matched
#                          view (a whole number of times shows no shimmer)
#   ... -Api dx12          VERA20K graphics API (auto, vulkan, dx12)
#   ... -Density 4         VERA20K HD art at 4x instead of 2x
#   ... -WholeZoom 0       VERA20K draws a fractional zoom straight, without
#                          the whole-zoom render (the old path, for A/B)
#   ... -Quick             5-minute self-check (not a measurement)
#   ... -VeraOnly          VERA20K runs only (no -App needed), to compare with
#                          an earlier folder's RA2 HD runs on this PC
#   ... -Only dense        only these scenes (default 'dense overload inflow');
#                          -Only theaters is phase 2's inflow scene on a large
#                          map of each other theater (VERA20K only)
#
# -App is the folder holding "Red Alert 2 HD.exe" and its GameResources.
# Scenes, statistics and the VERA20K zoom rule match mac/run_all.sh (README).
param(
    [string]$App,
    [string]$Passes = 'uncapped',
    [switch]$Quick,
    [switch]$VeraOnly,
    [switch]$Look,
    [int]$ZoomPercent = 0,
    [string]$Api = '',
    [int]$Density = 2,
    [int]$WholeZoom = 1,
    [switch]$NoGpuPreference,
    [string]$Only = ''
)
$ErrorActionPreference = 'Stop'
$here = Split-Path -Parent $MyInvocation.MyCommand.Path
$root = Split-Path -Parent $here
$vera = Join-Path $here 'vera20k.exe'
if (-not (Test-Path $vera)) { throw "Build VERA20K first: windows\build.ps1" }
$ra2hdExe = $null
if ($Look) { $VeraOnly = $true; $Passes = 'uncapped vrr' }
if (-not $VeraOnly) {
    if (-not $App) { throw 'Give -App "<RA2 HD folder>", or -VeraOnly' }
    $ra2hdExe = Join-Path $App 'Red Alert 2 HD.exe'
    if (-not (Test-Path $ra2hdExe)) { throw "RA2 HD not found: $ra2hdExe" }
}
if (-not (Get-Command node -ErrorAction SilentlyContinue)) { throw 'Node.js is missing: run windows\setup.ps1' }

$frames = 7700; $ra2hdSeconds = $null; $pause = 30; $scenes = @('dense', 'overload', 'inflow')
if ($Quick) { $frames = 900; $ra2hdSeconds = '--seconds=10'; $pause = 5; $scenes = @('inflow') }
if ($Look) { $frames = 2900; $pause = 3; $scenes = @('dense') }
if ($Only) { $scenes = @(($Only -replace 'theaters', 'snow-inflow urban-inflow desert-inflow newurban-inflow lunar-inflow') -split ' ' | Where-Object { $_ }) }
# A scene's map and camera pan: the phase-1 scenes on Long March, the phase-2
# theater scenes (phase2/tools/make_theater_scene.py) on their own map, the
# pan at the centre their armies march to.
function Scene-Map($scene) {
    if ($scene -like '*-*') { $t, $k = $scene -split '-', 2; return "common\maps\w43_${t}_$k.map" }
    return "common\maps\p1_$scene.map"
}
function Scene-Pan($scene) {
    switch (($scene -split '-')[0]) {
        'snow' { '121,123' } 'urban' { '121,116' } 'desert' { '110,116' } 'newurban' { '106,100' }
        'lunar' { '56,56' } default { '137,133' }
    }
}
# Pass -> result label: uncapped = VSync off, capped = VSync on, vrr = VSync
# on + HighRefreshRateInBattle (one picture per refresh, which a G-SYNC /
# FreeSync display shows as it comes).
function Label-Of($pass) { switch ($pass) { 'uncapped' { 'nov' } 'vrr' { 'vrr' } default { 'vsync' } } }
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
$results = Join-Path $root "results\win-$stamp"
New-Item -ItemType Directory -Force $results | Out-Null

# Keep the display on and the PC awake while this script runs.
Add-Type -Namespace Phase1 -Name Power -MemberDefinition '[DllImport("kernel32.dll")] public static extern uint SetThreadExecutionState(uint esFlags);'
[Phase1.Power]::SetThreadExecutionState([uint32]'0x80000003') | Out-Null

# Both programs on the discrete GPU (per-app Windows graphics preference;
# skip with -NoGpuPreference).
if (-not $NoGpuPreference) {
    $key = 'HKCU:\Software\Microsoft\DirectX\UserGpuPreferences'
    New-Item -Force $key | Out-Null
    foreach ($exe in @($vera, $ra2hdExe) | Where-Object { $_ }) { Set-ItemProperty $key -Name $exe -Value 'GpuPreference=2;' }
}

# Machine record and the main display's height in physical pixels.
$video = Get-CimInstance Win32_VideoController
$height = ($video | Where-Object CurrentVerticalResolution | Select-Object -First 1).CurrentVerticalResolution
if (-not $height) { $height = 1600 }
$zoom = [int][Math]::Round($height * 100 / 900)
# PowerShell names ignore case: the parameter cannot be called $Zoom.
if ($ZoomPercent -gt 0) { $zoom = $ZoomPercent }
@(
    (Get-CimInstance Win32_ComputerSystem | Format-List Manufacturer, Model, TotalPhysicalMemory | Out-String),
    (Get-CimInstance Win32_Processor | Format-List Name, NumberOfCores, MaxClockSpeed | Out-String),
    ($video | Format-List Name, DriverVersion, CurrentHorizontalResolution, CurrentVerticalResolution, CurrentRefreshRate | Out-String),
    (powercfg /getactivescheme | Out-String),
    "VERA20K zoom: $zoom% (display height $height / 900)"
) | Set-Content (Join-Path $results 'machine.txt')
Write-Host "display height $height px -> VERA20K zoom $zoom%"

function Log($text) { $line = "[$(Get-Date -Format HH:mm:ss)] $text"; Write-Host $line; Add-Content (Join-Path $results 'progress.txt') $line }

function Run-Ra2hd($scene, $pass) {
    $out = Join-Path $results ("ra2hd-$scene-" + (Label-Of $pass))
    $env:RA2_BENCH_UNCAPPED = $(if ($pass -eq 'uncapped') { '1' } else { '0' })
    Push-Location (Join-Path $root 'common\ra2hd')
    try {
        # A cold first start can miss the harness's window wait: try twice.
        foreach ($attempt in 1, 2) {
            Log "RA2 HD $scene $pass (attempt $attempt)"
            $nodeArgs = @('scripts/m4/benchmark-portable.mjs', "--windows-app=$App", "--out=$out", '--edition=yr', "--scene=$scene", '--phase=measure')
            if ($ra2hdSeconds) { $nodeArgs += $ra2hdSeconds }
            & node @nodeArgs *> "$out.log"
            $status = $LASTEXITCODE
            Log "  exit $status"
            Start-Sleep -Seconds $pause
            if ($status -eq 0) { break }
        }
    } finally { Pop-Location; Remove-Item Env:RA2_BENCH_UNCAPPED -ErrorAction SilentlyContinue }
}

function Run-Vera($art, $scene, $pass) {
    $label = "vera-$art-$scene-" + (Label-Of $pass)
    $out = Join-Path $results ("$label-" + (Get-Date -Format 'yyyyMMdd-HHmmss'))
    New-Item -ItemType Directory -Force $out | Out-Null
    Log "VERA20K $art $scene $pass"
    Copy-Item (Join-Path $root (Scene-Map $scene)) (Join-Path $out 'spawnmap.ini')
    $yr = Join-Path $root 'common\yr'
    $modLine = ''
    if ($art -eq 'hd') {
        New-Item -ItemType Directory -Force (Join-Path $out 'Mods') | Out-Null
        New-Item -ItemType Junction -Path (Join-Path $out 'Mods\RA2HD') -Target (Join-Path $root 'common\mods\RA2HD') | Out-Null
        $modLine = 'Mod=RA2HD'
    }
    # Since VERA20K v0.5.0 the startup paths are VERA.INI's [Paths] (there is
    # no config.toml); the run's folder is the working directory.
    @('[Paths]', "GameDir=$yr", $modLine, '[INI]', 'Profile=yr', '[VERA]', 'FullScreen=yes', 'Zoom=100', 'Ares=Off', ('HdArt=' + $(if ($art -eq 'hd') { 'yes' } else { 'no' })), "HdArtDensity=$Density", ('WholeZoom=' + $(if ($WholeZoom -ne 0) { 'yes' } else { 'no' })),
      ('VSync=' + $(if ($pass -eq 'uncapped') { 'no' } else { 'yes' })),
      ('HighRefreshRateInBattle=' + $(if ($pass -eq 'vrr') { 'yes' } else { 'no' })), 'RenderInterpolation=yes', 'OriginalAI=yes',
      $(if ($Api) { "GraphicsAPI=$Api" })) |
        Set-Content -Encoding ascii (Join-Path $out 'VERA.INI')
    $countries = @(0, 8, 0, 8, 0, 8, 9, 9)
    $spawn = @('[Settings]', 'Name=Bench', "Side=$($countries[0])", 'Color=0', 'PlayerCount=1', 'SourceIndex=0', 'Seed=1700',
        'GameSpeed=1', 'Scenario=spawnmap.ini', 'Credits=10000', 'AIPlayers=7', 'ShortGame=No', 'SpecialHouseIsAlly=No', '[SpawnLocations]')
    for ($i = 0; $i -lt 8; $i++) { $spawn += "Multi$($i + 1)=$i" }
    $spawn += '[HouseHandicaps]'; for ($i = 1; $i -lt 8; $i++) { $spawn += "Multi$($i + 1)=0" }
    $spawn += '[HouseCountries]'; for ($i = 1; $i -lt 8; $i++) { $spawn += "Multi$($i + 1)=$($countries[$i])" }
    $spawn += '[HouseColors]'; for ($i = 1; $i -lt 8; $i++) { $spawn += "Multi$($i + 1)=$i" }
    $spawn | Set-Content -Encoding ascii (Join-Path $out 'spawn.ini')
    $vars = @{
        VERA20K_SPAWN_FOCUS = '1'; VERA20K_SPAWN_FRAME_COST = '200'; VERA20K_SPAWN_LEAVE_AT_FRAME = "$frames"
        VERA20K_SPAWN_CAMERA_PAN = (Scene-Pan $scene)
        # Holds the camera as a player's wheel zoom would (HD art streams in
        # the background); VSync=no in VERA.INI draws the battle uncapped.
        VERA20K_CAMERA_ZOOM = "$zoom"
    }
    if ($art -eq 'hd') { $vars['VERA20K_EDGE_SMOOTH'] = '1' }
    foreach ($k in $vars.Keys) { Set-Item "Env:$k" $vars[$k] }
    try {
        Start-Process -FilePath $vera -ArgumentList '-SPAWN' -WorkingDirectory $out -Wait `
            -RedirectStandardOutput (Join-Path $out 'stdout.log') -RedirectStandardError (Join-Path $out 'stderr.log')
    } finally {
        foreach ($k in $vars.Keys) { Remove-Item "Env:$k" -ErrorAction SilentlyContinue }
    }
    & node (Join-Path $root 'common\analyze.mjs') $out | Add-Content (Join-Path $results 'vera.jsonl')
    Log "  done $out"
    Start-Sleep -Seconds $pause
}

foreach ($pass in ($Passes -split ' ')) {
    # Engines take turns per scene, so heat weighs on each alike. RA2 HD has
    # no high refresh setting, so a vrr pass runs VERA20K only.
    foreach ($scene in $scenes) {
        if ($Look) {
            Log "Look check: $(Label-Of $pass) (watch the scroll; tearing and judder)"
            Run-Vera 'hd' $scene $pass
            continue
        }
        # RA2 HD has only the phase-1 scenes.
        if (-not $VeraOnly -and $pass -ne 'vrr' -and $scene -notlike '*-*') { Run-Ra2hd $scene $pass }
        Run-Vera 'orig' $scene $pass
        Run-Vera 'hd' $scene $pass
    }
}
& node (Join-Path $root 'common\summarize.mjs') $results | Tee-Object (Join-Path $results 'summary.txt')
[Phase1.Power]::SetThreadExecutionState([uint32]'0x80000000') | Out-Null
Log "finished: $results"
