#!/bin/bash
# Phase-3 W1.1: play one campaign mission in a hidden window, with the
# trigger log and the exit at the outcome (fork topic 30), then print a
# one-line summary. Built on run_trainer.sh, so trainer steps work too.
# Usage: run_mission.sh <SCENARIO> [leave_at_frame]
#   SCENARIO        e.g. ALL01UMD (YR) or SOV03U (RA2); ".MAP" optional
#   DIFF=easy|normal|hard   (default normal)
#   SCRIPT=<steps>  trainer steps (src/app/ra2hd_trainer_test.rs), e.g.
#                   "300:Win" to win at frame 300; empty plays untouched
#   SHOTS=<frames>  screenshot frames; SEED=, GAME_SPEED=, HD=, DENSITY=2|4, LANG_TAG=
# RA2 mode is chosen from the name (YR names end in MD), the side from its
# prefix (ALL and TRN Allied, SOV Soviet).
set -euo pipefail
name="$(echo "${1:?scenario}" | tr '[:lower:]' '[:upper:]')"
name="${name%.MAP}"
leave="${2:-54000}"
case "$name" in
  *MD) ra2=0 ;;
  *) ra2=1 ;;
esac
case "$name" in
  SOV*) side=1 ;;
  *) side=0 ;;
esac
case "${DIFF:-normal}" in
  easy) human=0 ;;
  normal) human=1 ;;
  hard) human=2 ;;
  *) echo "DIFF must be easy, normal or hard" >&2; exit 2 ;;
esac
here="$(cd "$(dirname "$0")" && pwd)"
d=$(CAMPAIGN="$name.MAP" SIDE=$side RA2=$ra2 DIFF_HUMAN=$human \
  EXTRA_ENV="VERA20K_RA2HD_TRIGGER_LOG=1 VERA20K_RA2HD_EXIT_AT_OUTCOME=1 ${EXTRA_ENV:-}" \
  bash "$here/run_trainer.sh" "mission-$name-${DIFF:-normal}" "${SCRIPT:-}" "$leave" "${SHOTS:-}" | tail -1)
python3 - "$d" "$name" <<'PY'
import json, os, sys
d, name = sys.argv[1:]
result = {}
try:
    result = json.load(open(os.path.join(d, 'spawn_result.json')))
except (OSError, ValueError):
    pass
springs = variables = 0
triggers = set()
try:
    for line in open(os.path.join(d, 'trigger_log.jsonl')):
        record = json.loads(line)
        if record.get('type') == 'spring':
            springs += 1
            triggers.add(record.get('trigger'))
        elif record.get('type') == 'variable':
            variables += 1
except OSError:
    pass
print(f"{name} result={result.get('result', '?')} frames={result.get('frames', '?')} "
      f"springs={springs} triggers={len(triggers)} variables={variables} dir={d}")
PY
