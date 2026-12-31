#!/bin/bash
# Phase-3 W0 trainer test run (macOS, hidden window): a -SPAWN skirmish or
# campaign mission with the trainer on and a scripted list of trainer steps
# (VERA20K_RA2HD_TRAINER_SCRIPT, src/app/ra2hd_trainer_test.rs).
# Usage: run_trainer.sh <label> <script> [leave_at_frame] [shots]
#   MAP=<file.map>           skirmish map (default: the bench dense map)
#   CAMPAIGN=<SCENARIO.MAP>  play a campaign mission instead (SIDE=0|1, RA2=1,
#                            DIFF_HUMAN=0|1|2, SEED=, GAME_SPEED=)
#   HD=1|0                   HD art (default 1); LANG_TAG=en|zh-CN|zh-TW
#   HIDDEN_SIZE=WxH, ZOOM=N  window size and zoom; NOMOD=1 plays without the mod
#   SKIP_MOVIES=0            play movies (default 1: every movie ends at once)
#   EXTRA_INI=<Key=value>    more [VERA] lines, e.g. RA2HDText=no
#   SKIRMISH_SIDE=<country>  the skirmish player's country (0 America, 9 Yuri)
set -euo pipefail
eval "$(python3 "$(dirname "$0")/../ra2hd_paths.py" --shell)"  # RA2HD_* paths (ra2hd/config.toml)
label="$1"; script="$2"; leave="${3:-2000}"; shots="${4:-}"
bin="${VERA20K_BIN:-$RA2HD_WORK/phase3/work/vera20k-trainer}"
yr="$RA2HD_GAME"
mod="${HD_MOD:-$RA2HD_MOD}"
out="$RA2HD_WORK/phase3/work/runs.noindex/$label-$(date +%Y%m%d-%H%M%S)"
mkdir -p "$out"; mod_line="Mod=RA2HD"
if [ "${NOMOD:-0}" = 1 ]; then
  mod_line=""
else
  mkdir -p "$out/Mods"
  ln -s "$mod" "$out/Mods/RA2HD"
fi
hdart=yes; [ "${HD:-1}" = 0 ] && hdart=no
ra2mode=no; [ "${RA2:-0}" = 1 ] && ra2mode=yes
# Since VERA20K v0.5.0 the startup paths are VERA.INI's [Paths]; the run's
# folder is the working directory, so its VERA.INI is the profile.
cat > "$out/VERA.INI" <<EOF
[Paths]
GameDir=$yr
$mod_line
[INI]
Profile=yr
[VERA]
FullScreen=yes
Zoom=${ZOOM:-100}
Ares=Off
HdArt=$hdart
HdArtDensity=${DENSITY:-2}
WholeZoom=yes
VSync=no
RenderInterpolation=yes
RA2Mode=$ra2mode
Language=${LANG_TAG:-en}
RA2HDTrainer=yes
${EXTRA_INI:-}
EOF
if [ -n "${CAMPAIGN:-}" ]; then
  human="${DIFF_HUMAN:-1}"
  printf '[Settings]\nName=Trainer\nSide=%s\nColor=0\nIsSinglePlayer=Yes\nScenario=%s\nSeed=%s\nGameSpeed=%s\nDifficultyModeHuman=%s\nDifficultyModeComputer=%s\n' \
    "${SIDE:-0}" "$CAMPAIGN" "${SEED:-1700}" "${GAME_SPEED:-1}" "$human" $((2 - human)) > "$out/spawn.ini"
else
  cp "${MAP:-$RA2HD_BENCH/common/maps/p1_dense.map}" "$out/spawnmap.ini"
  countries=(0 8 9 0 8 9 0 8)
  {
    printf '[Settings]\nName=Trainer\nSide=%s\nColor=0\nPlayerCount=1\nSourceIndex=0\nSeed=1700\n' "${SKIRMISH_SIDE:-0}"
    printf 'GameSpeed=0\nScenario=spawnmap.ini\nCredits=10000\nAIPlayers=7\nShortGame=No\nSpecialHouseIsAlly=No\n'
    printf '[SpawnLocations]\n'; for i in 0 1 2 3 4 5 6 7; do printf 'Multi%d=%d\n' $((i+1)) $i; done
    printf '[HouseHandicaps]\n'; for i in 1 2 3 4 5 6 7; do printf 'Multi%d=0\n' $((i+1)); done
    printf '[HouseCountries]\n'; for i in 1 2 3 4 5 6 7; do printf 'Multi%d=%d\n' $((i+1)) "${countries[$i]}"; done
    printf '[HouseColors]\n'; for i in 1 2 3 4 5 6 7; do printf 'Multi%d=%d\n' $((i+1)) $i; done
  } > "$out/spawn.ini"
fi
start=$(date +%s)
(cd "$out" && env VERA20K_SPAWN_HIDDEN_WINDOW=1 VERA20K_SPAWN_HIDDEN_SIZE="${HIDDEN_SIZE:-1920x1080}" \
  VERA20K_SPAWN_SKIP_MOVIES="${SKIP_MOVIES:-1}" VERA20K_SPAWN_LEAVE_AT_FRAME="$leave" VERA20K_SPAWN_FRAME_COST=1 \
  VERA20K_SPAWN_SHOT_FRAMES="$shots" VERA20K_RA2HD_TRAINER_SCRIPT="$script" ${EXTRA_ENV:-} \
  "$bin" -SPAWN > stdout.log 2>&1) || echo "exit status $?" > "$out/exit.txt"
echo "wall_seconds=$(( $(date +%s) - start ))" >> "$out/exit.txt"
echo "$out"
