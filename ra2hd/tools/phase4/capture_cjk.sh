#!/bin/bash
# Phase 4, P1: HD captures in Chinese with the Mac's Hiragino or, with
# BUNDLED=1, the bundled Noto Sans CJK SC Medium that Windows draws.
#   capture_cjk.sh <label> shell <route>        a --shell-capture page
#   capture_cjk.sh <label> match <leave> <shots>  a hidden skirmish
# Env: BIN (default: the fast build), LANG_TAG (zh-CN), BUNDLED (0/1),
#   EXTRA_ARGS (more --shell-capture switches, such as --wide-main-menu),
# SIZE (2560x1600), SCRIPT (a trainer test script, match only), ZOOM (100),
# EXTRA_VERA (more [VERA] lines, e.g. "WideMainMenu=yes").
set -euo pipefail
eval "$(python3 "$(dirname "$0")/../ra2hd_paths.py" --shell)"  # RA2HD_* paths (ra2hd/config.toml)
label="$1"; kind="$2"
bin="${BIN:?set BIN to the vera20k binary}"
yr="$RA2HD_GAME"
mod="$RA2HD_MOD"
size="${SIZE:-2560x1600}"
out="$RA2HD_WORK/phase4/work/runs.noindex/$label-$(date +%Y%m%d-%H%M%S)"
mkdir -p "$out/Mods"
ln -s "$mod" "$out/Mods/RA2HD"
cat > "$out/config.toml" <<EOF
[paths]
ra2_dir = "$yr"
settings_dir = "."
mod = "RA2HD"
[ini]
profile = "yr"
EOF
cat > "$out/VERA.INI" <<EOF
[VERA]
FullScreen=yes
Zoom=${ZOOM:-100}
Ares=Off
HdArt=yes
HdArtDensity=2
WholeZoom=yes
VSync=no
OriginalAI=yes
Language=${LANG_TAG:-zh-CN}
RA2HDTrainer=yes
${EXTRA_VERA:-}
EOF
envs=(VERA20K_HD_ART=1)
[ "${BUNDLED:-0}" = 1 ] && envs+=(VERA20K_RA2HD_BUNDLED_CJK=1)
case "$kind" in
  shell)
    route="$3"
    (cd "$out" && env "${envs[@]}" "$bin" --mod RA2HD --shell-capture "$route" \
      --width "${size%x*}" --height "${size#*x}" --cursor-x "${CURSOR_X:-$(( ${size%x*} / 2 ))}" --cursor-y "${CURSOR_Y:-$(( ${size#*x} / 2 ))}" \
      --language "${LANG_TAG:-zh-CN}" --output "$out/shots" ${EXTRA_ARGS:-} > stdout.log 2>&1) || echo "exit $?" > "$out/exit.txt"
    ;;
  match)
    leave="$3"; shots="$4"
    # A single-player base map (phase2/tools/make_base_map.py) fills the
    # sidebar with cameos.
    cp "${MAP:-$RA2HD_WORK/phase4/work/base_allied.map}" "$out/spawnmap.ini"
    printf '[Settings]\nName=P1\nSide=0\nColor=0\nIsSinglePlayer=Yes\nScenario=spawnmap.ini\nSeed=1700\nGameSpeed=1\nDifficultyModeHuman=1\nDifficultyModeComputer=1\n' > "$out/spawn.ini"
    (cd "$out" && env "${envs[@]}" VERA20K_SPAWN_HIDDEN_WINDOW=1 VERA20K_SPAWN_HIDDEN_SIZE="$size" \
      VERA20K_SPAWN_SKIP_MOVIES=1 VERA20K_SPAWN_LEAVE_AT_FRAME="$leave" VERA20K_SPAWN_FRAME_COST=1 \
      VERA20K_SPAWN_SHOT_FRAMES="$shots" VERA20K_RA2HD_TRAINER_SCRIPT="${SCRIPT:-}" "$bin" -SPAWN > stdout.log 2>&1) || echo "exit $?" > "$out/exit.txt"
    ;;
esac
grep -h "HD text:" "$out/stdout.log" | head -2 || true
echo "$out"
