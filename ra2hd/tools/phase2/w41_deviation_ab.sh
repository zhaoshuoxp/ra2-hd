#!/bin/bash
# Phase 2, W4.1: skirmish AI with and without VERA20K's sim-scale deviations.
# Every computer house plays the Original AI (as the RA2HD app does); one
# watcher sits the match out. For each map, seed and setting, sim-bench plays
# the match from its start and the run's last lines (defeats, the decision,
# each computer's tally) are kept in OUT/<setting>/<map>-<seed>.txt; a run
# already kept is not played again.
# Settings: base (as a real match), paths (--serial-paths), scans
# (--serial-scans: patrol scans in native order and on one frame, every team
# every frame), stream (--shared-stream), retail (all three).
# Usage: w41_deviation_ab.sh [SEEDS] [TICKS] (defaults 20 and 36000);
# MAPS lists map:computers.
set -e
eval "$(python3 "$(dirname "$0")/../ra2hd_paths.py" --shell)"  # RA2HD_* paths (ra2hd/config.toml)
tools="$(cd "$(dirname "$0")" && pwd)"
cd "$RA2HD_WORK"
OUT=${OUT:-phase2/work/w41}
SEEDS=${1:-20}
TICKS=${2:-36000}
MAPS=${MAPS:-"xmp06t2:2 xmp21s2:2 xmp29u2:2 dunepatr:2 xmp01t4:4 xmp28u4:4 xmp04t8:4"}
BIN="$RA2HD_REPO/target/release/sim-bench"
export RA2_DIR=${RA2_DIR:-"$RA2HD_GAME"}
SETTINGS="base paths scans stream retail"
flags() {
    case $1 in
        base) echo "" ;;
        paths) echo "--serial-paths" ;;
        scans) echo "--serial-scans" ;;
        stream) echo "--shared-stream" ;;
        retail) echo "--serial-paths --serial-scans --shared-stream" ;;
    esac
}
for setting in $SETTINGS; do
    mkdir -p "$OUT/$setting"
done
for seed in $(seq 1 "$SEEDS"); do
    for spec in $MAPS; do
        map=${spec%:*}
        n=${spec#*:}
        for setting in $SETTINGS; do
            f="$OUT/$setting/$map-$seed.txt"
            [ -s "$f" ] && continue
            nice -n 10 "$BIN" --map "$map.map" --scenario skirmish --watchers 1 --computers "$n" \
                --original-ai "$(seq 1 "$n" | paste -sd, -)" --ticks "$TICKS" --seed "$seed" \
                $(flags "$setting") 2>&1 | grep -v '^progress' > "$f.part" || true
            mv "$f.part" "$f"
        done
    done
    echo "seed $seed done"
done
