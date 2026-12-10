#!/bin/bash
# Phase-0 campaign smoke run: load one campaign scenario through -SPAWN with no
# player input, run it to a frame, and keep the logs and result.
# Usage: run_campaign.sh <SCENARIO.MAP> <side 0|1> [leave_at_frame] [ra2:0|1]
set -euo pipefail
eval "$(python3 "$(dirname "$0")/../ra2hd_paths.py" --shell)"  # RA2HD_* paths (ra2hd/config.toml)
here="$(cd "$(dirname "$0")" && pwd)"
scenario="$1"; side="$2"; leave="${3:-5400}"; ra2="${4:-0}"
bin="${VERA20K_BIN:-$RA2HD_REPO/target/release/vera20k}"
yr="$RA2HD_GAME"
out="$here/runs/camp-$(echo "$scenario" | tr 'A-Z' 'a-z' | sed 's/\.map$//')-$(date +%Y%m%d-%H%M%S)"
mkdir -p "$out"
cat > "$out/config.toml" <<EOF
[paths]
ra2_dir = "$yr"
settings_dir = "."
[ini]
profile = "yr"
EOF
ra2mode=no; [ "$ra2" = 1 ] && ra2mode=yes
printf '[VERA]\nAres=Off\nRA2Mode=%s\n' "$ra2mode" > "$out/VERA.INI"
printf '[Settings]\nName=Bench\nSide=%s\nColor=0\nIsSinglePlayer=Yes\nScenario=%s\nSeed=1700\nGameSpeed=1\nDifficultyModeHuman=1\nDifficultyModeComputer=1\n' \
  "$side" "$scenario" > "$out/spawn.ini"
start=$(date +%s)
(cd "$out" && env VERA20K_SPAWN_HIDDEN_WINDOW=1 ${CAMP_ENV:-} VERA20K_SPAWN_SKIP_MOVIES=1 VERA20K_SPAWN_LEAVE_AT_FRAME="$leave" \
  VERA20K_SPAWN_FRAME_COST=1 "$bin" -SPAWN > stdout.log 2>&1) || echo "exit status $?" > "$out/exit.txt"
echo "wall_seconds=$(( $(date +%s) - start ))" >> "$out/exit.txt"
echo "$out"
