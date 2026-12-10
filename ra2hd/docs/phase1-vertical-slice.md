# Phase 1: HD vertical slice on the VERA20K engine

Status: done (2026-12-02 to 2026-12-04; see "Phase 1 result" at the end).
Owner decisions recorded in `phase0/PHASE0-REPORT.md` and this file.

## Goal

Prove, on one skirmish map, that RA2 HD's art and play experience can run on a
renamed fork of VERA20K with clearly better performance on the two reference
machines, before campaigns, movies and the UI are migrated.

Reference machines (both engines, same package, same scenes):

- **Windows**: Ryzen 7 5800H, RTX 3070 Laptop, 2560x1600 (the M4.2 machine).
- **macOS**: MacBook Air M2 (10-core GPU, 24 GB), DELL S2722QC 3840x2160 @ 60 Hz.

The phase-0 M5 Pro data stays as a reference, not a gate.

## Scope

In:

1. One map, YR Long March (`xmp27t8.map`, TEMPERATE), 1 human + 7 Hard AI.
2. HD art for everything that map draws in battle: buildings (bodies, damaged
   states, animations, buildup), infantry, voxel vehicles (8 headings), map
   overlays (ore, gems, walls, fences), terrain objects (trees and others),
   smudges and terrain tiles. Effects stay original.
3. Runtime art is **2x only**, baked offline from the retained 4X masters
   with a premultiplied box filter (phase-0 A/B: identical to the 4X art the
   GPU shows at 4K/200%, PSNR 41 dB). 4X masters stay as authoring sources.
4. Engine changes needed for the art to look right: soft edges, continuous
   house colour, 8-heading voxel pictures.
5. A constant-density stress scene in both engines, and test packages for the
   two reference machines.

Out (later phases): campaigns, HD movies, menus/shell UI, other theaters and
maps, sidebar chrome, LAN/online, the VERA "sim-scale deviation" review,
renaming and packaging for distribution.

## Architecture decisions

- **Work tree**: `/Users/Aone/RA2HD/vera20k`, branch `ra2hd/phase1`, based on
  the phase-0 commit `66332f6` plus `phase0-measure`. Nothing is pushed. The
  fork keeps upstream's GPLv3 notices and drops the VERA20K name before any
  distribution.
- **SHP-based art uses `Picture=`** (declared art), not the hash-matched HD
  pack. Reasons from phase 0: the hash path stores colour as a clamped
  difference from the original pixel (repainted art ghosts), is 2x-only with
  four pages and no eviction, and thresholds house colour. `Picture=` stores
  real colour, streams HD frames under a 1 GiB budget with least-recently-drawn
  eviction, and has a house layer (step, coverage) that matches RA2 HD's data
  page (G = shade step, R = owner weight).
- **Terrain tiles use the hash pack's terrain twin** (`hd_terrain`), which is
  already 2x and stores real RGBA. `PictureFileName=` tile pictures are 1x
  only and are not used.
- **Art is shipped as a mod folder** (`Mods/RA2HD/`): a complete `artmd.ini`
  (retail plus `Picture=`/`PictureSize=` keys), APNG/WebP pictures with masks,
  and `hd_art/pack/terrain` for tiles. Retail art without HD stays as is.
- **Simulation facts stay native**: every picture keeps its SHP's frame count
  and the middle frame's drawn size, so VERA's start-time fact check passes and
  the game state is identical with and without the mod.

## Workstreams

### W1. Converter: SHP art to `Picture=` (tool, `phase1/tools/`)

Input: `RA2remaster/ra2-hd/.local/hd-packs`, `environment-packs`,
`prepared-hd` manifests (schema v2, keyed by SHP member name + SHA-256),
retail SHPs read through `asset extract`.

Per SHP member whose retail SHA-256 matches:

- One APNG (or lossless WebP) frame per SHP frame, on the SHP canvas at 2x
  (`PictureSize=` = SHP canvas). Body frames from RA2 HD art: crop the frame's
  content rectangle from the 4X page, place it at `trimOrigin * 2`, box-filter
  to 2x in premultiplied alpha. Frames RA2 HD does not author (shadow halves,
  unauthored slots) come from the native SHP: palette colour, nearest 2x.
- Mask (`NAME.mask.png`): red = owner weight (data R), blue = explicit shade
  step (data G * 16, new, see W4), green = unlit pixels where RA2 HD marks
  fixed emission. Native frames: red where the index is 16-31.
- Map members to art sections: the section whose image is the SHP (rules
  `Image=`, `NewTheater=`/`Theater=` names, `Buildup=`, `BibShape=`, animation
  sections). Write `artmd.ini` = retail `artmd.ini` + keys.
- Checks per member: frame count equal, middle-frame drawn rectangle equal to
  the SHP's, alpha coverage vs native silhouette within RA2 HD's own contour
  tolerance. A member that fails stays on its SHP and is listed.
- Output report: members converted / skipped (reason), bytes, coverage of the
  frames the bench map draws (from a VERA dump run).

### W2. Converter: terrain tiles

- Dump the theater's tile list with `VERA20K_HD_DUMP_TERRAIN` on Long March
  (`<hash>.rgba`: the RGBA VERA colours each tile with).
- Decode the retail TMP sub-tiles RA2 HD registered (`terrain-packs`,
  `tmp-terrain-hd-v1`), colour them the same way, match by hash, crop the
  sub-tile from RA2 HD's 4X atlas, box-filter to 2x, write
  `hd_art/pack/terrain/<hash>.png`. Report unmatched tiles.

### W3. Converter: voxel vehicles

- From `*-vxl` families (8 headings, body / turret / barrel / rotor parts,
  base + data pages at 4X): compose turret + barrel per heading at the rest
  pitch, keep the body separate, write the per-model pictures VERA expects
  (`voxels/<hash>.png`, hash = FNV-1a of the VXL bytes) with 8 frames and a
  mask. Rhino's dedicated 8x8 body/turret path is converted the same way.
- Keep 4x for voxel pictures if the engine's 4x voxel path is simpler to
  extend; revisit when measuring memory.

### W4. Engine: soft edges and continuous house colour

- Picture pages and terrain/overlay twins: pixels below 50% coverage are
  currently discarded. Keep the 50% rule for Z, the index plane, picking and
  shadows (unchanged facts and sorting), and alpha-blend the colour of edge
  texels (coverage 0 < a < 1) over what is already drawn, in draw order.
  Interior pixels keep the current opaque path.
- House colour: read the mask's red as a continuous weight (today >= 128 is
  on, else off) and, when the blue channel is present, take the ramp step from
  it instead of from brightness.
- Verify on still captures against RA2 HD v0.5 screenshots of the same view:
  no stair-stepped silhouettes, no halos, owner colours match.

### W5. Engine: 8-heading voxel pictures

- Accept voxel pictures with 8 frames (today exactly 32). For a heading
  between two authored ones, draw the nearest frame and rotate its quad by the
  residual yaw in the ground plane, projected isometrically, around the
  model origin (the same correction RA2 HD's `componentPose` applies).
- Turrets: same rule with the turret's own facing; `TurretOffset=` placement
  and depth stay the voxel draw's. Tilted, rocking and crashing poses keep the
  voxel draw (current VERA behaviour).

### W6. Benchmarks and capture

- Constant-density scene in both engines: Long March, 8 houses with RA2 HD's
  M4.1 army mix (two-thirds vehicles: MTNK/FV/SREF, HTNK/APOC/V3,
  LTNK/YTNK/TELE; one-third E1/E2/INIT), topped up to a target count per house
  every 10 s and sent to attack-move to the centre, so the battle stays near
  the target for the whole window. Targets: 100 and 200 units per house.
  VERA: map triggers; RA2 HD: harness hook in `scene.mjs`.
- Record per-second population for both engines.
- Fix measurement gaps found in phase 0: keep VERA's render interpolation on
  when the window loses focus during a benchmark; make GPU frame time
  readable (wgpu timestamp readback) or record Metal HUD/PresentMon data.
- Scenes: dense, overload, constant-100, constant-200; vsync on and off.

### W7. Test packages

- **macOS (M2)**: same layout as the phase-0 package (portable scripts,
  stock Electron as the harness runtime, `/Applications/Red Alert 2 HD.app`).
- **Windows (5800H + 3070)**: VERA built for `x86_64-pc-windows-*`, PowerShell
  runner, RA2 HD Windows v0.5 package as the baseline. The build route needs
  either a cross toolchain on this Mac or Rust on the Windows machine; this is
  an owner decision (see Open decisions).
- One command runs everything and writes one results folder.

## Acceptance

1. **Visual**: still captures of the same views in both engines; no ghosting,
   no stair edges, owner colours and shadows as RA2 HD; owner sign-off.
2. **Fidelity**: with and without the HD mod, a fixed-seed VERA match reaches
   the same state hash at frame 3000; the start-time fact check accepts the
   mod.
3. **Performance**, per reference machine, HD on, vsync on, at the native
   resolution (Windows 2560x1600, M2 3840x2160):
   - constant-200: VERA average FPS and 1% low both higher than RA2 HD's;
   - no frame >= 50 ms after the first 10 s in VERA;
   - Windows: p99 frame interval <= 16.7 ms + 1 ms tolerance (stable 60).
     Reported, no longer a hard gate (owner, 2026-12-04).
   - M2: report against the same gate; a GPU-bound miss is recorded with the
     measured GPU time, not hidden.
4. **Memory**: peak RSS and HD page budget recorded; no growth over a 10-minute
   constant-density run.

## Open decisions (owner)

None open. Decided: the Windows build runs on the Windows machine
(`windows/setup.ps1` installs Rust, the Visual Studio Build Tools and
Node.js with winget; `windows/build.ps1` builds `windows/vera20k-src`).

## Risks

- Soft edges in a depth-emulating renderer: edge blending must not change
  sorting or reveal Z artefacts; fall back to 2x coverage dithering if needed.
- House colour authored outside native remap pixels may need the engine to
  allow house colour on texels whose native index is not 16-31.
- VERA upstream moves quickly; the fork keeps changes small and isolated.
- Unit art budget: 8-heading voxel pictures for every vehicle on the map
  must fit the voxel picture budget (512 MiB).

## Status (2026-12-03)

Done:
- W1: 588 temperate SHP members (buildings, infantry, overlays, terrain
  objects) converted to `Picture=` (`phase1/tools/convert_pictures.py`); a
  full match loads them with no refusals and the retail warning count.
  Shadow halves gain the band between an inset HD body and its native shadow.
- W2: all 2,439 registered temperate sub-tiles, cliffs and shores included
  (`convert_terrain.py`; VERA expands 6-bit palettes by `<< 2`, index 0 inside
  the diamond is opaque, extra images composed as `tmp_decode`).
- W3/W5: 121 voxel models (incl. the dedicated Rhino pack) as 32-frame
  pictures. Owner decision: RA2 HD's own 8-heading snapping (`heading()`),
  not synthesized rotation, after a side-by-side capture of RA2 HD's renderer.
- W4: edge smoothing (FXAA over the tactical view before overlays,
  `render/edge_smooth.rs`, `VERA20K_EDGE_SMOOTH=1`); continuous owner weight
  and explicit ramp step from the mask (`picture_atlas.rs`); HD-pictured units
  take the unmasked voxel shadow (no gap under inset tracks).
- W6: scenes `dense`, `overload`, `inflow` matched in both engines; RA2 HD shows
  900 game pixels of height (`Presentation.ts`), so VERA's zoom is set to
  display height / 900. Phase 0 compared VERA at 200%, about 45% more area.
- W7: `RA2HD-Phase1-Bench` package (macOS runner, Windows setup/build/run
  PowerShell scripts, shared Node analyzers).

Open on 2026-12-04, all closed since (see "Closing phase 1" and "Phase 1
result"): sidebar cameos (the sidebar is out of scope), the VSync-on
performance runs on both machines and the owner's visual sign-off. The APOC, infantry owner weight, building owner colour and
crane items are resolved there (the crane is kept as RA2 HD drew it; p99 is
no longer a hard gate).

## M2 results (2026-12-02, `results/mac-20261202-225353`)

MacBook Air M2 + 3840x2160 main display, VERA20K zoom 240% (same map area as
RA2 HD). A Screen Sharing viewer stayed connected but minimized (the M2's
managed lock policy locks the screen when a viewer that unlocked it
disconnects); `screensharingd` + `ScreensharingAgent` used 64 s of CPU in the
60-minute run (under 2% of one core), recorded in
`phase1/work/m2-sharing-cpu.tsv`.

Vsync on (the verdict pass):

| scene | engine | avg FPS | 1% low | frames >= 50 ms | sim % | units |
|---|---|---|---|---|---|---|
| dense | RA2 HD | 46.8 | 11.7 | 82 | 95.9 | 110 |
| dense | VERA orig | 59.6 | 38.9 | 0 | 98.6 | 126 |
| dense | VERA HD | 53.1 | 11.1 | 81 | 94.1 | 126 |
| overload | RA2 HD | 40.2 | 10.1 | 101 | 87.2 | 135 |
| overload | VERA orig | 58.2 | 30.4 | 0 | 98.6 | 148 |
| overload | VERA HD | 52.6 | 13.0 | 36 | 94.9 | 148 |
| inflow | RA2 HD | 14.0 | 1.7 | 1300 | 27.5 | 818 |
| inflow | VERA orig | 47.5 | 27.5 | 0 | 98.0 | 992 |
| inflow | VERA HD | 41.2 | 12.2 | 58 | 92.3 | 992 |

Findings:
- Under sustained load (inflow, about 1,000 units) VERA HD draws 2.9x the
  frames and runs 3.4x the simulation rate of RA2 HD.
- VERA HD's stalls (up to 0.5 s) are HD-only: original art has none. Picture
  decoding already runs on worker threads; the likely main-thread cost is the
  sprite atlas creating picture pages during the match (31 pages in an HD run,
  none with original art, the first one 16382x4416). Not yet confirmed.
- The vsync-off pass (`VERA20K_SPAWN_UNCAPPED`) starves the simulation in heavy
  scenes (orig inflow 60% sim) and is only valid for light scenes: orig dense
  76 FPS, HD dense 58 FPS.
- Acceptance gate 3 is not met yet for HD (1% low and the 50 ms rule); it is
  met by VERA with original art.

## Windows results (2026-12-03, `phase1/work/win-results/win-20261203-102629`)

Lenovo 82JQ, Ryzen 7 5800H, RTX 3070 Laptop (driver 32.0.16.1742, no
integrated GPU offered: discrete-only mode), 16 GB, 2560x1600 @ 165 Hz, 150%
scaling, Lenovo "Beast" power mode. RA2 HD ran on the RTX 3070 (ANGLE D3D11),
VERA20K on the RTX 3070 (Vulkan). VERA20K zoom 178%.

RA2 HD `dense` failed in both passes: the first launch of each pass timed out
(`electronApplication.firstWindow`, 30 s). The harness needs a longer first
window wait and one retry.

Vsync on:

| scene | engine | avg FPS | 1% low | frames >= 50 ms | sim % | units |
|---|---|---|---|---|---|---|
| dense | VERA orig | 62.3 | 40.0 | 0 | 98.6 | 126 |
| dense | VERA HD | 53.9 | 8.7 | 120 | 91.1 | 126 |
| overload | RA2 HD | 35.0 | 6.3 | 502 | 73.7 | 158 |
| overload | VERA orig | 61.4 | 33.5 | 0 | 98.6 | 148 |
| overload | VERA HD | 53.5 | 10.4 | 97 | 91.2 | 148 |
| inflow | RA2 HD | 11.0 | 1.2 | 1121 | 18.2 | 806 |
| inflow | VERA orig | 57.8 | 28.9 | 0 | 95.9 | 990 |
| inflow | VERA HD | 50.7 | 11.3 | 149 | 86.3 | 990 |

Vsync off (valid on Windows: VERA's simulation stays at the vsync-on rate):
VERA orig dense / overload / inflow 312 / 265 / 85 FPS, VERA HD 239 / 207 /
71 FPS, RA2 HD overload / inflow 35.6 / 11.1 FPS (CPU-bound: 27 and 87 ms of
CPU per frame).

With vsync on, VERA20K presents about one picture per simulation frame
(62.5 a second), so the 165 Hz display does not raise its vsync-on numbers.

### Cause of the HD stalls (both machines)

The stalls come back at the same game times on both machines (Windows 66 s,
88 s, 104 s). Each matches a sprite atlas growth (`entity_atlas_growth`) when a
new object type first appears; its preparation runs on the main thread.
Per match:

| run | growths | main-thread ms total | max | >= 50 ms |
|---|---|---|---|---|
| orig dense | 55 | 112 | 6 | 0 |
| HD dense | 55 | 4,782 | 614 | 32 |
| orig inflow | 42 | 82 | 4 | 0 |
| HD inflow | 43 | 3,176 | 597 | 27 |

Example: Tanya's picture (`TANY.png`, 1,238 frames) costs 277 ms of
preparation. Fix: prepare HD picture entries off the main thread or during
loading for every type the map can build, then remeasure. Picture decoding is
already on worker threads and is not the cause. (Fixed; see "Stall, loading
and VSync fixes" below, which also found the decoding was on the main thread
for a live growth.)

## Stall, loading and VSync fixes (2026-12-03)

Measured on the MacBook Air M2 (hidden window, HD art, camera zoom 240%,
`p1_dense`, frames 200-7700). The Air has no fan and slows down after long
runs of benchmarks, so only back-to-back runs compare.

| stage | frames >= 50 ms | longest frame | 1% low |
|---|---|---|---|
| before | 57 | 614 ms | 16.5 FPS |
| picture raster on the raster worker | 57 | | 16.5 FPS |
| non-blocking benchmark zoom | 11 | 147 ms | 28.8 FPS |
| refresh on its own pool | 4 | 84 ms | 36.8 FPS |
| pages and mip levels in the raster | 0 | 43 ms | 40.6 FPS |

Causes and fixes:
- A growth decoded, shrank and drew its pictures on the main thread.
  `PictureRasterJob` (`picture_atlas.rs`) now does it in `ShpRasterWork`.
- Part of the earlier stall data was the benchmark's own artifact: the capture
  zoom (`VERA20K_HD_CAPTURE_ZOOM`) makes the main thread wait for every HD
  decode. The benchmarks now hold the zoom with `VERA20K_CAMERA_ZOOM`
  (`hd_switch::held_zoom`), which does not block.
- A live refresh's decoding (single tasks up to 300 ms) filled the global
  worker pool, and each frame's pooled work (`parallel::alongside`) waited for
  a worker. Live refreshes now raster on `parallel::in_background`, a pool of
  their own (cores - 2 threads).
- Publishing composed the picture page and worked out its mip levels on the
  main thread (56-81 ms). The raster now packs the pages and works out the mip
  levels (`PageMips`), rows side by side; the main thread only uploads.

Loading (launch to first frame, `p1_dense`):

| | M2 |
|---|---|
| original art | 2.3 s |
| HD before | 5.0 s |
| HD now | 3.85 s |

- `phase1/tools/apng_frames.py` writes frames after the first as their content
  rectangle (RGBA, SOURCE blend, BACKGROUND dispose), so a decoder inflates
  only the content; `recrop_mod.py` re-encoded all 1,376 files in place and
  checked every frame (none differed; 588 -> 548 MiB).
- Mip levels for the 16382x4416 load page: 283 -> 96 ms (row-parallel).
- What remains is decoding: 138 files, 4.3 s of work spread over 8 cores
  (slowest `GGYARD_D.png`, 168 frames of 864x608, 335 ms). A further cut
  would need game-pixel copies of the pictures for the atlas, with the 2x
  files read only when the camera zooms in.
- Windows took 5.3 s for the HD atlas against 1.0 s for original art; the
  log now has the phases (`Picture raster:`, `Sprite atlas load:`), to find
  out why from the next Windows run.

VSync:
- Off by default (`options_profile.rs`, and the Options page's defaults).
- VSync off draws an offline battle uncapped; a frame that comes due is
  ticked in a pass that draws nothing, with a picture at least every 25 ms.
  Light battle (`p1_dense`, original art): 147 FPS, simulation 98.6%, no
  frame over 50 ms.
- Once the mean picture interval exceeds 16 ms, the machine cannot draw faster
  than the paced loop, and the uncapped loop only competes with the
  simulation, so the paced loop draws for 10 s before the next try
  (`UncappedPacing`, `handler.rs`). In `p1_inflow` (about 1,000 units) both
  VSync settings are limited by the GPU and the game ticks about once per
  picture (the native catch-up budget); the differences between the two
  settings were within the Air's run-to-run variation.
- The benchmark package runs VSync off only (`PASSES` / `-Passes` add the
  VSync-on pass), the engines take turns scene by scene, and the Mac pauses
  90 s between runs.

Tests: the related unit tests pass; `current_writer_has_a_frozen_player_save`
fails on the unmodified upstream commit too (layout mismatch).

## Windows results after the fixes (2026-12-03, `phase1/work/win-results/win-20261203-142900`)

Ryzen 7 5800H + RTX 3070 Laptop, 2560x1600 at 165 Hz, VERA zoom 178%,
VSync off, VERA20K only (`-VeraOnly`); RA2 HD from the earlier run on this PC
(`win-20261203-102629`, VSync off, unchanged engine).

| scene | engine | avg FPS | 1% low | frames >= 50 ms | sim % |
|---|---|---|---|---|---|
| dense | VERA orig | 281.7 (was 312.2) | 85.8 | 0 | 98.6 |
| dense | VERA HD | 267.3 (was 238.9) | 56.5 (was 20.3) | 1 (was 63) | 98.6 (was 91.1) |
| overload | RA2 HD | 35.6 | 6.2 | 539 | 73.3 |
| overload | VERA orig | 243.2 (was 264.6) | 47.1 | 0 | 98.6 |
| overload | VERA HD | 229.3 (was 206.5) | 42.0 (was 19.9) | 1 (was 35) | 98.6 (was 90.7) |
| inflow | RA2 HD | 11.1 | 1.3 | 1,123 | 18.4 |
| inflow | VERA orig | 73.7 (was 84.7) | 30.6 | 0 | 94.5 |
| inflow | VERA HD | 70.0 (was 71.2) | 29.4 (was 13.7) | 2 (was 50) | 95.2 (was 86.3) |

- HD now runs as smoothly as original art: no frame above 66 ms, and the
  simulation keeps full speed in `dense` and `overload`.
- Original art is about 10% slower than in the earlier run, which drew
  uncapped all the time (`VERA20K_SPAWN_UNCAPPED`); the uncapped loop now
  rests at the paced rate while pictures come slower than 16 ms
  (inflow: 7-8 rests a run).

Loading (launch to first frame): original art 3.5-4.3 s, HD 8.7-9.2 s
(was about 13 s).
- Before the map loads, HD costs about 2.0 s more than original art
  (4.5 s against 2.0-2.7 s), in three steps with no log line of their own:
  asset catalogue (+0.8 s), after the main-menu chrome (+0.8 s), before audio
  (+0.4 s). The mod is 3,800 loose files (2,588 under `hd_art/pack`); on the
  M2 the same steps cost nothing, so this is per-file cost on Windows (NTFS,
  Defender).
- The atlas: 138 files decoded in 0.6 s (8.2 s of work on 16 threads,
  slowest `GGYARD_D.png` 0.49 s), packing 0.16-0.19 s, mip levels
  0.18-0.23 s, the picture page upload 0.41-0.46 s (16382x4416).

Observed by the owner on Windows: slight judder and tearing while scrolling
with VSync off. Tearing is inherent to VSync off (`AutoNoVsync`); judder fits
uncapped pictures (about 270 a second) that do not line up with the 165 Hz
refresh, and the switches between the uncapped and the paced loop. The
existing options already give a variable-refresh setup: with VSync on and
`HighRefreshRateInBattle`, a battle draws once per refresh
(`redraw_gate::screen_picture_interval`); on a G-SYNC / FreeSync display the
refresh then follows the pictures below 165 Hz, with no tearing. Not yet
measured or checked by eye.

The benchmark camera itself added judder: `spawn_camera_pan` moved the view
once per game tick (about 60 steps a second), so at 270 pictures a second most
pictures repeated the last camera position. It now follows the drawn pose
between ticks (the tick plus `MotionInterval::fraction`, as interpolated
units do).

G-SYNC test added to the bench package: a `vrr` pass (`-Passes 'uncapped vrr'`,
`PASSES="uncapped vrr"`: `VSync=yes`, `HighRefreshRateInBattle=yes`, VERA20K
only), a look check (`-Look`, `LOOK=1`: HD `dense` for 45 s with VSync off,
then with VSync on + high refresh), and a `pace_jitter_ms` statistic (mean
change between neighbouring picture intervals). M2 hidden-window check, HD
`dense`, 1,300 frames at 2560x1600: VSync off 113 FPS, jitter 1.9 ms; `vrr`
62.5 FPS on the 60 Hz panel, jitter 2.2 ms, no frame above 26 ms.

## G-SYNC test and scroll shimmer (2026-12-03, `win-20261203-155127`, `win-20261203-155358`)

Windows, VERA20K only, zoom 178%, VSync off (`nov`) against VSync on +
`HighRefreshRateInBattle` (`vrr`):

| scene | art | nov FPS | nov jitter ms | vrr FPS | vrr jitter ms |
|---|---|---|---|---|---|
| dense | orig | 273.9 | 0.47 | 91.1 | 5.28 |
| dense | HD | 258.7 | 0.54 | 89.4 | 4.90 |
| overload | orig | 236.5 | 0.52 | 87.0 | 5.04 |
| overload | HD | 218.3 | 0.62 | 83.8 | 5.16 |
| inflow | orig | 73.2 | 1.78 | 57.1 | 2.05 |
| inflow | HD | 66.6 | 1.94 | 57.0 | 2.28 |

- The `vrr` pass never drew once per refresh. The gate wanted the draw work
  within half a refresh (3.0 ms at 165 Hz); the main thread's draw took about
  3.5 ms, so the battle fell back to the 16 ms picture interval. FIFO then
  shows those pictures 2 and 3 refreshes apart in turn (present intervals
  12 ms and 19-20 ms alternating), an uneven pace: more judder, not less.
- The alternation also says G-SYNC was not active: with variable refresh the
  screen would wait for each 16 ms picture. The run used Vulkan in a
  borderless window.
- Fix: `redraw_gate::screen_picture_interval` now lets a picture span a whole
  number of refreshes when its draw work fits them (up to the default
  interval): 4.4 ms at 165 Hz keeps every refresh, 7 ms every second one. A
  first try with three quarters of a refresh (runs `win-20261203-173521` to
  `-174026`) flipped the 4.4 ms draw between 6 ms and 12 ms intervals, 90 FPS.
  The bench gained `-Api dx12` and `-ZoomPercent` (a first `-Zoom` clashed
  with the script's `$zoom`: PowerShell names ignore case, so that run stayed
  at 178%).
- Those three look runs (Vulkan, Vulkan with the broken zoom override,
  DirectX 12) looked alike to the owner: flicker and dark edges, mostly
  horizontal, in every segment. DirectX 12 drew VSync off at 145 FPS against
  183 through Vulkan. M2 captures of 40 consecutive scrolling frames at 178%
  show no seam lines in the drawn frames, so the dark edges need a capture
  from the Windows screen.

The owner saw flicker while scrolling in every setting, worst on trees and
parked vehicles, plus flickering gaps between HD ground cells. Cause: the
fractional zoom. The renderer rounds the camera to whole world pixels
(`BatchRenderer::update_cameras`) and snaps every quad corner to whole world
pixels times the zoom (`world_block_corner` in `tactical_a.wgsl`). At 178% a
world pixel covers 1 or 2 screen pixels in a pattern that moves with the
camera, so each camera step redraws the scenery's columns differently, and
the scroll itself steps 1.78 screen pixels at a time, unevenly. M2 captures
of HD `dense` at 2560x1600, consecutive frames aligned by the best whole-pixel
shift, on a scenery region: 178% left a mean difference of 8.9-10.5 (4.7-6.2%
of pixels off by more than 24), 200% 2.7-2.9 (2.5-2.7%, mostly moving units).
The difference map at 178% shows the trees' and ore's pixel columns.

The bridge deck seams show at 200% as well: a separate fault in the HD
bridge pieces.

### Second look (2026-12-03, `win-20261203-181056` at 200%, `win-20261203-181319` at 178%)

- At 200% the owner saw no flicker and no dark lines; at 178% both stay. A
  Windows screenshot at 178% shows the lines: faint horizontal ones over the
  grass, which the M2 captures' 1-pixel dark-line scan had missed (too faint
  for its threshold).
- The view still scrolled in steps at 200%: the camera rounds to whole world
  pixels, 2 target pixels, so at 165 Hz the scroll moved 2 and 4 pixels in
  turn. Fix: `BatchRenderer` keeps the rounding's remainder in target pixels
  and the edge pass (`render::edge_smooth`) shifts the finished battlefield
  by it, before fog and UI. M2 check at 200%: consecutive frames now line up
  at odd shifts too (9 and 3 pixels), 1-pixel steps.
- `vrr` still drew at 98 FPS (200%) and 65 FPS (178%): the gate kept every
  refresh, but `MotionInterval::repeat_fits` wanted the draw within half a
  picture interval, so render interpolation went off (178%: 0 intermediate
  pictures, one picture per tick, units and camera stepping 60 times a
  second). It now allows a whole picture interval, as the gate does.
- Third look (`win-20261203-185002`, 200%): the scroll no longer steps.
  `vrr` still drew 97 FPS, pictures 11 and 5 ms apart in turn: the paced
  loop's probes drew one picture between ticks at most. VSync on with high
  refresh now draws through the uncapped loop (`App::battle_draws_uncapped`),
  where FIFO holds each draw to the next refresh.
- Every VSync-off run so far drew no in-between poses (`intermediate_pictures`
  0): the motion interval is committed against the gate's picture interval,
  16 ms with VSync off, which `repeat_fits` refuses, so units and the scripted
  camera moved once per tick at 200 pictures a second. An uncapped battle now
  commits it against its draw work (`sim_tick`), so render interpolation runs
  there. Not yet measured: the M2's screen was locked, which parks a visible
  window.
- G-SYNC: the NVIDIA indicator showed nothing. Not pursued further; VSync off
  is the default play setting.

## 2x against 4x art at 4K (2026-12-03, M2 hidden 3840x2160, zoom 240%)

RA2 HD's view (900 game rows) needs 240% at 4K, where 2x art is magnified
1.2 times. A 4x pack was built with `convert_pictures.py` at `SCALE = 4`
(3 min 17 s on 8 workers, 1.4 GB before recropping, against about 400 MB for
the 2x pictures) and shot against 2x at the same frames
(`phase1/work/ab4k-compare`):

- Buildings: 4x is slightly crisper (rivets, edges, stack textures); 1.9% of
  a base's pixels differ by more than 16 levels. At actual size the
  difference is small.
- Trees, rocks, ore, gems and bridges draw identically: terrain objects and
  overlays go through `render::overlay_atlas`, which draws the retail SHP at
  game pixels and only knows HD art from the terrain-tile pack
  (`hd_terrain`, keyed by a frame's RGBA). Their `Picture=` art in the mod is
  loaded by the sprite atlas but never drawn, so they stay pixel art at
  every zoom. This is a larger gap than 2x against 4x, and may be part of
  the bridge deck seams.
- Load: the 4x pack's first atlas took 2.1 s against 1.6 s for 2x.

## HD terrain objects, 2x/4x, packing and whole zoom (2026-12-03)

Owner decisions: ship both 2x and 4x art, selectable in the Options like the
Electron RA2 HD; fix terrain objects first, then the option, then the
fractional-zoom render. All on `ra2hd/phase1`, uncommitted.

- **Terrain objects and overlays in HD.** Trees, rocks, ore, gems, smudges,
  terrain shadows and bridge bodies with declared `Picture=` art now draw
  from it: the overlay and bridge atlases' 2x twins take each sprite from
  its picture file (decoded once on reader threads, 4x box-averaged to the
  twin's scale) and keep their own 2x index plane, so the silhouettes follow
  the HD edges (`render::hd_terrain::PictureArt`, `docs/hd-art.md`). M2
  hidden 4K check (`phase1/work/runs.noindex/ab4k`): trees, ore, rocks, low
  and high bridges and tree shadows are crisp. Bridge twin: 6644x6934, about
  230 MB with mips (whole canvases, mostly transparent).
- **2x or 4x.** The Options' HD look list reads Off / 2x / 4x
  (`[VERA] HdArtDensity=2|4`), shown only when the mod has a `4x` folder;
  it takes effect at the next match. The twins stay 2x with 4x art. Edge
  energy of a 4K frame: 2x 2127, 4x 2275. The radar colour of terrain comes
  from the art, so 2x and 4x clients can differ in it (LAN caveat in
  `docs/hd-art.md`).
- **Packing.** `phase1/tools/pack_mix.py` packs a folder into an
  unencrypted MIX; VERA20K mounts `expandmdNN.mix` in the mod folder and
  memory-maps it, and reads a `.mix` in the `4x` folder for 4x. The bench
  mod now holds `expandmd90.mix` (398 MiB, the 2x pictures) and
  `4x/expandmd90.mix` (1451 MiB) instead of the loose files; `hd_art/pack`
  (terrain and voxels, read by path in the background) stays loose. M2 load,
  start to first frame: 2x loose 3.98 s, packed 3.96 s; 4x loose 6.69 s,
  packed 6.39 s. The M2 has no antivirus scan: the Windows gain is still to
  be measured.
- **Whole zoom.** At a zoom between whole steps the frame is drawn at the
  next whole zoom and box-filtered to the window
  (`render::upscale_pass::WholeZoom`, `[VERA] WholeZoom=`, on by default;
  details in `vera20k/docs/zoom-one-pass.md`). 178% draws at 200%, 1.26
  times the pixels. M2, 10 consecutive scrolling frames at 178%, aligned by
  the best whole-pixel shift: pixels off by more than 24 fell from 3.9% to
  1.8%, mean difference 5.8 to 4.8. CPU draw time unchanged; the GPU cost is
  to be measured on Windows (`-WholeZoom 0` for the old path).
- **Bridge deck joints.** The owner judged the concrete high bridge's deck
  joints a bug: retail shows a faint 1-pixel line, the HD pictures a dark
  band of uneven width and a kink in the lane lines at every cell. Cause:
  the pieces abut along their long edges pixel for pixel (the HD silhouettes
  equal the retail ones), but RA2 HD's `BRIDGE` pictures are not continuous
  across that edge. Measured across the joints of a self-tiled piece, in
  steps along the travel axis: retail dips about 10 levels for one pixel, HD
  about 20 levels over several, and the yellow lines drift 1-3.5 pixels
  across a piece. Fix in the art (`phase1/tools/fix_bridge_seams.py`, run on
  the 2x and the 4x `BRIDGE.tem.png`; originals in
  `phase1/work/bridge-orig`): the bands along both long edges take the
  deck's texture from further in (lane marks keep their own texture and
  take only the band's mean colour difference), and the deck is shifted
  along the joint edges so every yellow line runs straight at the mean
  position of that line over the frames. In game at 200% and 178% (2x and
  4x) the joints no longer show and the lines run on
  (`runs.noindex/seams/bfix*`). The wooden bridges' dark plank gaps are
  retail's and were left alone.

## Windows results with whole zoom and 4x (2026-12-03, `phase1/work/win-results/win-20261203-220248-zip`)

Four runs on the Legion at 2560x1600: the look check (nov and vrr) with
whole zoom on, the same with `-WholeZoom 0`, the VERA set with 2x art and
again with `-Density 4`. Owner's look: scroll judder and tree shimmer are
gone in every run but the one without whole zoom; vrr works.

| run | avg FPS | 1% low | p99 ms | frames >= 50 ms |
| --- | --- | --- | --- | --- |
| look nov, whole zoom | 140.0 | 34.0 | 19.1 | 6 (max 158 ms) |
| look nov, straight | 176.8 | 51.7 | 17.1 | 0 |
| look vrr, whole zoom | 145.0 | 53.3 | 16.5 | 0 |
| look vrr, straight | 143.9 | 51.4 | 17.2 | 0 |
| hd dense 2x / 4x | 248.8 / 238.1 | 53.9 / 57.3 | 15.9 / 16.0 | 2 / 0 |
| hd overload 2x / 4x | 203.6 / 202.3 | 46.7 / 47.8 | 17.4 / 17.5 | 1 / 0 |
| hd inflow 2x / 4x | 66.4 / 65.2 | 29.4 / 29.9 | 29.6 / 30.1 | 3 / 1 |

With the packed mod, launch to the HD bridge atlas takes 13.7 s on the first
run (cold file cache) and 9.2-9.4 s after, with 2x and with 4x art alike.
Uncapped, whole zoom costs about a fifth of the frame rate (177 to 140 FPS);
under vrr both sit at the cap. 4x art costs 0-4%. The bridge joints still
showed in every run: the package on the Legion held the pictures from before
the art fix (the screenshots match the unfixed art; the current zip's
archives hold the fixed ones, and a loose unfixed picture over them brings
the joints back on the M2, `runs.noindex/seams/looseorig178`). A patch of the
two loose fixed pictures (`RA2HD-BridgeFix.zip`) goes over the old package,
since loose files win over archives. With it the owner saw no joints.

## Bridge heads (2026-12-03)

The owner then saw the two ends of the concrete bridge in another colour
than the deck, with the yellow lines a little off. The ends are not the
`BRIDGE` overlay but the theater's `BridgeSet` terrain templates (`ovrps05`
and `ovrps06` on the bench map), drawn from the art pack's terrain tiles.
Measured at 200% on the M2 (`runs.noindex/ends`, one art pixel per screen
pixel): retail's heads match the deck (asphalt 50-53 against 52-53, lines
within 1.5 pixels); RA2 HD's are up to 25% brighter and coarser (texture
contrast 8-9 against 6), and their lines sit 3-7 pixels off the deck's,
with steps between sub-tiles. The HD deck's lines lie exactly where
retail's do. `phase1/tools/fix_bridge_heads.py` repaints the head tiles from
a capture: it places each head cell on the shot from its cell and level
(`phase1/tools/iso_map.py` reads the map) and gives the heads' asphalt and
sidewalks the deck's colour and contrast through a smoothed local gain.

Its first version then shifted each head across the axis so the yellow
lines ran on at the deck's position. The owner found the lines still off
and the joint to the deck plainer than before: the shift varied across the
axis, so it resampled the asphalt into streaks along the road, and steps
of 2-3 pixels stayed where it changed between sub-tiles. The owner also
asked for straight lines where retail bends them. The tool now erases the
heads' own lane marks (mirroring the plain asphalt beside them) and draws
the deck's five lanes (three yellow lines, two white dash lines) on at the
deck's position, their coverage from the deck itself a whole number of
cells along, their colour the deck's through the heads' light. Only pixels the
capture shows as the art has them are sources (a source under the deck
overlay once painted a white patch onto a curb). After it, at the bench
view, the heads' asphalt is 51-55 against the deck's 52 (the HD originals
52-66), sidewalks 175-186 against 170-182, and the lines are a median 0.25
pixels from the deck's (p90 0.8; the HD originals 1.0 and 5.1); the larger
offsets left are where the lines end in rubble on the land. One step is
kept: past the curb jut of the north-east head the head's road is about 3
pixels wider, so the edge line runs that far off the curb.

The owner then pointed at the south-west joint between head and deck: it
still showed as a line. Across it the head's asphalt ran 49-51 for its last
3 pixels against 56 on both sides, and the lane marks drawn on the head were
brighter and pinker than the deck's, because the heads' light had been
fitted as a pure gain (0.77, pulled down by pixels under the deck) where it
is a gain of about 0.96 and a small lift. With the light refitted, and the
heads' colour at each distance from the joint moved to the deck's just
across it (fully at the joint, fading out 24 pixels in), the asphalt runs
57 into 56 at the south-west joint and 56 into 56 at the north-east one;
retail itself has a dip to 52.5 there. One deck-piece joint, a cell in from
the south-west head, keeps a small knot in the double line; it is in the
`BRIDGE` deck art, as in retail.

The owner then marked the railings, curbs and side faces at the joints:
they do not line up either. That is the heads' geometry, not their colour:
the HD heads are drawn a little wider and offset against the deck (at the
south-west near side the head's railing sits about 5 pixels lower and its
sidewalk as much wider), so each structure steps where the head starts.
Lane marks can be erased and redrawn, but railings and side faces belong to
the tiles' outlines and need the head art warped into the deck's geometry.
The owner chose to leave that to phase 2, where every head template needs
it. Originals in
`phase1/work/bridgehead-orig`; comparisons (retail, HD, fixed) in
`phase1/work/seams-compare/bridgehead_*`. Only the two templates on the
bench map are done: the other heads (`ovrps01-04`, `07-09`, `11`: the
other axis and the damaged heads) need a capture of a map that has them.

A first cell-edge audit of the same view (colour step across each edge of
equal-level cells, HD minus retail, by tile set) found no other tile set
with a marked seam: medians 4 levels or less (sand 3.8, cliff/water 2.1,
ramps 1.9, thick grass 1.7). Mismatches like the heads' come where art from
two sources meets, which an edge audit between tiles does not see.

## Closing phase 1 (2026-12-04)

The owner asked to close phase 1 against the acceptance list.

- **Fidelity (acceptance 2): met.** The dense scene (seed 1700, 1 human +
  7 AI) ran four times to frame 3100 on the M2, hidden at 2560x1600:
  HD mod with 2x art twice, no mod twice, with `VERA20K_PARITY_DIGEST`
  writing one digest a tick (entity count, credits per house, both random
  streams, and a hash of every entity's health and position). All four
  files are byte-identical over all 3100 ticks
  (`phase1/work/runs.noindex/fidelity`). The HD runs log `Mod in use:
  RA2HD` and the same 346 warnings as the runs without it; no refusals.
- **APOC "revision overwritten": not an art problem.** The v0.5
  resources hold one APOC revision (`r7-upper-seated`) at 2x and 4x; every
  voxel family ships both, and `convert_voxels.py` converted both into the
  same hash, the 4x one last. It now converts only the densest copy of a
  revision; the rebuilt APOC, LTNK, TELE and HTNK pictures are
  byte-identical to the installed ones.
- **"Infantry owner weights missing": not reproduced.** For every converted
  infantry picture the share of pixels with an owner weight is at least
  retail's share of remap pixels (16-31). The pictures with none (CIV*,
  JOSH, SPY) have no remap pixels in retail either.
- **Owner colour of the war factory, tesla coil and tank bunker: correct.**
  Their anims (`GGWEAP_A`, `NGTSLA_A/B`, `NGTBNK_A/B`) carry less owner
  colour than retail's, because RA2 HD moved the owner-coloured parts out
  of the anims: retail's tesla anim holds the whole coil with its fins,
  RA2 HD's only the lightning, and the fins are in the body (`NGTSLA`, 41%
  of its pixels carry an owner weight); retail's bunker anim holds the rim,
  RA2 HD's rim is in the bib (`NGTBNKBB`); the war factory's owner parts are
  in its body. Captures with these buildings owned by a gold and a green
  house (`phase1/work/colour/owner-colour-gold-green-hd-left-retail-right.png`,
  HD left) show the fins, the rim and the factory's trim in the house
  colour, as in retail. Skirmish always draws Neutral and Special in
  LightGrey (as retail does), so the captures used a temporary, reverted
  override of those two colours. Two differences are authored: RA2 HD's
  bunker rim is narrower and more shaded (its owner weight is full, median
  1.0), and its Allied flag is a fixed blue flag, where retail's is black
  with a few remap pixels.
- **Pooled 4x pages (a real bug, fixed).** 19 temperate members ship their
  4x pages as `lossless-four-pixel-pool-v1`: a pool of unique 4x4 blocks
  and a `map` page indexing it (RA2 HD's `tile_pack.py`). The converter
  read the pool as the page, so those pictures were noise: the Yuri
  construction yard's crane (`YGCNST_B`, the "crane pose"), the Soviet
  construction yard, iron curtain and missile silo buildups, the Allied
  yard buildup, and most Yuri building anims (`YGYARD_*`, `YGPPET_F-H`,
  `YGGNTC_F/H`, `YGTECH_A`, `YGPSYT_A`, `YAGRND_B`, `NGPSIS_A`).
  `convert_pictures.py` now rebuilds such pages before baking.
- **Buildup end frames (a real bug, fixed).** All 41 temperate buildups
  declare `paintedBuildup.completionPresentation = retained-idle-v1`: their
  last frame is blank and RA2 HD draws the finished building in its place
  (`BuildingConstructionCompletion.ts`: body, bib, first frame of the idle
  and active anims, a refinery's first only). VERA draws the frame, so each
  building blinked out at the end of its construction. The converter now
  bakes that art into the frame (`compose_completion`), and it matches
  retail's last buildup frame.
- Both fixes were checked by converting the whole mod again at 2x and 4x
  and comparing every decoded frame with the installed pictures: the 56
  pictures above changed and nothing else (`BRIDGE.tem.png` aside, whose
  installed copy carries the seam fix). They are installed in the 2x and 4x
  folders and packed again: the archives grew from 398 to 466 MiB (2x) and
  from 1450 to 1710 MiB (4x), as the repaired pictures now hold whole
  frames where they held noise or blanks.
- **Construction-yard crane: owner decision.** With the pooled pages fixed
  the Yuri and Allied yard anims follow retail's poses. The Soviet yard's
  production crane (`NGCNST_B`, `phase1/work/signoff/crane-ngcnst_b-*`) is
  RA2 HD's authored art: its arm swings less than retail's (retail lifts it
  high and out to the right, RA2 HD keeps it low). It converts faithfully,
  so it is as RA2 HD; redrawing it would be new art. The owner accepted it
  as it is (2026-12-04).
- **Memory (acceptance 4): no growth.** The inflow scene (about 1,000
  units) with 2x HD at 2560x1600, hidden on the M2, to frame 36,600 (ten
  minutes of game time, 18 minutes of wall time), RSS sampled every 2 s
  (`runs.noindex/memory`): after loading, RSS moved between 0.55 and
  1.1 GB with no trend (two-minute means 843, 811, 808, 884, 964, 647,
  780 MB). Peak RSS was 4.98 GB, in the first minute, while the atlases
  were built. HD picture caches peaked at 251 of 512 MiB and 177 of
  1024 MiB.
- **The 158 ms hitch: cause found, timing added.** It is an entity-atlas
  refresh: when the AI first builds a new kind of building (flak cannon,
  tank bunker, Yuri factory), `prepare_sprite_atlas` runs on the main
  thread before the raster goes to a worker. It took 141 ms on the cold
  first launch, 94 ms in another run, and 10-14 ms warm. It cannot be
  reproduced on the M2, so the refresh's log line now gives each step's
  time (`Sprite atlas: ... (ms: objects, building anims, buildups and
  bounds, doors and webs, effects and fallbacks, keys)`), to read on the
  Legion before choosing a fix.
- **Performance (acceptance 3): open.** On the Legion VERA beats RA2 HD in
  every scene, but the gate asks for VSync on, and the last VSync-on data
  is from before the fixes. The constant-density scene (inflow, about
  1,000 units) is bound by the simulation: tick 8.5 ms, p99 frame 28-30 ms
  with and without HD, so p99 <= 17.7 ms cannot hold there with or without
  the mod. The owner judged the performance good enough and dropped the
  p99 <= 17.7 ms gate as a hard criterion (2026-12-04); p99 stays a
  reported number. The VSync-on runs were recorded afterwards (the two
  gate-run sections below): met on both machines.
- **Sign-off captures (acceptance 1).** The same dense match, retail and HD
  2x, at 2560x1600 and 178% (RA2 HD's view), same frames, same camera
  (the simulation is identical, so the scenes match unit for unit), in
  `phase1/work/signoff`: `<cell>-f<frame>-pair.png` (HD left, retail
  right) and the full frames. The bases are at frames 2262 and 4524,
  where the benchmark camera path passes its centre.

- **Sign-off review fixes (2026-12-04).** The owner's review of the
  sign-off captures found two faults, both fixed:
  - The Soviet yard's crane (`NGCNST_C`) hid its claw behind the yard in
    one view. A picture's drawn rectangle seeds an anim's depth, and RA2
    HD crops its art tighter than retail's SHP frame (bottom row 186 vs
    194), so the whole anim sorted behind the body. The drawn rectangle
    now covers the retail SHP frame's (`render/picture_atlas.rs`), so
    every HD anim keeps retail's depth.
  - The Patriot's missiles, and every other building voxel gun (`NASAM`,
    `NAFLAK`, `GTGCAN`, `YAGGUN`, `NALASR`, `YAREFN`), drew retail voxels.
    `convert_voxels.py` now bakes RA2 HD's building turret packs into
    voxel pictures (5 new; `YAREFN`'s `smintur.vxl` already had one), and
    the building draw uses them
    (`app/presentation/instances/hd_building_guns.rs`). Checked on
    `phase1/work/maps/guns.map` at 178%: all HD, same place and facing as
    retail.
- **Fork committed and synced with upstream (2026-12-04).** The phase-1
  engine work is on `ra2hd/phase1` as seven topic commits plus the fork's
  notes and sync script (`vera20k/tools/ra2hd/README.md`,
  `sync_upstream.sh`), then merged with upstream `c2491ea98` (68 merged
  PRs since the base): 8 conflicting files, resolved by the notes' policy
  (upstream's structure, the fork's intent re-applied). After the merge
  the HD and no-HD digests are identical over 3100 ticks and the base
  captures look as before (`phase1/work/runs.noindex/sync`). Nothing is
  pushed.

## Windows gate run after the upstream sync (2026-12-04, `phase1/work/win-results/win-20261204-173518`)

Legion (5800H + RTX 3070 Laptop, 2560x1600 at 165 Hz, zoom 178%), VERA20K
only (`-VeraOnly -Passes 'uncapped capped'`), 2x HD art, whole zoom, the
package with the sign-off fixes. RA2 HD figures are the stored VSync-on run
on this PC (`win-20261203-102629`; its `dense` failed to start).

VSync on (the acceptance pass):

| scene | engine | avg FPS | 1% low | p99 ms | frames >= 50 ms | sim % | units (median) |
|---|---|---|---|---|---|---|---|
| overload | RA2 HD | 35.0 | 6.3 | | 502 | 73.7 | 158 |
| overload | VERA orig | 63.3 | 34.4 | 24.9 | 0 | 98.6 | 311 |
| overload | VERA HD | 66.1 | 30.8 | 30.3 | 0 | 98.4 | 311 |
| inflow | RA2 HD | 11.0 | 1.2 | | 1,121 | 18.2 | 806 |
| inflow | VERA orig | 51.4 | 29.1 | 31.5 | 2 | 84.1 | 961 |
| inflow | VERA HD | 50.9 | 27.9 | 32.0 | 3 (max 59 ms) | 83.2 | 961 |

VSync off: overload orig / HD 212.8 / 200.6 FPS, inflow 55.7 / 54.3 FPS.

- **Acceptance 3 on Windows: average FPS and 1% low beat RA2 HD's** in
  both measured scenes, HD on, VSync on (overload 1.9x / 4.9x, inflow
  4.6x / 23x). The HD stalls of the first run (97-149 frames over 50 ms,
  up to 0.74 s) are gone: overload has none, inflow 2-3 a run with HD and
  without (max 57-59 ms), so they are the simulation's, not HD's. "No frame
  >= 50 ms" therefore holds in overload and misses narrowly in inflow;
  p99 is reported only (owner, 2026-12-04).
- **The upstream sync changed the scenes.** Upstream's AI and rules
  changes keep more units alive: `dense` median 126 -> 218 units,
  `overload` 148 -> 311, at about the same frame rates as before. The
  `inflow` scene (about 960 units) got slower with and without HD: main
  thread 10.2 -> 12.3-12.7 ms a frame, simulation 92-95% -> 84% of real
  time, VSync-off FPS 69 / 65 -> 56 / 54. That is upstream engine cost, to
  watch at the next syncs.
- **`dense` is not valid in this run.** Since the sync the human House
  loses the `dense` match at frame 6751, before the 7700-frame leave point;
  the bench switch then waited on the score page (the owner pressed
  Continue by hand), and the score page's frames entered the statistics
  (simulation 413-632%). The fork now presses Continue on a score page
  whose match was decided, and presses it again while the page stays up
  (`app/external_launch.rs`, topic 8). The owner chose not to run `dense`
  again on Windows (2026-12-04): overload and inflow settle the gate there,
  and the M2's `dense` was run with the fix.
- **The 158 ms hitch did not come back.** Over the twelve runs the slowest
  entity-atlas refresh took 15.8 ms (the first, 28,778 sprites) and no
  frame took more than 61 ms.

## M2 gate run (2026-12-04, `results/mac-20261204-185840`, `-200720`, `-202107`)

M2 + 3840x2160 main display, VERA20K only, zoom 240%, 2x HD art, whole
zoom. The VSync-off `overload` and `inflow` runs come from the first
folder; its other runs were void (`dense` stopped on the early score page,
and four VSync-on runs were killed at launch because the bench binary was
overwritten in place during the run, with a build and a zip running
alongside). They were run again on a quiet Mac with the score-page fix
(`dense` in `-200720`, VSync-on `overload` and `inflow` in `-202107`).
RA2 HD figures: the 2026-12-02 run on this Mac and display.

VSync on (the acceptance pass):

| scene | engine | avg FPS | 1% low | p99 ms | frames >= 50 ms | units (median) |
|---|---|---|---|---|---|---|
| dense | RA2 HD | 46.8 | 11.7 | | 82 | 110 |
| dense | VERA orig | 55.6 | 29.6 | 33.1 | 0 | 218 |
| dense | VERA HD | 48.2 | 27.8 | 34.5 | 2 (max 60 ms) | 218 |
| overload | RA2 HD | 40.2 | 10.1 | | 101 | 135 |
| overload | VERA orig | 54.2 | 28.6 | 33.8 | 0 | 311 |
| overload | VERA HD | 47.0 | 27.4 | 34.4 | 0 | 311 |
| inflow | RA2 HD | 14.0 | 1.7 | | 1,300 | 818 |
| inflow | VERA orig | 37.9 | 23.9 | 39.2 | 1 | 957 |
| inflow | VERA HD | 35.0 | 19.9 | 45.5 | 24 (max 88 ms) | 961 |

VSync off, HD: dense 49.1 / 28.7, overload 46.6 / 26.1, inflow 29.5 /
20.3 (orig 55.9 / 32.2, 54.4 / 27.1, 32.7 / 21.3).

- **Average FPS and 1% low beat RA2 HD's in every scene with HD on**:
  dense +3% / 2.4x, overload +17% / 2.7x, inflow 2.5x / 11.7x, with up to
  twice RA2 HD's units on the map. The dense average margin is thin.
- **HD stalls are gone here too**: HD dense 81 -> 2 frames over 50 ms,
  overload 36 -> 0. Inflow keeps 24 (max 88 ms, simulation at 82% of real
  time); original art has 1 there, so on the M2 that scene is still partly
  HD's cost. "No frame >= 50 ms" holds in overload only.
- **The M2 is GPU-bound at 4K**: the main thread spends 3.4-4.5 ms a frame
  in dense and overload while frames take about 21 ms, and original art
  stops at 55 FPS too. The 240% zoom is drawn at 300% and resampled (whole
  zoom), which cost about a fifth of the frame rate on the Legion. Against
  2026-12-02 the average dropped (HD dense 53.1 -> 48.2) while 1% low rose
  (11.1 -> 27.8); the scenes also hold about twice the units since the
  upstream sync. GPU time is not readable from these runs (no timestamp
  readback on Metal here).
- `dense`'s tick count is abnormal (about 90,000 ticks for 6,551 game
  frames), so its simulation percentage is left out; its frame times cover
  105 s of presented frames, the length of the match, and stand.

## Phase 1 result (2026-12-04)

All four acceptance items are met:

1. **Visual**: the owner reviewed the sign-off captures; the two faults
   found (the Soviet yard crane's depth, retail building guns) were fixed,
   shown to the owner (`phase1/work/signoff/v2`) and committed at the
   owner's request.
2. **Fidelity**: HD and no-HD parity digests identical over 3100 ticks,
   after the upstream sync and after the last fixes.
3. **Performance**: with HD on and VSync on, VERA20K's average FPS and 1%
   low beat RA2 HD's on the Legion (overload, inflow) and on the M2 (all
   three scenes). Frames of 50 ms or more remain in inflow on both
   machines (2-3 on the Legion with and without HD, 24 on the M2) and two
   in the M2's dense; p99 is reported only (owner, 2026-12-04).
4. **Memory**: no growth over ten game-minutes of inflow; peak RSS 4.98 GB
   while the atlases load.

The fork is on `ra2hd/phase1` (local, not pushed), the bench package is
`RA2HD-Phase1-Bench.zip`. What phase 1 left is listed below and taken
over by `docs/phase2-plan.md`.

## Follow-ups

- Bridge heads on the other axis and the damaged heads; then the wooden
  and train bridge heads against their decks.
- Phase 2: register the HD bridge heads' railings, sidewalks and side faces
  to the deck's geometry (straight, outline included, joined to the cliff
  and land), for every head template; phase 1 only matched colour and lane
  marks.
- Audit more maps for seams where terrain tiles meet pictures (bridge heads,
  low bridges and roads, walls). Planned for phase 2 as one sweep: a
  capture per theater and bridge kind, `fix_bridge_heads.py` generalised
  to both axes and to the other bridge kinds, and an audit that measures
  colour and line steps where two art sources meet.
- Windows: the 158 ms atlas-refresh hitch was not seen again (slowest
  refresh 15.8 ms in the gate run); if it returns on a cold first launch,
  read the refresh's step times and move the slow step off the main thread.
- Upstream cost in `inflow`: since the 2026-12-04 sync the main thread
  takes about 2 ms more a frame at about 960 units (Legion 10.2 -> 12.5
  ms, with and without HD); compare at each sync. The extra time is all in
  the draw pass (`frame_cost.draw_ms` 8.6 -> 10.6-11.1 ms; `service_ms`
  1.6 -> 1.7, `tick_ms` 8.6 -> 8.8), while `overload` with twice the units
  since the sync draws as before (2.3 -> 2.4 ms). Upstream also changed the
  AI, so the scene differs between the builds: an A/B of the pre-sync
  build (`3b985f4fb`, the fork before the first merge `6b97b91e6`) and
  the current one (after later syncs too) on the same scene, compared per kind of drawn
  object, tells an upstream draw cost (fix or revert that change in the
  fork) from a changed scene (nothing to do). The owner chose this over
  rolling the whole fork back (2026-12-04); phase 2 W4.3 does it.
- M2 at 4K is GPU-bound (about 21 ms a frame against 3.5 ms of main
  thread): measure whole zoom off there (240% drawn straight instead of at
  300% and resampled), or a cheaper resample, before choosing its default
  per machine.
- The `dense` scene's frame-cost tick count is abnormal since the sync
  (about 90,000 ticks for 6,551 frames); find what counts them before the
  next bench.
- Constant density: the simulation tick (8.5 ms at 1,000 units on the
  5800H) sets the p99 frame time; a VSync-on p99 gate there needs the tick
  cheaper or spread across frames, which is engine work, not HD work.
- Variable refresh: measure again with the fixed gate and DirectX 12, then
  decide the default.
- G-SYNC on the Legion's panel: the indicator stayed off with Vulkan and
  DirectX 12; check the panel's G-SYNC support and the MUX mode.
- Bridge atlas twin memory (about 230 MB): crop the bodies on desktop as
  the browser build does.
- Pack `hd_art/pack` (terrain tiles and voxels) as well, if Windows load
  still suffers from loose files.
- Whole zoom with a moving wheel zoom draws straight; a sub-pixel camera
  offset in the resample would also smooth the 1.78-pixel scroll steps.
- Loading: game-pixel copies of the pictures for the atlas, the 2x files read
  only when the camera zooms in; and a smaller first picture page upload.
