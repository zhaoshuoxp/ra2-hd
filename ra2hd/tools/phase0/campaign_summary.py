#!/usr/bin/env python3
"""Summarize phase-0 campaign smoke runs listed in runs/campaign_batch.txt."""
import json
import os
import re
import sys

here = os.path.dirname(os.path.abspath(__file__))
rows = []
for line in open(os.path.join(here, 'runs', 'campaign_batch.txt')):
    parts = line.split()
    if len(parts) < 3 or not parts[2].startswith('/'):
        continue
    mission, ra2, run = parts[0], parts[1], parts[2]
    res = {}
    try:
        res = json.load(open(os.path.join(run, 'spawn_result.json')))
    except Exception:
        pass
    log = ''
    try:
        log = open(os.path.join(run, 'logs', 'ra2.log'), errors='replace').read()
    except Exception:
        pass
    warns = re.findall(r'Z (?:WARN|ERROR) +([\w:]+)\] (.{0,140})', log)
    keys = {}
    for module, text in warns:
        k = module.split('::')[-1] + ': ' + re.sub(r'\d+', 'N', text)[:90]
        keys[k] = keys.get(k, 0) + 1
    ended = re.findall(r'Match end ready for local player [^:]*: (.*)', log)
    fc = res.get('frame_cost') or {}
    rows.append({
        'mission': mission, 'ra2': ra2 == 'ra2=1', 'result': res.get('result'),
        'frames': res.get('frames'), 'failure': res.get('failure') or res.get('reason'),
        'ended': ended[0].strip() if ended else None,
        'tick_ms': round(fc.get('tick_ms', 0), 2) if fc else None,
        'warn_kinds': len(keys), 'warn_total': sum(keys.values()),
        'top_warns': sorted(keys.items(), key=lambda kv: -kv[1])[:6],
        'panic': 'panicked' in log or 'panic' in log.lower() and 'thread' in log,
    })
json.dump(rows, open(os.path.join(here, 'runs', 'campaign_summary.json'), 'w'), ensure_ascii=False, indent=1)
for r in rows:
    print(f"{r['mission']:9} ra2={int(r['ra2'])} result={r['result']} frames={r['frames']} "
          f"ended={r['ended']} warns={r['warn_total']}/{r['warn_kinds']} panic={r['panic']} fail={r['failure']}")
