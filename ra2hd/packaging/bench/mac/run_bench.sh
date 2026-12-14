#!/bin/bash
# Phase-1 VERA20K benchmark launcher (macOS).
# Usage: run_bench.sh <map> <label> [leave_at_frame] [game_speed] [hd:0|1] [hidden:0|1] [credits]
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
map="$1"; label="$2"; seconds="${3:-130}"; speed="${4:-0}"; hd="${5:-0}"; hidden="${6:-0}"; credits="${7:-10000}"
bin="${VERA20K_BIN:-$here/vera20k}"
yr="$(cd "$here/../common/yr" && pwd)"
out="${RESULTS_DIR:-$here/../results}/$label-$(date +%Y%m%d-%H%M%S)"
mkdir -p "$out"
cp "$map" "$out/spawnmap.ini"
mod_line=""
if [ -n "${HD_MOD:-}" ]; then
  # HD_MOD=/path/to/ModFolder: linked into this run's settings folder.
  mkdir -p "$out/Mods" && ln -s "$HD_MOD" "$out/Mods/$(basename "$HD_MOD")"
  mod_line="Mod=$(basename "$HD_MOD")"
fi
hdart=no; [ "$hd" = 1 ] && hdart=yes
# Since VERA20K v0.5.0 the startup paths are VERA.INI's [Paths] (there is no
# config.toml); the run's folder is the working directory, so its VERA.INI
# is the profile and the settings stay beside it.
cat > "$out/VERA.INI" <<EOF
[Paths]
GameDir=$yr
$mod_line
[INI]
Profile=yr
[VERA]
FullScreen=yes
Zoom=${ZOOM:-200}
Ares=Off
HdArt=$hdart
HdArtDensity=${HD_DENSITY:-2}
WholeZoom=${WHOLE_ZOOM:-yes}
VSync=${VSYNC:-yes}
HighRefreshRateInBattle=${HIGH_REFRESH:-no}
RenderInterpolation=yes
OriginalAI=yes
EOF
# Slot sides must match make_bench_map.py --sides 0,1,2,0,1,2,0,1:
# country 0 Americans, 8 Russians, 9 YuriCountry.
countries=(${COUNTRIES:-0 8 9 0 8 9 0 8})
{
  printf '[Settings]\nName=Bench\nSide=%s\nColor=0\nPlayerCount=1\nSourceIndex=0\nSeed=1700\n' "${countries[0]}"
  printf 'GameSpeed=%s\nScenario=spawnmap.ini\nCredits=%s\nAIPlayers=7\nShortGame=No\nSpecialHouseIsAlly=No\n' "$speed" "$credits"
  printf '[SpawnLocations]\n'; for i in 0 1 2 3 4 5 6 7; do printf 'Multi%d=%d\n' $((i+1)) $i; done
  printf '[HouseHandicaps]\n'; for i in 1 2 3 4 5 6 7; do printf 'Multi%d=0\n' $((i+1)); done
  printf '[HouseCountries]\n'; for i in 1 2 3 4 5 6 7; do printf 'Multi%d=%d\n' $((i+1)) "${countries[$i]}"; done
  printf '[HouseColors]\n'; for i in 1 2 3 4 5 6 7; do printf 'Multi%d=%d\n' $((i+1)) $i; done
} > "$out/spawn.ini"
extra=()
[ "$hidden" = 1 ] && extra+=(VERA20K_SPAWN_HIDDEN_WINDOW=1)
pmset -g therm > "$out/therm-before.txt" 2>&1 || true
start=$(date +%s)
if [ "$hidden" = 1 ]; then
  (cd "$out" && env "${extra[@]+"${extra[@]}"}" VERA20K_SPAWN_HIDDEN_SIZE="${HIDDEN_SIZE:-3840x2160}" ${HD_ENV:-} \
    VERA20K_SPAWN_FRAME_COST="${FROM_FRAME:-120}" \
    VERA20K_SPAWN_LEAVE_AT_FRAME="$seconds" \
    VERA20K_SPAWN_CAMERA_PAN="${PAN:-137,133}" \
    "$bin" -SPAWN > stdout.log 2>&1) || echo "exit status $?" > "$out/exit.txt"
else
  # Visible runs go through a LaunchServices bundle so macOS activates the
  # window (a background-launched window stays occluded and is parked).
  cat > "$here/next_run.env" <<EOF
export RUN_DIR="$out"
export VERA_BIN="$bin"
export VERA20K_SPAWN_FOCUS=1
export VERA20K_SPAWN_FRAME_COST="${FROM_FRAME:-120}"
export VERA20K_SPAWN_LEAVE_AT_FRAME="$seconds"
export VERA20K_SPAWN_CAMERA_PAN="${PAN:-137,133}"
EOF
  if [ -n "${VERA20K_HD_ART_PACK:-}" ]; then
    echo "export VERA20K_HD_ART_PACK=\"$VERA20K_HD_ART_PACK\"" >> "$here/next_run.env"
  fi
  for kv in ${HD_ENV:-}; do echo "export $kv" >> "$here/next_run.env"; done
  open -n -W "$here/VeraBench.app" || echo "exit status $?" > "$out/exit.txt"
fi
echo "wall_seconds=$(( $(date +%s) - start ))" >> "$out/exit.txt"
pmset -g therm > "$out/therm-after.txt" 2>&1 || true
echo "$out"
