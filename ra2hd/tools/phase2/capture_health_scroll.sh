#!/bin/bash
# Phase 2: consecutive hidden 4K captures of a scrolling match with every
# health strip shown, to check that the strips scroll with their objects.
# Usage: capture_health_scroll.sh <vera20k binary> <out dir> [map] [wheel zoom %] [first frame] [shots]
# Bench settings: Options zoom 100, the wheel zoom held (VERA20K_CAMERA_ZOOM),
# HD art at 2x, whole zoom, edge pass on, [VERA] HealthBars=1 (always).
set -euo pipefail
eval "$(python3 "$(dirname "$0")/../ra2hd_paths.py" --shell)"  # RA2HD_* paths (ra2hd/config.toml)
bin="$1"; out="$2"
bench="$RA2HD_BENCH"
map="${3:-$bench/common/maps/p1_dense.map}"; zoom="${4:-240}"; first="${5:-300}"; shots="${6:-8}"
mkdir -p "$out/Mods"
ln -sfn "$bench/common/mods/RA2HD" "$out/Mods/RA2HD"
cp "$map" "$out/spawnmap.ini"
cat > "$out/config.toml" <<EOF
[paths]
ra2_dir = "$bench/common/yr"
settings_dir = "."
mod = "RA2HD"
[ini]
profile = "yr"
EOF
cat > "$out/VERA.INI" <<EOF
[VERA]
FullScreen=yes
Zoom=${OPTZOOM:-100}
Ares=Off
HdArt=yes
HdArtDensity=2
WholeZoom=yes
VSync=yes
RenderInterpolation=yes
OriginalAI=yes
HealthBars=1
EOF
countries=(0 8 0 8 0 8 9 9)
{
  printf '[Settings]\nName=Bench\nSide=%s\nColor=0\nPlayerCount=1\nSourceIndex=0\nSeed=1700\n' "${countries[0]}"
  printf 'GameSpeed=1\nScenario=spawnmap.ini\nCredits=10000\nAIPlayers=7\nShortGame=No\nSpecialHouseIsAlly=No\n'
  printf '[SpawnLocations]\n'; for i in 0 1 2 3 4 5 6 7; do printf 'Multi%d=%d\n' $((i+1)) $i; done
  printf '[HouseHandicaps]\n'; for i in 1 2 3 4 5 6 7; do printf 'Multi%d=0\n' $((i+1)); done
  printf '[HouseCountries]\n'; for i in 1 2 3 4 5 6 7; do printf 'Multi%d=%d\n' $((i+1)) "${countries[$i]}"; done
  printf '[HouseColors]\n'; for i in 1 2 3 4 5 6 7; do printf 'Multi%d=%d\n' $((i+1)) $i; done
} > "$out/spawn.ini"
frames=$(seq -s, "$first" $((first + shots - 1)))
(cd "$out" && VERA20K_SPAWN_HIDDEN_WINDOW=1 VERA20K_SPAWN_HIDDEN_SIZE=3840x2160 \
  VERA20K_CAMERA_ZOOM="$zoom" VERA20K_EDGE_SMOOTH=1 \
  VERA20K_SPAWN_SHOT_FRAMES="$frames" VERA20K_SPAWN_LEAVE_AT_FRAME=$((first + shots + 5)) \
  VERA20K_SPAWN_CAMERA_PAN="${PAN:-137,133}" \
  "$bin" -SPAWN > stdout.log 2>&1) || echo "exit status $?" > "$out/exit.txt"
ls "$out"/SCRN*.pcx 2>/dev/null | wc -l
