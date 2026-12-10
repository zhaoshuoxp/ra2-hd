#!/bin/bash
# Phase-3 W4: the trainer steps (shortened) and trigger springs of a run.
# Usage: run_summary.sh <run dir> [springs to show, default 20]
d="${1:?run dir}"
grep -h " step " "$d/logs/ra2.log" | sed 's/.*Trainer test: //; s/| probe Some(TrainerProbe { credits: \([0-9]*\), objects: \([0-9]*\).*/| cr \1 obj \2/; s/: clicked cell[^|]*//' | grep -v 'Select("NONE")' | cut -c1-140
python3 "$(dirname "$0")/trigger_springs.py" "$d" | tail -"${2:-20}"
