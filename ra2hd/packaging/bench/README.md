# RA2 HD phase 2 benchmark package

Phase 2 (W4.3) checks that phase 1's performance holds across the theaters
and with the phase-2 build. Compares, on the same machine and the same
scenes:

- **RA2 HD** v0.5 (your Electron app), driven by its M4 harness
  (`common/ra2hd`, 4X HD, native resolution, shadows 3), on the phase-1
  scenes only; RA2 HD is not re-run (`VERA_ONLY=1` / `-VeraOnly`), its
  stored phase-1 results are the reference;
- **VERA20K** build (RA2 HD fork, branch `ra2hd/phase1` at
  `e0cfbd1be`: upstream VERA20K v0.4.7, the phase-3 trainer and mission
  list, the HD building health pips, the
  health bar and the 2026-12-08 play-test fixes (six rounds), the HD UI,
  every theater's HD art,
  the seam and bridge fixes), with original art and with the RA2 HD mod
  (`common/mods/RA2HD`, the same mod as the playable `RA2HD.app`, every
  theater). Its 2x pictures are packed into `expandmd90.mix`, its 4x copies
  into `4x/expandmd90.mix` and `4x/expandmd91.mix`. `windows/vera20k-src`
  is that source, `mac/vera20k` its macOS build.

Updated 2026-12-10 evening (phase 4 P1, source `b46bb2dd2`):

- **Chinese text on Windows** in Noto Sans CJK SC Medium, the face the
  owner picked (bundled in the program; the Mac keeps Hiragino Sans GB
  W6): menus, dialogs, briefings, tooltips, sidebar names, score page and
  the victory/defeat banner, in Simplified and Traditional Chinese.
- Only `windows\vera20k-src` changed. To update on Windows: unzip the
  update over this folder, run `windows\build.ps1`, then
  `windows\playable.ps1`. The mod, the movie pack and `mac/` are as in the
  entry below.

Updated 2026-12-10 afternoon (phase 3, source `dc0affed3`, art only):

- **Skirmish score page at 4:3**: the HD Allied, Soviet and Yuri
  backdrops (RA2 and YR), framed and dimmed as retail draws them. The
  campaign score page already matched RA2 HD (its backdrop is retail's).
- The packed mod `common\mods\RA2HD` is new; the program is unchanged
  from the entry below (no Windows rebuild needed).

Updated 2026-12-10 (phase 3, source `dc0affed3`):

- **Trainer All Technology** no longer lists buildings and units that have
  no icon of their own (the construction yards, civilian types).
- **Art**: the White House fountain's water no longer jumps once per loop.
- To update on Windows: run `windows\build.ps1`, then
  `windows\playable.ps1`. The packed mod `common\mods\RA2HD` is new too.

Updated 2026-12-09 late night (phase 3, source `34148ab80`):

- **Trainer All Technology**: the first (buildings) tab now lists Yuri's
  buildings as well as the Allied and Soviet ones.
- **Art**: the White House fountain's basin and centre pedestal now stay
  still in every frame (Yuri's Revenge Allied mission 2); only the water
  and the jet move.
- To update on Windows: run `windows\build.ps1`, then
  `windows\playable.ps1`. The packed mod `common\mods\RA2HD` is new too.

Updated 2026-12-09 night (phase 3, source `4ced59a11`):

- **Campaign speed**: a campaign starts one notch below 90 frames a
  second; a speed you set in the game carries to the next mission.
- **Select Mission**: the mission list is no longer squeezed for its first
  seconds.
- **Build icons**: an icon shared by several units shows the buildable
  one's name (Aircraft Carrier, Demolition Truck, ...).
- **Trainer All Technology** now also unlocks the other sides' buildings
  and units, Yuri's included.
- **Art**: no more stray black shadows above the Yuri Grinder (any
  theater), the Soviet radar and the other animated buildings; the White
  House fountain no longer flashes; the Yuri bust's head (Yuri's Revenge
  Soviet mission 5) is HD when zoomed in.
- To update on Windows: run `windows\build.ps1`, then
  `windows\playable.ps1`. The packed mod `common\mods\RA2HD` is new too.

Updated 2026-12-09 evening (phase 3, source `e0cfbd1be`):

- **New Campaign** shows the side emblems again and starts a side's first
  mission (with the trainer on too). The mission list is the campaign
  page's **Select Mission** button, laid out as the Electron app's: side
  tabs at the top, the side's missions on the left with the difficulty
  under them, the selected mission's picture, name and briefing on the
  right. It opens on the first mission not yet won at the selected
  difficulty.
- **Mission loading pages** fill a wide window: the world map and grid
  continue to the edges and the title strip and progress bar stretch, as
  in the Electron app. 4:3 windows are unchanged.
- **Mission result banner**: campaign missions show the HD "Mission
  Accomplished" / "Mission Failed" banner, in the chosen language (the
  Simplified Chinese one no longer has a Traditional character).
- **Map load messages**: the snow and lunar bunker message at ALL02UMD's
  start (and the same message for those bunkers built later) is gone.
- **Art**: the White House fountain's basin no longer jumps while the
  water plays; the Yuri Grinder's grinding animation no longer throws
  stray black shadows.
- To update on Windows: run `windows\build.ps1`, then
  `windows\playable.ps1`. The packed mod `common\mods\RA2HD` is new too.

Updated 2026-12-09 (phase 3, source `38d4c420a`):

- **All 40 campaign missions** (RA2 training, Allied and Soviet 01-12, YR
  Allied and Soviet 01-07) start, play and end; each was won and lost in
  test runs. Campaign-only art (heroes, mission buildings, landmarks) is
  HD too.
- **Campaign screens**: HD loading pages for every mission, the HD campaign
  page with a red HD difficulty slider, and Yuri's Revenge briefings that
  flow around the projection on the loading page.
- **Mission browser**: the campaign page's new Select Mission button lists
  every mission of the edition with its briefing; a check mark shows the
  missions won at the slider's difficulty (wins with the trainer on do not
  count). Play Mission starts the selected one; Back returns to the
  emblems.
- **HD movies**: the folder `RA2HD-Movies` (136 movies, 5.2 GB, the same
  pack as the Electron app's) replaces the original movies' picture: the
  1440x1080 60 fps films and the HD radar transmissions. Sound, subtitles,
  skipping and pausing are the original's. Off in Options > Display (or
  the main menu's Options > Experimental) > HD Movies. The game looks for
  `RA2HD-Movies` next to itself or in a parent folder; on Windows
  `windows\playable.ps1` links it into the play folder. A movie the pack
  does not have, or whose original file differs, plays as before.
- **Trainer**: fast unit production waits while the factory's exit is
  busy, so every queued unit comes out; protection also spares units from
  being crushed.
- To update on Windows: run `windows\build.ps1` (it rebuilds
  `vera20k.exe` from `windows\vera20k-src`), then `windows\playable.ps1`.
  The packed mod `common\mods\RA2HD` is new too.

Updated 2026-12-08 (phase 3, source `164ca3d7d`):

- **Trainer** (master switch off by default: the main menu's Options >
  Experimental > Offline Trainer, or in a game Options > Gameplay > the
  trainer's page; offline games only). Its buttons sit in the bottom
  command bar right of the game's own: five group tabs (Economy, Targets
  and Protection, Construction, Map and Special Powers, Game). Clicking a
  tab pops its buttons up above it; they stay open while you use them,
  and clicking the tab again closes them. A
  narrow bar shows one group button instead (left click opens or closes,
  right click steps to the next group). Full Power now adds 100,000 power
  to your base, as the Electron trainer did. Ctrl+Shift+1..0 are the
  default keys of ten functions (Options > Keyboard).
- **Mission list for testing**: with the trainer's master switch on,
  Campaign shows a list of every campaign, also one entry for each single
  mission, so any mission can be started directly. Off, the campaign page
  is as before.
- To build the new program on Windows run `windows\build.ps1` again, then
  `windows\playable.ps1` (it replaces `RA2HD.exe` and keeps the settings).

Updated 2026-12-07 (rebuilt package):

- HD building health pips (`pips.png`, and `pips.ra2.png` for Red Alert 2
  mode): each pip a small shaded cube, drawn as RA2 HD draws it, instead of
  the original pixels enlarged. Unit health bars are unchanged (their size
  against the unit already matches the original game).
- Desert cliffs: the dark rim along the tile edge where a cliff top meets
  plain sand is lifted to the original game's contrast (102 terrain
  pictures).
- `windows\playable.ps1`: the playable build on Windows (see "Playing on
  Windows" below).

What is new against the phase-1 package:

- `SCENES=theaters` (Mac) / `-Only theaters` (Windows): the `inflow` scene
  on a large shipped map of each other theater, VERA20K only: snow
  (`xroulette`), urban (`xpowdrkeg`), desert (`sedonapass`), new urban
  (`rushhr`) and lunar (`lunar-test`, a small test map: YR ships no lunar
  skirmish map). Same armies, ring and inflow as phase 1; maps with fewer
  than 8 starts get the missing starts on land away from the battle. The
  `dense` scenes of these maps are in `common/maps` too
  (`SCENES="snow-dense urban-dense ..."`).
- `analyze.mjs` counts only the ticks of the measured frames: a match
  decided before its leave frame (phase 1's `dense`, lost at about frame
  6751) spun for a moment after the end and counted some 90,000 empty
  ticks, which made its tick time and simulation throughput meaningless.

Reference machines: MacBook Air M2 + 4K display, and Ryzen 7 5800H + RTX 3070
Laptop. Each run is about 2.5 minutes, full screen on the main display. Both
engines run with VSync off, the default play setting (RA2 HD with Chromium's
vsync and frame cap off; VERA20K with `VSync=no`, which draws an offline
battle as fast as the GPU allows and falls back to its paced loop while the
machine cannot draw faster than that). The two engines take turns scene by
scene, with a pause between runs (90 s on the Mac, which has no fan and slows
down when hot; `PAUSE=...` changes it). The whole set is 9 runs, about 40
minutes on the Mac and 30 on Windows.

## Scenes (same rules in both engines)

YR Long March, 1 human + 7 Hard AI, map revealed. Houses on odd slots are
Soviet, slots 6-7 Yuri, the rest Allied. Armies are two thirds vehicles
(Allied MTNK/MTNK/FV/SREF, Soviet HTNK/HTNK/APOC/V3, Yuri LTNK/YTNK/TELE/LTNK)
and one third infantry (E1/E2/INIT), on a ring 22 cells from the centre,
attack-moving to the centre.

- `dense`: 48 units a house; `overload`: 96 a house (battles thin out).
- `inflow`: 96 a house, then 12 more a house every 150 game frames, which holds
  about 1,000 units on the map for the whole window.

VERA20K's view is zoomed to show the same map area as RA2 HD, which always
shows 900 game pixels of height (zoom = display height / 900).

## What to run (phase 2)

On each machine, VERA20K only, VSync off (about 40 minutes for the phase-1
scenes, 40 for the theaters on the Mac; less on Windows):

```bash
VERA_ONLY=1 ~/RA2HD-Phase2-Bench/mac/run_all.sh
VERA_ONLY=1 SCENES=theaters ~/RA2HD-Phase2-Bench/mac/run_all.sh
```

```powershell
powershell -ExecutionPolicy Bypass -File D:\RA2HD-Phase2-Bench\windows\run_all.ps1 -VeraOnly
powershell -ExecutionPolicy Bypass -File D:\RA2HD-Phase2-Bench\windows\run_all.ps1 -VeraOnly -Only theaters
```

On the M2 also the 4K GPU check, HD only, the phase-1 scenes drawn without
whole zoom (240% straight instead of 300% resampled):

```bash
VERA_ONLY=1 ARTS=hd WHOLE_ZOOM=no ~/RA2HD-Phase2-Bench/mac/run_all.sh
```

## macOS

1. Unzip into your home folder (`~/RA2HD-Phase2-Bench`), not Desktop,
   Documents or Downloads, and with no spaces in the path.
2. The 4K display is the main display; power connected; other apps closed.
3. Run:

   ```bash
   ~/RA2HD-Phase2-Bench/mac/run_all.sh
   ```

   `VERA_ONLY=1` runs VERA20K only (to compare with an earlier results
   folder's RA2 HD runs on the same Mac).
   `PASSES="uncapped capped"` adds a VSync-on pass; `PASSES="uncapped vrr"`
   adds VSync on + high refresh in battle (see "Variable refresh" below);
   `LOOK=1` is the 2-minute look check; `QUICK=1` is a 5-minute
   self-check. `RA2HD_APP=...` points at another app copy
   (default `/Applications/Red Alert 2 HD.app`).

## Windows

1. Unzip to a folder without spaces, e.g. `D:\RA2HD-Phase2-Bench`.
2. Once, in an **elevated** PowerShell (installs Rust, Visual Studio 2022
   Build Tools with the C++ workload, and Node.js LTS through winget):

   ```powershell
   powershell -ExecutionPolicy Bypass -File D:\RA2HD-Phase2-Bench\windows\setup.ps1
   ```

3. Build VERA20K (10-30 minutes the first time), in a normal PowerShell:

   ```powershell
   powershell -ExecutionPolicy Bypass -File D:\RA2HD-Phase2-Bench\windows\build.ps1
   ```

4. Run, with `-App` the folder that holds `Red Alert 2 HD.exe`:

   ```powershell
   powershell -ExecutionPolicy Bypass -File D:\RA2HD-Phase2-Bench\windows\run_all.ps1 -App "D:\RA2-HD-v0.5-Windows-x64-full"
   ```

   `-Passes 'uncapped capped'` adds a VSync-on pass; `-Passes 'uncapped vrr'`
   adds VSync on + high refresh in battle (see "Variable refresh" below);
   `-Look` is the 2-minute look check; `-Quick` is a self-check.
   `-VeraOnly` (no `-App` needed) runs VERA20K only, to compare with an
   earlier results folder's RA2 HD runs on the same PC.
   `-Only dense` runs only the named scenes (`'dense overload inflow'` by
   default).
   The script sets both programs to the discrete GPU (Windows per-app graphics
   preference; `-NoGpuPreference` skips that) and keeps the display awake.

Plug in the charger and use the "Best performance" power mode.

## Playing on Windows

The counterpart of the macOS `RA2HD.app`: a folder that starts the game
directly with the HD mod and keeps its settings, saves and logs. After
`setup.ps1` (once), in a normal PowerShell:

```powershell
powershell -ExecutionPolicy Bypass -File D:\RA2HD-Phase2-Bench\windows\playable.ps1
```

It builds `windows\vera20k.exe` if `build.ps1` has not, and writes
`D:\RA2HD-Phase2-Bench\RA2HD-Play`: `RA2HD.exe`, `Mods\RA2HD` (a junction to
`common\mods\RA2HD`, no copy; it also gives the mod's 2x archive the name Red
Alert 2 mode reads, `expand90.mix`, as a hard link), and on the first run `config.toml` (the game
folder `common\yr`, the HD mod) and `VERA.INI` (HD art at 2x, the Widescreen
Menus, the HD radar, VSync on, an autosave every ten minutes, the original
game's AI). It puts an `RA2HD` shortcut on the desktop (`-NoShortcut` skips
it). Run it again after a new build: it replaces `RA2HD.exe` and keeps the
settings. `-GameDir "D:\Games\Yuri's Revenge"` uses another Yuri's Revenge
folder; `-Out` another folder. The main menu's edition switch changes
between Yuri's Revenge and Red Alert 2 (the macOS app asks at start
instead). Keep the folder outside the game folder.

## Variable refresh (G-SYNC / FreeSync)

The `vrr` pass runs VERA20K with `VSync=yes` and `HighRefreshRateInBattle=yes`:
the battle draws once per display refresh, with no tearing, and a G-SYNC or
FreeSync display refreshes when a picture arrives while the game draws below
the display's top rate. RA2 HD has no such setting, so the pass runs VERA20K
only (labels: `nov` VSync off, `vsync` VSync on, `vrr` VSync on + high refresh).
The `jitter` column is the mean change between neighbouring picture intervals
(lower is more even pacing).

Before a `vrr` pass or a look check on Windows, turn G-SYNC on: NVIDIA Control
Panel -> Display -> Set up G-SYNC -> "Enable G-SYNC, G-SYNC Compatible" ->
"Enable for windowed and full screen mode" (VERA20K's full screen is a
borderless window). On laptops with a MUX switch (Lenovo Legion: Vantage ->
GPU Working Mode / Hybrid mode off, then restart) the built-in panel offers
G-SYNC only in discrete-GPU mode. The display's refresh rate must be at its
top (e.g. 165 Hz) in Windows display settings.

The look check (`-Look` / `LOOK=1`) plays the HD `dense` scene twice for
about 45 s each, the camera sweeping the map: first VSync off, then VSync
on + high refresh. Watch the scroll in both: tearing (a horizontal cut across
the picture) and judder (the scroll stepping unevenly). The scripted camera
moves with the drawn pictures, between game ticks, as units do.

These overrides help tell causes apart:

- `-ZoomPercent 200` (`ZOOM_PERCENT=200` on the Mac) sets the VERA20K zoom instead of
  the view matched to RA2 HD (2560x1600: 178%). A fractional zoom is now
  drawn at the next whole zoom and smoothly scaled to the screen, so the
  scenery should no longer shimmer while the camera moves.
- `-WholeZoom 0` (`WHOLE_ZOOM=no` on the Mac) draws a fractional zoom
  straight, as before, to compare the look and the frame rate.
- `-Density 4` (`HD_DENSITY=4` on the Mac) uses the 4x HD art instead of 2x
  (the Options' HD look: 4x). Sharper, more memory, longer load.
- `-Api dx12` draws through DirectX 12 instead of Vulkan. NVIDIA drivers
  apply G-SYNC to a borderless window more reliably through DXGI; with
  Vulkan, set NVIDIA Control Panel -> Manage 3D settings -> "Vulkan/OpenGL
  present method" to "Prefer layered on DXGI Swapchain".

## Results

Each run writes `results/<mac|win>-<timestamp>/`: raw data per run,
`machine.txt`, `summary.txt` (the comparison table). Send the whole folder
back.

Columns: average FPS over the window and over its first 30 s (the heaviest
part), 1% low, p95/p99/max frame interval (ms), frames of 50 ms or more,
simulation throughput (% of the requested tick rate), median units on the map,
CPU per frame.

Notes: VERA20K's frame intervals are taken at its main thread's hand-off,
RA2 HD's at requestAnimationFrame. VERA20K's camera is held at the zoom above
as a player's mouse-wheel zoom would hold it (`VERA20K_CAMERA_ZOOM`): HD art
streams in on worker threads, as in play.
