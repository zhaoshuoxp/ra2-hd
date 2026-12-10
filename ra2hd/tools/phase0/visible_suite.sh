#!/bin/bash
# Phase-0 on-screen benchmark suite. Run it from a logged-in, unlocked session
# with the 4K display as the main screen; do not touch the computer while it
# runs (about 15 minutes). Each run goes full screen through VeraBench.app.
set -uo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
cd "$here"
results="$here/runs/visible-suite-$(date +%Y%m%d-%H%M%S).jsonl"
for spec in "orig dense 7700 1 10000" "orig overload 7700 1 10000" "orig sustained 7700 1 100000" \
            "hd2x dense 7700 1 10000" "hd2x overload 7700 1 10000" "hd2x sustained 7700 1 100000"; do
  set -- $spec
  map="maps/bench_$2.map"; [ "$2" = sustained ] && map=maps/bench_dense.map
  hd=0; [ "$1" = hd2x ] && hd=1
  if [ "$hd" = 1 ]; then export VERA20K_HD_ART_PACK="$here/hdpack-2x"; else unset VERA20K_HD_ART_PACK; fi
  d=$(FROM_FRAME=200 ./run_bench.sh "$map" "vis-$1-$2" "$3" "$4" "$hd" 0 "$5")
  python3 -I analyze.py "$d" | tee -a "$results"
  sleep 20
done
echo "results: $results"
