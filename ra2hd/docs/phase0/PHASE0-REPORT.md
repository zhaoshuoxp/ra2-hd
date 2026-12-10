# Phase 0: VERA20K migration gate (2026-12-02)

Goal: decide whether moving RA2 HD onto a renamed fork of VERA20K
(`YuriPlanet/vera20k` at `66332f6`, v0.4.5) is worth pursuing, before any
migration work. Scope: performance under the RA2 HD M4.1 workload, a first HD
art conversion, and an unattended smoke run of every campaign mission.

## Environment

- Same host as RA2 HD M4.1: MacBook Air M2 (8 CPU / 10 GPU cores, 24 GiB), macOS,
  AC power, low-power mode off, DELL S2722QC main display 3840x2160 @ 60 Hz.
- VERA20K release build (Rust 1.99), wgpu Metal backend, local branch
  `phase0-measure` with measurement-only switches (no gameplay change):
  camera pan path, full present/tick traces, exact hidden window size,
  frame-triggered screenshots, movie skip for unattended campaign runs,
  self-focus and occlusion override for launches from a background process.
- Retail data: the YR install from `RA2remaster/Resource`; HD art from
  `RA2remaster/ra2-hd/.local/hd-packs`.

## Workload

`maps/bench_*.map` is YR `xmp27t8.map` (Long March) with appended triggers:
the map is revealed at second 1; at second 8 each of the 8 starts receives 48
(`dense`) or 96 (`overload`) units, half vehicles and half infantry, whose
teams patrol through the centre to the opposite start, attacking on the way.
1 human + 7 Hard (Brutal) AI, `AINearestEnemy=yes`, seed 1700, GameSpeed 1
(about 62.5 ticks/s; RA2 HD used 67.5). `sustained` = dense with 100,000
credits. `overload90` = overload at the 90 ticks/s speed. Window 3840x2160,
zoom 200% (the same visible battlefield as RA2 HD's 1920x1080 logical view),
camera path `centre + (sin(t/180)*850, sin(t/360)*450)`. Frames 200-7700
(about 120 s) are counted.

Differences from the RA2 HD contract: units arrive by reinforcement instead of
direct placement; no extra buildings are pre-placed; the human issues no
production orders in `sustained`; attrition is faster (385 -> 81 units within
about 45 s in `dense`, RA2 HD: 392 -> 88 over 120 s).

Two earlier series were discarded and kept under `runs/invalid-*`: the first
had idle armies (an unreachable centre waypoint), the second ran under shroud.

## Results

The Mac was locked during this work (loginwindow covered both displays), so no
window could be presented. All formal runs therefore used the hidden offscreen
window at 3840x2160. Their present intervals follow the hidden loop's pacing,
not the display, and are not frame-rate results. GPU time could not be read in
hidden mode (timestamp readbacks never completed). What these runs do measure
is the main thread's CPU time per frame and the simulation tick time.

| Scene | Main thread CPU / frame (draw + match service) | Sim tick mean / p99 / max | Sim throughput |
| --- | ---: | --- | ---: |
| dense, original art | 2.73 + 0.41 = 3.14 ms | 0.88 / 2.06 / 25.7 ms | 98.6% |
| overload, original art | 2.95 + 0.39 = 3.34 ms | 1.26 / 3.55 / 31.8 ms | 98.7% |
| sustained, original art | 2.75 + 0.42 = 3.17 ms | 0.90 / 1.96 / 25.8 ms | 98.6% |
| overload @ 90 ticks/s | 3.32 + 0.44 = 3.76 ms | 1.23 / 3.30 / 31.1 ms | 98.7% |
| dense, HD 2x pack | 2.79 + 0.42 = 3.21 ms | 0.91 / 2.10 / 32.3 ms | 98.5% |
| overload, HD 2x pack | 2.99 + 0.40 = 3.39 ms | 1.29 / 3.57 / 31.0 ms | 98.6% |

For comparison, RA2 HD M4.1 on the same host (4X, native 4K, high shadows) spent
5.71 ms update + 5.53 ms render submission + 5.08 ms simulation = 16.33 ms of
CPU per callback in `sustained`, and 18.05 ms in `overload`. VERA20K runs the
simulation on its own thread, so its tick does not add to the frame.

Throughput is about 98.6% of the nominal 62.5 Hz in every run (about 61.6
ticks/s). That looks like pacer quantization rather than overload, but it was
not investigated. Single tick spikes of 25-38 ms occur in every run.

## HD art conversion prototype

`convert_shp_hd.py` maps RA2 HD SHP-member packs to VERA20K's HD art pack:
it decodes the retail SHP, hashes each frame as VERA20K does (FNV-1a 64 of the
stored rectangle's size and palette indices), crops the frame from the RA2 HD
4X page and resamples it to 2x. Of 280 temperate SHP manifests, 274 matched the
retail SHA-256 exactly; 13,546 unique frames were written in 46 s (276 MB).
They cover 60% of the frames a dense battle actually draws (the rest are
environment objects, effects and terrain, which live in other RA2 HD pack
families). `shots/compare-base.png` shows original vs converted Soviet
buildings. HD art did not measurably change CPU cost. A single skirmish already
used 2 of VERA20K's 4 HD pages.

## Campaign smoke run

All 40 missions (YR 7 Allied + 7 Soviet; RA2 mode 2 training + 12 Allied + 12
Soviet) loaded through `-SPAWN` and ran 3,000 frames (about 50 s) unattended,
with movies skipped: no crash, no load failure, no early defeat. The logs show
no unsupported trigger, event or script warnings; one message concerns a
bridge repair animation. The other warnings are data and asset diagnostics:
New Urban tile sizes, missing sidebar repair/sell frames, unknown AI trigger
IDs. This shows that every mission loads and starts. It does not show that any
mission can be completed; that needs scripted play or playtesting per mission.
Screenshots: `shots/camp-strip.png`.

## Gate verdict

- CPU and simulation: **pass, with about 5x headroom** over RA2 HD at the same
  workload (about 3.1-3.8 ms vs 16-18 ms per frame).
- On-screen frame rate and GPU time at 4K: **not measured**. Run
  `./visible_suite.sh` from an unlocked session (about 15 minutes, full screen).
  The gate needs p95 frame interval <= 16.7 ms with HD on.
- Campaigns: **pass for loading and opening**; completion is unverified.
- HD art: **2x conversion works** for SHP frames. 4X, terrain, environment
  objects, voxel vehicles (RA2 HD has 8 headings; VERA20K pictures need 32) and
  the 4-page HD cap with no eviction need engine work.

## Fidelity note

VERA20K documents "sim-scale deviations" from gamemd that change gameplay
details for performance (docs/scale-benchmark.md): per-object random streams,
team updates every fourth frame, capped path searches in jams, and patrol scan
spreading. These conflict with "keep original behavior" and must be reviewed
(made switchable or reverted) in the fork.

## Addendum: on-screen runs (user present, 2026-12-02 evening)

Vsync on, 4K full screen, frames 200-7700 (`runs/visible-suite-*.jsonl`, rerun
`vis-orig-dense-20261202-182633`). Intervals are taken at the main thread's
hand-off, not at scanout, so they include pairs of early/late hand-offs.

| Scene | Avg FPS | p50 / p95 / p99 / max ms | Intervals > 22 ms | Stalls >= 50 ms |
| --- | ---: | --- | ---: | ---: |
| original dense (rerun) | 58.97 | 16.6 / 21.8 / 26.0 / 114 | n/a | 8 |
| original overload | 59.89 | 16.7 / 17.7 / 19.0 / 35 | 0.3% | 0 |
| original sustained | 59.80 | 16.6 / 20.3 / 23.8 / 37 | 2.0% | 0 |
| HD 2x dense | 59.78 | 16.6 / 20.5 / 23.5 / 37 | 2.4% | 0 |
| HD 2x overload | 59.15 | 16.6 / 20.1 / 26.4 / 35 | 3.0% | 0 |
| HD 2x sustained | 59.84 | 16.6 / 19.9 / 22.3 / 33 | 1.1% | 0 |

The strict M4.1 gate (p95 <= 16.7 ms) is not met as measured. Metal HUD frame
counters confirm 57-60 presented frames per second from the OS side. The Mac
auto-locks when idle, which invalidates on-screen runs; `caffeinate -d -i -u`
now guards them.

Uncapped (no vsync):
- VERA20K `VSync=no` alone stays at 60, because macOS delivers RedrawRequested
  once per refresh. With a direct-render switch (`VERA20K_SPAWN_UNCAPPED=1`)
  a short dense run fell to 44.9 FPS: main thread draw rose to 8.4 ms and sim
  throughput dropped to 67%. Saturating the fanless M2 starves the sim thread;
  uncapped FPS is not a valid capacity measure on this host.
- RA2 HD Electron with `--disable-gpu-vsync --disable-frame-rate-limit`
  (`scripts/m4/benchmark-uncapped.mjs`): dense 54.8 FPS (p50 14.9 ms, p95
  33.2, p99 71.2; CPU 6.0 update + 7.5 submission + 3.6 sim); overload 24.6
  FPS (p95 70.3 ms, sim ratio 58.5%). The overload run may have overlapped an
  auto-lock and needs a guarded rerun.
- GPU frame time is still unavailable: the wgpu timestamp readbacks never
  complete, and Metal HUD log fields are redacted as private.

## Addendum: voxel and 2x/4X comparisons

- VERA20K's built-in 2x voxel raster did not engage in any tested
  configuration (pixel-identical to original, no debug tint). By design it only
  refines original voxel colours. `shots/mtnk-orig-vs-ra2hd.png` shows original
  1x vs RA2 HD Grizzly art at the same 4K/200% scale. The user decided to keep
  their 8-heading art via an engine change.
- 4X at 4K/200%: 4X art shown by the GPU (half-scale mip) vs 2x baked offline
  with a premultiplied box filter: PSNR 41.0 dB, mean |d| 0.54/255 over 12
  frames, i.e. identical within 8-bit rounding. Lanczos baking is sharper (36.7
  dB vs the GPU result) with slight ringing. VERA20K's hard alpha cut (coverage
  < 0.5 discarded) visibly stair-steps edges (`shots/ab-2x-4x-edges*.png`).
  Shipping only 2x (baked from retained 4X masters) is supported by this
  result, provided the renderer gains soft (coverage-weighted) edges.

## Addendum: MacBook Pro M5 Pro, built-in display (2026-12-02)

Package `RA2HD-Bench` run by the user locally (no auto-lock), built-in
3456x2234 at 120 Hz, power connected. RA2 HD v0.5 from `/Applications`
(4X, native output, shadows 3). VERA20K surface was 3456x2168 (about 3% fewer
pixels). Raw data: `phase0/m5/run-20261202-192959/`.

| Engine / run | Avg FPS | 1% low | p50 / p95 / p99 / max ms | >= 50 ms | CPU per frame |
| --- | ---: | ---: | --- | ---: | --- |
| RA2 HD dense, no vsync | 137.8 | 35.8 | 6.3 / 13.7 / 19.0 / 311 | 8 | 2.9 + 3.2 + 0.9 ms (one thread) |
| RA2 HD overload, no vsync | 110.7 | 24.4 | 7.1 / 20.8 / 28.4 / 395 | 14 | 3.5 + 3.8 + 1.4 ms |
| RA2 HD sustained, no vsync | 115.5 | 31.0 | 7.6 / 15.7 / 22.5 / 306 | 11 | 3.4 + 3.3 + 1.4 ms |
| RA2 HD dense / overload / sustained, vsync | 109.0 / 95.2 / 104.9 | 22-30 | p99 20-30, max 315-876 | 11-16 | similar |
| VERA20K original, no vsync (3 scenes) | 102.4-109.4 | 35.6-55.9 | 9.2-9.7 / 12-13 / 13.7-18.5 / 38-43 | 0 | main 1.9-2.2 ms; sim 0.7-1.0 ms on its own thread |
| VERA20K HD 2x, no vsync (3 scenes) | 103.1-110.9 | 45.7-55.2 | 9.1-9.6 / 12-13 / 13.5-15.2 / 40-41 | 0 | same |
| VERA20K vsync (6 runs) | 62.4-62.5 | 41-43 | 16.0 / 21-23 / 22.5-23.3 / 25-115 | 0-1 | 2.5-2.8 ms |

Validity notes:
- The VERA20K vsync runs drew one picture per simulation tick (62.5/s):
  the game window lost focus right after activation in every run, and VERA20K
  disables render interpolation while unfocused. They are not a 120 Hz
  result. The no-vsync runs are unaffected as throughput measurements (their
  extra pictures repeat frames).
- GPU bound check (M2, hidden, no vsync, same dense scene): 3840x2160 121 FPS
  (p50 8.2 ms, main thread 3.4 ms) vs 1920x1080 521 FPS (1.8 ms). VERA20K's
  frame cost at high resolution is dominated by GPU work, not CPU.

Reading:
- Average throughput on a strong GPU: **no gain**. RA2 HD's no-vsync average
  is equal or higher (111-138 vs 102-111 FPS).
- Frame pacing: **large gain**. VERA20K had no stall >= 50 ms (RA2 HD 8-16 per
  run), worst frame about 40 ms (RA2 HD 300-880 ms), 1% low 36-56 vs 24-36,
  p99 13.5-18.5 vs 19-28 ms.
- CPU: VERA20K uses about a quarter of RA2 HD's main-thread time and runs the
  simulation on another thread, which matters for larger battles and weaker
  CPUs.
- GPU: VERA20K's renderer is heavier per pixel. Holding 4K60 on an M2-class
  GPU would need GPU work in VERA20K, the same kind of renderer optimization
  a migration was meant to avoid.
- RA2 HD's remaining problem on this machine is stalls (first-use mesh and
  texture preparation, GC), not average frame cost.

### Heavy phase vs light phase (M5 Pro, no vsync)

Both armies attrit: RA2 HD ends at 92 / 104 / 242 units (dense / overload /
sustained, from 392 / 776 / 392); VERA20K's lowest counts are 81 / 143 / 81
(its `sustained` has no human production, so it is lighter than RA2 HD's).
Splitting each window at 30 s:

| Run | RA2 HD first 30 s | RA2 HD rest | VERA20K first 30 s | VERA20K rest |
| --- | ---: | ---: | ---: | ---: |
| dense | 82.8 FPS | 156.1 | 91.4 (1% low 37-41, p99 20) | 115-117 |
| overload | 46.1 (worst second 12) | 132.2 | 79-81 (1% low 29, p99 33) | 110 |
| sustained | 74.3 | 129.3 | 91-92 | 114-117 |

VERA20K's advantage grows with load (overload heavy phase +75%); with few
units RA2 HD is faster, because VERA20K has a higher fixed GPU cost per frame.
