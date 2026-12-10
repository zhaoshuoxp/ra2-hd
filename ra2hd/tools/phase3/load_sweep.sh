#!/bin/bash
# Phase-3: load every campaign mission with a given mod for a few frames
# and list the art warnings each load logs.
# Usage: HD_MOD=<mod> VERA20K_BIN=<bin> load_sweep.sh <out file> [missions...]
set -uo pipefail
out="${1:?out file}"; shift
here="$(cd "$(dirname "$0")" && pwd)"
missions="${*:-ALL01T ALL02S ALL03U ALL04U ALL05S ALL06U ALL07T ALL08U ALL09T ALL10S ALL11T ALL12S SOV01T SOV02T SOV03U SOV04S SOV05U SOV06T SOV07S SOV08U SOV09U SOV10T SOV11S SOV12S TRN01T TRN02T ALL01UMD ALL02UMD ALL03UMD ALL04DMD ALL05UMD ALL06UMD ALL07SMD SOV01UMD SOV02SMD SOV03UMD SOV04DMD SOV05UMD SOV06LMD SOV07TMD}"
: > "$out"
for m in $missions; do
  line=$(SHOTS=100 ZOOM=200 bash "$here/run_mission.sh" "$m" 120 2>&1 | tail -1)
  d="${line##*dir=}"
  echo "== $m $line" >> "$out"
  grep -h 'WARN\|ERROR' "$d"/logs/*.log 2>/dev/null | sed 's/^\[[^]]*\] //' | sort | uniq -c | sort -rn | head -40 >> "$out"
  sleep 1
done
echo done >> "$out"
