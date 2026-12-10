#!/usr/bin/env python3
"""Phase 2 check map: Long March with the map revealed and an MCV reinforced
for the human start that deploys at once, so the sidebar fills with cameos
for still screenshots (cameo names, HD sidebar).
Usage: make_cameo_map.py IN.map OUT.map [rx ry]"""
import os as _os, sys as _sys
_sys.path.insert(0, _os.path.join(_os.path.dirname(_os.path.abspath(__file__)), '..'))
import ra2hd_paths as P  # noqa: E402  paths from ra2hd/config.toml
import sys
sys.path.insert(0, _os.path.join(_os.path.dirname(_os.path.abspath(__file__)), '..', 'phase1', 'bench'))
from make_bench_map import append_lines  # noqa: E402

inp, out = sys.argv[1], sys.argv[2]
rx, ry = (int(sys.argv[3]), int(sys.argv[4])) if len(sys.argv) > 4 else (155, 203)
text = open(inp, 'rb').read().decode('latin-1')
wp = 120
letters = chr(65 + (wp - 26) // 26) + chr(65 + (wp - 26) % 26)
secs = [
    '[TFC0]\nName=TFC0\n0=1,AMCV\nGroup=-1\n',
    '[SCC0]\n0=9,0\n',
    f'[TTC0]\nName=TTC0\nHouse=<Player @ A>\nScript=SCC0\nTaskForce=TFC0\n'
    f'Waypoint={letters}\nPriority=100\nAreTeamMembersRecruitable=no\nAggressive=no\n',
]
text = append_lines(text, 'Waypoints', [f'{wp}={ry * 1000 + rx}'])
for name, lines in (
    ('Triggers', ['CAMREV=Neutral,<none>,CAMREV,0,1,1,1,0', 'CAMMCV=Neutral,<none>,CAMMCV,0,1,1,1,0']),
    ('Events', ['CAMREV=1,13,0,1', 'CAMMCV=1,13,0,1']),
    ('Actions', ['CAMREV=1,16,0,0,0,0,0,0,A', f'CAMMCV=1,80,1,TTC0,0,0,0,0,{letters}']),
    ('Tags', ['GCAMREV=0,GCAMREV,CAMREV', 'GCAMMCV=0,GCAMMCV,CAMMCV']),
    ('TaskForces', ['0=TFC0']), ('ScriptTypes', ['0=SCC0']), ('TeamTypes', ['0=TTC0']),
):
    text = append_lines(text, name, lines)
text = text.rstrip('\r\n') + '\n\n' + '\n'.join(secs)
open(out, 'wb').write(text.encode('latin-1'))
print('ok', (rx, ry))
