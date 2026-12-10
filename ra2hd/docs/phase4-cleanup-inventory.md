# Phase 4, P2: local cleanup inventory

Made 2026-12-10, after P1 (fork `ra2hd/phase1` at `b46bb2dd2`). Nothing
here has been deleted or moved. Sizes are `du -sh` (an APFS clone counts in
full, so two folders that are clones of each other may take less disk than
their sum).

Classes:

- **repo**: goes into the one repository in P3 (`ra2hd/tools`,
  `ra2hd/docs`, `ra2hd/packaging`); stays where it is until then.
- **keep local**: inputs, the mod, retail data, movie packs, playable
  packages; never in git.
- **archive**: records worth keeping outside the repo, moved to one place,
  `~/RA2HD-Archive/` (proposed), with the same sub-paths.
- **delete**: build output, capture runs, scratch, superseded packages;
  moved to the Trash (build output by `cargo clean`).

## Summary

| Class | About | Main items |
|---|---|---|
| delete | 74 GB | `vera20k/target.noindex` 37 GB, capture runs 27 GB, `~/RA2HD-Phase1-Bench` 5.7 GB, phase scratch ~4 GB |
| archive | 2.3 GB | art-fix originals, sign-off and bench results, phase-3 captures |
| keep local | ~99 GB | Electron RA2 HD v0.5 app + resources, mod, retail install, movie packs, KingsZNHONE share, the two current packages |
| repo | < 50 MB | fork (git), tools, docs, records |

## `~/RA2HD` (96 GB)

| Path | Size | Class | Note |
|---|---|---|---|
| `vera20k/` (source, `.git` 629 MB) | 1.1 GB | repo | the fork; becomes the repository root |
| `vera20k/target.noindex/` | 37 GB | delete | Cargo output (`owned-worktrees` 29 GB, `release` 8.2 GB); `cargo clean`. Tools that call `target/release/asset` need `cargo build --release --bin asset` again |
| `docs/` | 46 MB | repo | plans and reports; image folders (`phase2-report` 23 MB, `phase2-terrain-signoff`, `phase2-ui-retail`, `phase2-bridges`, `phase2-seams`) only where small, the rest archive (decided in P3) |
| `inputs/app/Red Alert 2 HD.app` | 17 GB | keep local | the archived Electron RA2 HD v0.5 app with its resources |
| `phase0/` | 1.5 MB | repo | scripts and `PHASE0-REPORT.md`; `VeraBench.app` and `maps/` stay out of git |
| `phase1/mod/RA2HD` | 7.0 GB | keep local | the mod (generated; rebuilt by the P3 build) |
| `phase1/tools`, `phase2/tools`, `phase3/tools`, `phase4/tools` | 1 MB | repo | paths made configurable in P3 |
| `phase1/bench` | 74 MB | keep local | imported by a phase-1 tool (`sys.path`); its scripts go to the repo in P3 |
| `phase1/bench-template` | 302 MB | delete | superseded by `~/RA2HD-Phase2-Bench`; no script reads it |
| `phase1/retail` | 1 MB | keep local | retail-derived |
| `phase1/cleanup-list.txt` | 8 KB | archive | phase-1 cleanup record |
| `phase1/work/runs.noindex` | 1.0 GB | delete | capture runs |
| `phase1/work/*-orig*` (`seam-fix-orig` is `fix_terrain_seams.py`'s default `--keep`; `anim-shadow-orig2` 1.1 GB, `anim-shadow-orig` 225 MB, `buildup-steady-orig` 58 MB, `seam-fix-orig`, `bridge-orig`, `gun-shade-orig`, `anim-wobble-orig`, `bridgehead-orig`, `fountain-orig2`) | 1.4 GB | archive | the pictures art fixes started from |
| `phase1/work/retail-cache`, `terrain-dump` | 166 MB | keep local | tools read them by default (retail-derived) |
| `phase1/work/win-results`, `signoff` | 321 MB | archive | Windows bench results, sign-off sheets |
| `phase1/work/facings`, `package-selfcheck`, `ra2hd-inflow-test3`, `seams-compare`, `ab4k-compare`, `mtnk*.png`, logs | 533 MB | delete | scratch |
| `phase1/work/colour` | 49 MB | archive | house-colour capture the fork README's topic 1 check names |
| `phase1/work/maps` (`anims`, `guns`, `pile`), `phase2/work/maps` (11 maps) | 2.5 MB | keep local | check maps the README and tools name; built from retail maps, so P3 decides whether a generator goes to the repo instead |
| `phase1/work/m2-sharing-cpu.tsv`, `reference.pal` | 96 KB | archive | M2 measurement, palette |
| `phase2/work/runs.noindex` | 2.7 GB | delete | capture runs |
| `phase2/work/bridges` `runs*`, `shots*`, `seam-shots*` | 1.7 GB | delete | bridge capture runs and shots; the record is `docs/phase2-bridges` |
| `phase2/work/bridges` `survey.sh`, `survey_pack.sh`, `add_reveal.py`, `ext/` | 1.2 MB | repo | the survey scripts `seam_audit.py` names |
| `phase2/work/bridges/*.map` (24) | 3 MB | keep local | survey maps, built from retail maps |
| `phase2/work/retail-cache`, `terrain-dump`, `inventory` | 728 MB | keep local | tools read them by default |
| `phase2/work/perf-records`, `w43`, `w43-ab`, `w41`, `win-results` | 400 MB | archive | perf and W4 records (`w41_summary.py` reads `w41` by default; P3 makes it an argument) |
| `phase2/work/hp`, `seams*`, `splash-gpt`, `fonts`, `pips`, `cliftop`, `fix8-patch`, `healthbar-patch` | 153 MB | delete | scratch and old patches (the fixes are in git) |
| `phase2/work/cursor` | 0.4 MB | keep local | `convert_ui.py` reads it (`CURSOR_SOURCE`) |
| `phase2/work/*.json`, `*.log` | 0.5 MB | archive | conversion reports |
| `phase3/work/runs.noindex` | 23 GB | delete | capture and mission runs |
| `phase3/work/*.md`, `sweep-w1-normal.txt`, `w4/` (routes), `w5/` | 5 MB | repo | W0-W6 records, mission routes |
| `phase3/work/captures` | 136 MB | archive | W0/W5 evidence (`capture_trainer_bar.sh` writes there; P3 makes it an argument) |
| `phase3/work/w2` | 1.2 GB | delete, but `vera-hooks.md`, `electron-survey.md`, `emblem-frames.json` go to repo | dumps and composed pages, now in the mod |
| `phase3/work/saves` | 27 MB | archive | W6 save tests |
| `phase3/work/vera20k-trainer` | 117 MB | keep until P3 | default binary of `run_trainer.sh`; P3 points it at the build |
| `phase3/work/vera20k-release`, `vera20k-pretrainer-4cbd6a586` | 232 MB | delete | old binaries |
| `phase3/work/fid-*`, `load-sweep`, `*.out` (about 200 files), logs | 15 MB | delete | parity and mission scratch (results are in the W4 records) |
| `phase4/work/runs.noindex`, `bin` | 455 MB | delete | P1 captures and binary |
| `phase4/work/p1-*.png`, `p1_font_sheet.py`, `base_allied.map` | 7 MB | repo (sheet, script) / archive (shots) | P1 record |

## `~/RA2HD-Phase1-Bench` (5.7 GB): delete

Its `common/yr` is byte-identical to `~/RA2HD-Phase2-Bench/common/yr`,
`common/maps/p1_dense.map` too, and `mac/run_bench.sh` exists there. Before
deleting, three scripts are re-pointed to `~/RA2HD-Phase2-Bench`:
`phase3/tools/run_trainer.sh`, `phase4/tools/capture_cjk.sh`, and the fork's
`tools/ra2hd/sync_upstream.sh` (`RA2HD_BENCH` default; a fork commit). Its
`results/` (38 MB, phase-1 bench results) go to the archive first.

## `~/RA2HD-Phase2` (12 GB): keep local

The playable `RA2HD.app` (7.1 GB, mod inside) and `RA2HD-Movies` beside it
(5.2 GB). Replaced by the release packages in P6.

## `~/RA2HD-Phase2-Bench` (15 GB): keep local

The owner's full edition shape (retail data inside): `common/yr`,
`common/mods/RA2HD`, `RA2HD-Movies`, `mac/`, `windows/`. P6 builds the full
edition from the scripts; until then this is the Windows test package.
`results/` (12 MB) archive when the bench retires.

## `~/RA2remaster` (47 GB): keep local

| Path | Size | Class | Note |
|---|---|---|---|
| `ra2-hd/` (`.local` 21 GB, `node_modules` 484 MB, `.git` 126 MB) | 22 GB | keep local | the Electron project and its canonical resources (`.local`, read by the conversion tools); P4 starts from a fresh clone of `zhaoshuoxp/ra2-hd`, so this clone stays as the input |
| `Resource/` | 2.7 GB | keep local | the original retail install (same files as the bench `common/yr`, plus `__Installer`) |
| `KingsZNHONE的红警2分享/` | 17 GB | keep local | the third-party share (HD movie source 12 GB, DVD Unity remake 4.5 GB, voice packs) |
| `RA2-HD-Movie-Pack-downloaded-1080p-r1.zip` | 5.2 GB | keep local | the movie pack as downloaded; P6 uploads it with credit |
| `showcase-20261024/`, `outputs/` | 70 MB | keep local | the owner's showcase material |
| `PROJECT-LAYOUT.md`, `AGENTS.md` | 8 KB | keep local | Electron workspace notes (mention folders that no longer exist) |

The movie pack exists four times: the zip, `ra2-hd/.local/media` (5.5 GB),
and `RA2HD-Movies` in both packages; the two `RA2HD-Movies` are needed
beside their programs, the other two are the sources.

## Desktop

| Path | Size | Class |
|---|---|---|
| `RA2HD-Phase4-P1-update-20261210.zip` | 102 MB | delete once unzipped on Windows |

The older phase zips are gone (the owner emptied the Desktop).

## Order once approved

1. Archive: move the archive rows to `~/RA2HD-Archive/` keeping sub-paths.
2. Re-point the three scripts to `~/RA2HD-Phase2-Bench`; check one
   `run_trainer.sh` run.
3. `cargo clean` in `vera20k`; then rebuild `release` `asset` and
   `vera20k` if a tool needs them.
4. Move the delete rows to the Trash.
5. Check: the default paths of `phase1-4/tools` all exist (a script lists
   every absolute path in them); `run_trainer.sh` and a hidden capture run.

## Done (2026-12-10, owner approved the list as it stands)

1. Archive: 35 items moved to `~/RA2HD-Archive/` (2.4 GB) under their
   sub-paths, plus `phase3/work/cleanup-20261208.txt` (the phase-3
   cleanup record, not listed above). `phase3/work/w3/movie-survey.md`
   stays for the repo.
2. Re-pointed to `~/RA2HD-Phase2-Bench`: `phase3/tools/run_trainer.sh`,
   `phase4/tools/capture_cjk.sh`, and the fork's
   `tools/ra2hd/sync_upstream.sh` (local commit `118fe5ea8`). A
   `run_trainer.sh` run against it reached frame 200 and quit normally.
3. Build output: `cargo clean` alone removed only the `target` symlink;
   it was put back and `cargo clean --target-dir target.noindex` removed
   45.1 GiB; `target.noindex` was made again, empty. The release `asset`
   and `vera20k` were rebuilt for the tools' defaults.
4. Trash: 322 items moved by Finder (each can be put back), including
   `~/RA2HD-Phase1-Bench`, the four `runs.noindex`, the phase scratch, the
   `w2` intermediates and the Desktop update zip. Disk space returns when
   the owner empties the Trash.
5. Check: of the 33 absolute paths the tools name, the missing ones are
   output folders the scripts create (`mkdir -p`) and one input that was
   already gone before this cleanup:
   `phase3/tools/make_trainer_icons.py` reads
   `phase2/work/runs.noindex/w13/sidebar-dump-*`, removed by an earlier
   cleanup (the icons it made are in the mod); P3 makes it an argument.
   Tools whose defaults point into the archive (`fix_terrain_seams.py
   --keep`, `w41_summary.py`) need the path given until P3.

`~/RA2HD` is now 26 GB (was 96 GB).
