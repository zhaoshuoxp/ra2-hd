#!/bin/bash
# Phases 1-2: RA2 HD (Electron) vs VERA20K on this Mac's main display.
#
#   ./mac/run_all.sh                  VSync off (the default play setting)
#   PASSES="uncapped capped" ...      also the VSync-on pass
#   PASSES="uncapped vrr" ...         also VSync on + high refresh in battle,
#                                     the G-SYNC / FreeSync setting (VERA20K only)
#   LOOK=1 ./mac/run_all.sh           look check: HD dense for 45 s with VSync
#                                     off, then with VSync on + high refresh
#   QUICK=1 ./mac/run_all.sh          5-minute self-check (not a measurement)
#   ARTS=hd ...                       VERA20K with the RA2 HD mod only (skip the
#                                     original-art runs; default: "orig hd")
#   SCENES=dense ...                  only these scenes (default: "dense overload inflow")
#   SCENES=theaters ...               phase 2: the inflow scene on a large map of
#                                     each other theater (snow, urban, desert,
#                                     new urban, lunar; VERA20K only)
#
# Scenes (same rules in both engines, see README): dense, overload, inflow.
# VERA20K runs original art and the RA2 HD mod (HD); its zoom is set so it
# shows the same map area as RA2 HD (RA2 HD always shows 900 game pixels of
# height: zoom = display height / 900).
set -uo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/.." && pwd)"
case "$root" in
  "$HOME/Desktop"*|"$HOME/Documents"*|"$HOME/Downloads"*|*" "*)
    echo "Move this folder to your home folder (e.g. ~/RA2HD-Phase1-Bench), with no spaces in the path."
    exit 1;;
esac
app="${RA2HD_APP:-/Applications/Red Alert 2 HD.app}"
vera_only="${VERA_ONLY:-${LOOK:-0}}"  # 1: VERA20K runs only (compare with an earlier folder's RA2 HD runs)
[ "$vera_only" = 1 ] || [ -x "$app/Contents/MacOS/RA2 HD Editions" ] || { echo "RA2 HD app not found at $app (set RA2HD_APP=..., or VERA_ONLY=1)"; exit 1; }
node_rt="$here/Electron.app/Contents/MacOS/Electron"
node() { ELECTRON_RUN_AS_NODE=1 "$node_rt" "$@"; }
passes="${PASSES:-uncapped}"
arts="${ARTS:-orig hd}"
quick="${QUICK:-0}"; frames=7700; ra2hd_seconds=""; pause="${PAUSE:-90}"; scenes="dense overload inflow"
[ "$quick" = 1 ] && { frames=900; ra2hd_seconds="--seconds=10"; pause=5; scenes="inflow"; }
look="${LOOK:-0}"
[ "$look" = 1 ] && { frames=2900; pause=3; scenes="dense"; passes="uncapped vrr"; vera_only=1; }
[ -n "${SCENES:-}" ] && scenes="$SCENES"
theaters="snow-inflow urban-inflow desert-inflow newurban-inflow lunar-inflow"
scenes="${scenes/theaters/$theaters}"
# A scene's map and camera pan: the phase-1 scenes on Long March, the phase-2
# theater scenes (phase2/tools/make_theater_scene.py) on their own map, the
# pan at the centre their armies march to.
scene_map() { case $1 in *-*) echo "$root/common/maps/w43_${1%-*}_${1#*-}.map";; *) echo "$root/common/maps/p1_$1.map";; esac; }
scene_pan() {
  case ${1%-*} in
    snow) echo 121,123;; urban) echo 121,116;; desert) echo 110,116;; newurban) echo 106,100;;
    lunar) echo 56,56;; *) echo 137,133;;
  esac
}
stamp=$(date +%Y%m%d-%H%M%S)
results="$root/results/mac-$stamp"
mkdir -p "$results"
xattr -dr com.apple.quarantine "$root" 2>/dev/null || true
caffeinate -d -i -u -w $$ &
{ sw_vers; sysctl -n machdep.cpu.brand_string hw.memsize; system_profiler SPDisplaysDataType SPHardwareDataType 2>/dev/null; pmset -g; pmset -g therm; } > "$results/machine.txt" 2>&1
# The main display's height in pixels: the first "Resolution:" of the main display.
height=$(system_profiler SPDisplaysDataType 2>/dev/null | awk '/Resolution:/{r=$4} /Main Display: Yes/{print r; exit}')
[ -n "$height" ] || height=2160
zoom=$(( (height * 100 + 450) / 900 ))
[ -n "${ZOOM_PERCENT:-}" ] && zoom=$ZOOM_PERCENT  # e.g. 200: a whole number of times
echo "display height $height px -> VERA20K zoom ${zoom}%" | tee "$results/zoom.txt"
log() { echo "[$(date +%H:%M:%S)] $*" | tee -a "$results/progress.txt"; }

# Pass -> result label: uncapped = VSync off, capped = VSync on,
# vrr = VSync on + HighRefreshRateInBattle (one picture per refresh, which a
# G-SYNC / FreeSync display shows as it comes).
label_of() { case $1 in uncapped) echo nov;; vrr) echo vrr;; *) echo vsync;; esac; }
run_ra2hd() { # scene pass
  local out="$results/ra2hd-$1-$(label_of $2)" status attempt unc=0
  [ "$2" = uncapped ] && unc=1
  for attempt in 1 2; do
    log "RA2 HD $1 $2${attempt:+ (attempt $attempt)}"
    (cd "$root/common/ra2hd" && RA2_BENCH_UNCAPPED=$unc node scripts/m4/benchmark-portable.mjs \
       --app="$app" --out="$out" --edition=yr --scene="$1" --phase=measure $ra2hd_seconds) > "$out.log" 2>&1
    status=$?; log "  exit $status"; sleep $pause
    [ "$status" = 0 ] && break
  done
}
run_vera() { # art scene pass
  # VERA20K_CAMERA_ZOOM holds the camera as a player's wheel zoom would
  # (HD art streams in the background); VSync=no draws the battle uncapped.
  local art=$1 scene=$2 pass=$3 hd=0 mod="" extra="VERA20K_CAMERA_ZOOM=$zoom"
  [ "$art" = hd ] && { hd=1; mod="$root/common/mods/RA2HD"; extra="$extra VERA20K_EDGE_SMOOTH=1"; }
  log "VERA20K $art $scene $pass"
  local d
  d=$(RESULTS_DIR="$results" ZOOM=100 COUNTRIES="0 8 0 8 0 8 9 9" HD_MOD="$mod" PAN="$(scene_pan $scene)" \
      VSYNC=$([ "$pass" = uncapped ] && echo no || echo yes) \
      HIGH_REFRESH=$([ "$pass" = vrr ] && echo yes || echo no) HD_ENV="$extra" FROM_FRAME=200 \
      "$here/run_bench.sh" "$(scene_map $scene)" "vera-$art-$scene-$(label_of $pass)" \
      $frames 1 $hd 0 10000)
  node "$root/common/analyze.mjs" "$d" >> "$results/vera.jsonl" 2>>"$results/progress.txt"
  log "  done $d"; sleep $pause
}

for pass in $passes; do
  # Engines take turns per scene, so a fanless Mac's heat weighs on each
  # alike; PAUSE seconds between runs let it cool. RA2 HD has no high
  # refresh setting, so a vrr pass runs VERA20K only.
  for scene in $scenes; do
    if [ "$look" = 1 ]; then
      log "Look check: $(label_of $pass) (watch the scroll; tearing and judder)"
      run_vera hd $scene $pass; continue
    fi
    # RA2 HD has only the phase-1 scenes.
    [ "$vera_only" = 1 ] || [ "$pass" = vrr ] || [[ $scene == *-* ]] || run_ra2hd $scene $pass
    for art in $arts; do run_vera $art $scene $pass; done
  done
done
node "$root/common/summarize.mjs" "$results" | tee "$results/summary.txt"
log "finished: $results"
