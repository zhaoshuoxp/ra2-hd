# Phase 4 plan: Windows Chinese font, one repository, public release

Drafted 2026-12-10, after phase 3 closed (fork `ra2hd/phase1` at
`dc0affed3`, every phase-3 item done, Windows play and a full campaign
run confirmed by the owner). Phase 2's plan left renaming, installers,
distribution and LAN/online for phase 4; this plan takes distribution.
LAN/online stays out.

## Goal

1. The Chinese UI text looks right on Windows, with a face the release
   may carry or read from the system.
2. The local work tree is cleaned: temporary and test files of phases 0-3
   are removed or archived, what is worth keeping is kept in one place.
3. One complete source repository: the VERA20K fork, the RA2 HD tools of
   phases 1-3, the docs, and the scripts that build the mod and the
   packages.
4. That repository replaces the content of the owner's Electron repo
   `github.com/zhaoshuoxp/ra2-hd`; the Electron files move into one
   folder (`electron/`), their history kept.
5. README in English and Simplified Chinese: the project comes from
   VERA20K, its HD art comes from the owner's own archived Electron RA2 HD
   (v0.5) resources.
6. A GitHub release with a macOS app and a Windows playable package, in
   the edition that needs the player's own EA installation. A second,
   complete unzip-and-play edition is built for the owner's own use only
   and never uploaded.

## What we know at the start

- **Fork**: `~/RA2HD/vera20k`, origin `github.com/yuriplanet/vera20k`
  (GPL-3.0, `LICENSE-GPL`, plus `LICENSES/` for Ares and KratosPP),
  upstream tag `v0.4.7`, 13974 commits, `.git` 616 MB; `target.noindex`
  32 GB of build output. Fork topics are listed in
  `tools/ra2hd/README.md`. Upstream syncs merge release tags only.
- **Electron repo**: `github.com/zhaoshuoxp/ra2-hd`, public, branch
  `main`, licence "Other", release `0.5` (2026-10-23), about 108 MB; its
  description says original game data is excluded. Top level: `art/`,
  `desktop/`, `docs/`, `public/`, `scripts/`, `src/` and the bun/vite
  files. The local clone `~/RA2remaster/ra2-hd` tracks
  `github.com/huangkaoya/redalert2` instead, so the work starts from a
  fresh clone of `zhaoshuoxp/ra2-hd`.
- **Mod**: `~/RA2HD/phase1/mod/RA2HD`, 7.0 GB (2x pictures at the root
  and in `expandmd90.mix` when packed, 4x 5.0 GB, `hd_art/pack` 639 MB,
  `widescreen/`, `languages/`, plus `art.ini`, `artmd.ini`,
  `conversion-report.json`). Packed for the bench by
  `phase3/tools/repack_mod.py`.
- **Packages today**:
  - `~/RA2HD-Phase2/RA2HD.app` (mod inside `Contents/Resources/Mods`, no
    game data; ad-hoc signed by `tools/ra2hd/build_app.sh`), with
    `RA2HD-Movies` beside it.
  - `~/RA2HD-Phase2-Bench` (15 GB): `common/yr` holds the retail game
    files (2.5 GB), `common/mods/RA2HD`, `mac/`, `windows/` (`build.ps1`
    builds from `vera20k-src` on the player's machine, `playable.ps1`
    writes `config.toml` with `ra2_dir`), bench scenes and the Electron
    harness. This is the shape of the owner's full edition.
  - Latest zip: `~/Desktop/RA2HD-Phase3-20261210-pm.zip`.
- **Game folder**: `config.toml` `[paths] ra2_dir`. Upstream's import
  wizard (`src/ui/asset_import.rs`) is Android only; the desktop shows a
  missing-installation card with Quit.
- **HD movies**: KingsZNHONE's HD movie pack (`RA2HD-Movies`, topic 35),
  a third party's share.
- **Chinese text** (`src/render/text_engine/hd_text.rs`,
  `ra2hd_result_banner.rs`, `ra2hd_cameo_names.rs`): Hiragino Sans GB W6
  read from macOS, never bundled; elsewhere the bundled
  `NotoSansCJKsc-Regular.otf` draws, which is lighter than the W6 the
  owner picked.
- **Local disk**: `~/RA2HD` inputs 17 GB, phase1 11 GB, phase2 5.6 GB,
  phase3 24 GB (mostly `work/runs.noindex`), vera20k 34 GB;
  `~/RA2HD-Phase2` 12 GB, `~/RA2HD-Phase2-Bench` 15 GB; older
  `~/RA2HD-Phase1-Bench` (the capture runs' `ra2_dir` still points at its
  `common/yr`).

## Work

### P1. Windows Chinese font

- Compare on one sheet, at the game's sizes (sidebar names, tooltips,
  dialogs, score tally, result banner): Hiragino Sans GB W6 (the
  reference), Microsoft YaHei Bold / UI Bold (read from
  `C:\Windows\Fonts\msyhbd.ttc`, never bundled, as Hiragino on macOS),
  Noto Sans CJK SC Medium and Bold (SIL OFL, may be bundled), and the
  current Regular.
- The owner picks. Expected shape: Windows reads YaHei from the system
  when present, the bundled OFL face (the chosen Noto weight) is the
  fallback everywhere else; baseline shift per face as Hiragino has.
- Same face for Traditional Chinese (Microsoft JhengHei / Noto Sans CJK
  TC), checked on the zh-TW strings.
- Check on Windows: shell menus, campaign browser, briefing, sidebar
  cameo names, score page, result banner, in English, zh-CN, zh-TW.
- Code: fork files only, thin hooks marked "RA2 HD fork"; tests,
  architecture guards; README topic.

### P2. Local cleanup

Done 2026-12-10 by the owner-approved list, `docs/phase4-cleanup-inventory.md`
(archive `~/RA2HD-Archive`, 322 items to the Trash, build output cleaned).

- Inventory first, nothing deleted before the owner approves it: every
  folder under `~/RA2HD`, `~/RA2HD-Phase1-Bench`, `~/RA2HD-Phase2`,
  `~/RA2HD-Phase2-Bench`, `~/RA2remaster` and old Desktop zips, with size
  and one of: keep (goes into the repo), keep local (inputs, the mod,
  retail data, movie pack), archive (records worth keeping outside the
  repo), delete (build output, capture runs, scratch, superseded
  packages and benches).
- Records worth keeping: `docs/`, `phase*/work/*.md`, the art "orig"
  folders that back art fixes (`phase1/work/*-orig*`), perf records.
- Deletion is by the owner's list; prefer moving to the Trash, and
  `cargo clean` style removal for build output. Re-point anything that
  still reads a removed path (capture `ra2_dir`, scripts).

### P3. One repository

- Layout (draft):
  - repository root: the VERA20K fork as it is (so upstream release tags
    keep merging), branch `ra2hd/phase1` becomes `main`;
  - `ra2hd/tools/`: the phase 1-3 tools (conversion, art fixes, repack,
    capture and mission scripts), with paths made relative or
    configurable instead of `~/RA2HD/...`;
  - `ra2hd/docs/`: the phase plans, reports and work records (images
    only where small; large capture sets stay local);
  - `ra2hd/packaging/`: app build (`build_app.sh`), Windows
    package, release scripts;
  - `electron/`: the old Electron project (P4).
- Not in git: the mod and other generated art, retail data, RA2 HD
  sources, movie packs, captures, build output. `.gitignore` covers them;
  a check refuses files over 50 MB and any retail file names (`*.mix`
  outside test fixtures, `*.csf`, `*.bik`, retail INI copies).
- Scope (owner, 2026-12-10): the repository does not have to reproduce
  the development. It holds the code, the packaging scripts and, as a
  record, the tools and docs; the finished mod ships as release volumes.
  A clean machine needs a fresh clone, the mod volumes and a game
  install: `cargo build --release`, then
  `ra2hd/packaging/build_packages.sh` writes the macOS app and the
  Windows package. A rebuild of the mod from the converters was dropped
  (the owner first chose converters plus an art-fix overlay, then this).
- Done (2026-12-10, topic 41): `ra2hd/` in the fork (`tools/phase0`-
  `phase4`, `docs/`, `packaging/`, `README.md`); paths from
  `ra2hd/tools/ra2hd_paths.py` (`RA2HD_<KEY>`, else the gitignored
  `ra2hd/config.toml`); `packaging/check_repo.py`; `tools/ra2hd/` stays
  where it is (the code names it). The work tree's originals are kept;
  removing them is the owner's call.
- Licence: the engine and the fork are GPL-3.0; the release ships the
  source that built it (the tag). The Electron code keeps its own
  licence in `electron/`. The HD art's terms are stated in the README.

### P4. Rehome on `zhaoshuoxp/ra2-hd`

- Before any change: tag the current `main` `electron-v0.5`; the `0.5`
  release stays.
- On a branch: move the Electron files into `electron/` (one commit,
  history kept by `git mv`), then merge the fork's history
  (`--allow-unrelated-histories`), so both histories stay and upstream
  VERA20K tags still merge.
- Remotes: `origin` the owner's repo, `upstream` VERA20K. Push only after
  the owner reviews the branch; then the branch replaces `main` (owner,
  2026-12-10).
- Repo description and topics updated by the owner or with the owner's
  OK.
- Done (2026-12-10): tag `electron-v0.5` on `0c859426e` (main and release
  0.5), pushed with the owner's OK. Branch `ra2hd/rehome`: the fork
  (`ra2hd/phase1`) as the main line, merged with one commit that moves
  the Electron files into `electron/` (`git mv`, trees checked equal on
  both sides), then the remotes renamed (`upstream` VERA20K with pushes
  blocked, `origin` the owner's repo; `sync_upstream.sh` follows).
  Pushed as a branch for the owner's review; `main` untouched.
- Owner (2026-12-10): before `main` is replaced, GitHub Actions are
  turned off in the repository's settings (upstream's nightly and
  capability tests run on a schedule on the default branch; nightly
  would try to publish a dev release); P6 turns on what it needs.
  `main` is replaced after the P5 READMEs are on the branch.

- Closed 2026-12-10 on the owner's OK: the repository's Actions turned
  off (Settings, `actions/permissions` enabled=false), then `main`
  replaced by `ra2hd/rehome` at `d8a744d07` (a fast-forward: the old
  `main`, `0c859426e`, is in the new history). Tags and release `0.5`
  untouched; the `ra2hd/rehome` branch kept on GitHub.

### P5. README (English and Chinese)

- `README.md` (English) and `README.zh-CN.md` (Simplified Chinese),
  linked to each other at the top. Done 2026-12-10; the owner then made
  Simplified Chinese the front page: `README.md` is Chinese and the
  English one is `README.en.md`.
- Contents: what it is (Red Alert 2 and Yuri's Revenge in the VERA20K
  engine with HD art); credit to VERA20K (link, licence, the fork's
  changes in `tools/ra2hd/README.md`); the HD art comes from the owner's
  archived Electron RA2 HD v0.5 resources (`electron/`, release `0.5`);
  the player needs their own copy of the games (EA App / Steam C&C
  Ultimate Collection or retail); install and first run on macOS and
  Windows; features (HD art 2x/4x, campaigns, trainer, HD screens,
  HD movies); building from source; known limits; credits (VERA20K,
  Ares/KratosPP licences, KingsZNHONE for the HD movie pack, which its
  author shared publicly).
- Screenshots from fresh captures, small enough for git.

### P6. Release

- **Two editions**:
  - **Full (owner only, never uploaded)**: unzip and play, game data
    inside, like today's bench package; built by the same script with a
    `--with-game-data <dir>` switch; kept local.
  - **Public (uploaded)**: no EA files. On first run it asks for the
    player's game folder, checks the files it needs (names and sizes or
    hashes of the RA2 and YR archives), and writes `ra2_dir` (it reads
    the folder in place, or copies only if the owner prefers). Detection
    of common install places first (EA App, Steam, Origin, a retail CD
    install; Windows registry keys), then a folder picker on both
    platforms. Both RA2 and YR modes are checked.
- **Audit of the public edition**: list every file with its origin (own
  code/art, RA2 HD derived, retail derived, third party). Retail-derived
  files (the mod's `art.ini` / `artmd.ini` copies, any string tables,
  anything taken from a retail archive) do not ship as they are: they are
  generated at first run from the player's files plus a fork-owned patch,
  or the engine reads retail plus the patch (owner agreed, 2026-12-10).
  The HD movie pack is uploaded with credit to KingsZNHONE, who shared
  it publicly (owner, 2026-12-10).
- **Packages**:
  - macOS: `RA2HD.app`, Apple Silicon only, ad-hoc signed, not
    notarised (owner, 2026-12-10); README explains opening an unsigned
    app.
  - Windows: a prebuilt `vera20k.exe` with the mod and the first-run
    setup, no Rust needed on the player's machine; built on the owner's
    Windows machine or by a GitHub Actions Windows runner.
  - The 7 GB mod is the same for both: uploaded once as shared volumes,
    with small per-platform program packages (owner agreed, 2026-12-10);
    the movie pack as its own volumes.
- **Volumes**: GitHub allows at most 2 GiB per release file; split
  into about 1.9 GB volumes (7z volumes `.7z.001...`, or plain split
  parts with a join step), each with a SHA-256 in `SHA256SUMS.txt`;
  README gives the steps on both platforms.
- **Release**: tag `v1.0.0` on `main` (owner, 2026-12-10), notes in English and Chinese, assets uploaded with
  `gh release`. Draft first; the owner publishes.
- **Check before publishing**: download the uploaded assets on a clean
  folder, join, verify hashes, first run on macOS and Windows with only
  an EA install, play a skirmish and one mission in each edition (RA2
  and YR).

## Order

1. P1 Windows font, owner's test on Windows.
2. P2 inventory, owner's approval, cleanup.
3. P3 repository and package build.
4. P4 rehome (owner reviews before push).
5. P5 READMEs.
6. P6 public-edition first run, audit, packages, draft release, owner
   publishes; the full edition built locally.

## Owner decisions and gates

- Before acting: deleting local files (P2 list), pushing to or
  rewriting `zhaoshuoxp/ra2-hd`, changing its description, creating
  tags, uploading release assets, publishing the release.
- Decided (owner, 2026-12-10): folder `electron/`; the new history
  replaces `main`; version `v1.0.0`; retail-derived files generated from
  the player's install plus a patch; one shared set of mod volumes; the
  HD movie pack uploaded with credit to KingsZNHONE.
- Also decided: Apple Silicon only (no Intel macOS build), no
  notarisation (ad-hoc signed; the README explains opening it).
- Decided (owner, 2026-12-10, P1): the Chinese face where the system has
  no Hiragino is Noto Sans CJK SC Medium, bundled; Windows does not read
  Microsoft YaHei. Fork topic 40 (`b46bb2dd2`); comparison sheet
  `phase4/work/p1-cjk-face-sheet.png`. Owner confirmed on Windows
  (2026-12-10); P1 done.
- Decided (owner, 2026-12-10, P6): first run reads the game folder in
  place (nothing copied; patch-generated files go into the mod's own
  folder); the Windows `vera20k.exe` is built by a GitHub Actions
  Windows runner (Actions turned back on only for that one manually
  started workflow, asking the owner each time); volumes are 7z volumes
  (`.7z.001`...), store only, about 1.9 GB each. README front page in
  Simplified Chinese (`README.md`), English in `README.en.md`
  (`3bd3d8bfb`, pushed to `main`).

## Acceptance

1. Chinese text on Windows in the chosen face, owner confirmed.
2. Cleanup done by the approved list; nothing the repo or packages need
   is lost.
3. A fresh clone plus the mod volumes and a game install builds both
   packages, which play.
4. `zhaoshuoxp/ra2-hd` holds the new project at the root and the
   Electron project in its folder, both histories intact, `electron-v0.5`
   tagged.
5. README in English and Chinese with the VERA20K and Electron RA2 HD
   credits.
6. A published release whose assets contain no EA files, which joins,
   verifies, and plays on macOS and Windows from an EA install; the full
   edition built for the owner.
