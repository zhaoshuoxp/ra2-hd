#!/bin/bash
# Phase-3 W1: every campaign mission in a hidden run: it plays untouched to
# frame WIN_AT (default 2500), then the trainer wins it; the summary lines
# go to phase3/work/sweep-<tag>.txt.
set -u
eval "$(python3 "$(dirname "$0")/../ra2hd_paths.py" --shell)"  # RA2HD_* paths (ra2hd/config.toml)
here="$(cd "$(dirname "$0")" && pwd)"
win="${WIN_AT:-2500}"
out="$RA2HD_WORK/phase3/work/sweep-${TAG:-$(date +%Y%m%d-%H%M)}.txt"
: > "$out"
for m in TRN01T TRN02T \
  ALL01T ALL02S ALL03U ALL04U ALL05S ALL06U ALL07T ALL08U ALL09T ALL10S ALL11T ALL12S \
  SOV01T SOV02T SOV03U SOV04S SOV05U SOV06T SOV07S SOV08U SOV09U SOV10T SOV11S SOV12S \
  ALL01UMD ALL02UMD ALL03UMD ALL04DMD ALL05UMD ALL06UMD ALL07SMD \
  SOV01UMD SOV02SMD SOV03UMD SOV04DMD SOV05UMD SOV06LMD SOV07TMD; do
  SCRIPT="$win:Win" bash "$here/run_mission.sh" "$m" $((win + 600)) 2>&1 | tail -1 >> "$out"
done
echo "done $out"
