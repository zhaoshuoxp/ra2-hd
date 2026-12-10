#!/usr/bin/env python3
"""Print a mission run's trigger springs (trigger_log.jsonl) with the map's
trigger names. Usage: trigger_springs.py <run dir> [MAP]"""
import json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import mission_checklists as mc
d = sys.argv[1]
names = {}
name = sys.argv[2] if len(sys.argv) > 2 else None
for line in open(os.path.join(d, 'trigger_log.jsonl')):
    r = json.loads(line)
    if r['type'] == 'start':
        name = name or r['map'].rsplit('.', 1)[0]
        ini = mc.read_ini(mc.map_path(name))
        names = {k: v.split(',')[2] for k, v in ini.get('Triggers', {}).items()}
        print('start', r['map'], r['frame'])
    elif r['type'] == 'spring':
        bad = [k for k, ok in r['actions'] if not ok]
        print(r['binary_frame'], r['trigger'], names.get(r['trigger'], '?'),
              'actor=' + r['actor'][1] if r.get('actor') else '', ('unhandled=%s' % bad) if bad else '')
    elif r['type'] == 'outcome':
        print('outcome', r['result'], r['frame'])
