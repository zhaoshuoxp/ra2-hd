# RA2 HD: tools, records and packaging

The repository root is the VERA20K fork (its changes are listed by topic
in `tools/ra2hd/README.md`). This folder holds everything else that makes
RA2 HD: the scripts that build the packages, and, as a record, the
converters that turned the Electron RA2 HD v0.5 art into a VERA20K mod,
the art fixes, the capture and mission scripts and the phase plans.

| Folder | What |
|---|---|
| `tools/phase0` | the phase-0 feasibility bench (CPU headroom, campaign loads) |
| `tools/phase1` | converters: object pictures, terrain tiles, voxel units; bridge fixes; MIX packing; the phase-1 bench maps |
| `tools/phase2` | every theater, the RA2 edition, UI art, text, menu scene, edition page, health pips; shadow, wobble and seam fixes; inventories and checks |
| `tools/phase3` | campaign art, loading pages, score and campaign backdrops, trainer icons, mission runs and sweeps, mod repacking |
| `tools/phase4` | Chinese text captures |
| `tools/ra2hd_paths.py` | where the tools find their inputs (`config.toml`) |
| `packaging/` | `build_packages.sh`, `check_repo.py`, the Windows package scripts and README, the bench package's scripts |
| `docs/` | the phase plans (`phase1-vertical-slice.md` ... `phase4-plan.md`), inventories and the phase-3 mission records |

## Building the game

The HD mod is not in git: it is RA2 HD derived art (and a few files made
from the retail game). It comes as the release's mod volumes; join them
and unpack the mod folder, then point `mod` in `ra2hd/config.toml` (from
`config.example.toml`) at it. The player's own Red Alert 2 / Yuri's Revenge
installation supplies the game data.

```bash
cargo build --profile shipping --bin vera20k
ra2hd/packaging/build_packages.sh ~/RA2HD-packages --no-build
```

`build_packages.sh` writes `RA2HD.app` (macOS, Apple Silicon, with the mod
inside) and `RA2HD-Windows` (this source, the Windows setup, build and
play scripts, the packed mod), each with the HD movie pack (`movies`,
shared by KingsZNHONE) when it is there. `--with-game-data DIR` adds a game
folder for the owner's own full edition, which is never uploaded.

Before committing, `python3 ra2hd/packaging/check_repo.py` refuses files
over 50 MB and retail game file names among the fork's files.

## The development tools

`ra2hd/tools` and `ra2hd/docs` are the record of how the mod was made, kept
as they were used (with their machine paths moved into
`ra2hd/tools/ra2hd_paths.py`). They are not needed to build or play, and
rerunning them is not expected to give the released mod byte for byte: the
mod also carries art fixed by hand and pictures matched from engine dumps
over the phases. They read the Electron RA2 HD project (`electron`,
`resources`), a retail game folder (`game`) and a work tree (`work`).
