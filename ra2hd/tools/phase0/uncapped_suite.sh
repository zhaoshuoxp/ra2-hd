#!/bin/bash
# Phase-0: uncapped (no vsync) comparison, RA2 HD Electron vs VERA20K, on screen.
set -uo pipefail
eval "$(python3 "$(dirname "$0")/../ra2hd_paths.py" --shell)"  # RA2HD_* paths (ra2hd/config.toml)
here="$(cd "$(dirname "$0")" && pwd)"
ra2hd="$RA2HD_ELECTRON"
stamp=$(date +%Y%m%d-%H%M%S)
res="$here/runs/uncapped-suite-$stamp.txt"
for scene in dense overload; do
  out="$here/runs/ra2hd-uncapped-$scene-$stamp"
  (cd "$ra2hd" && node scripts/m4/benchmark-uncapped.mjs --out="$out" --edition=yr --scene=$scene --phase=measure) > "$out.log" 2>&1
  echo "ra2hd $scene $out exit=$?" | tee -a "$res"; sleep 20
done
cd "$here"
d=$(FROM_FRAME=200 ./run_bench.sh maps/bench_dense.map vis-orig-dense 7700 1 0 0 10000); python3 -I analyze.py "$d" | tee -a "$res"; sleep 20
for spec in "orig dense" "orig overload" "hd2x dense" "hd2x overload"; do
  set -- $spec; hd=0; unset VERA20K_HD_ART_PACK; [ "$1" = hd2x ] && { hd=1; export VERA20K_HD_ART_PACK="$here/hdpack-2x"; }
  d=$(VSYNC=no FROM_FRAME=200 ./run_bench.sh maps/bench_$2.map nov-$1-$2 7700 1 $hd 0 10000); python3 -I analyze.py "$d" | tee -a "$res"; sleep 20
done
echo "done $res" | tee -a "$res"
