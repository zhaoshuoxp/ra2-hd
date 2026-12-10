#!/usr/bin/env python3
"""Phase-0 vehicle showcase: Long March with the map revealed and a row of
vehicles reinforced for the human start, for still screenshots.
Usage: make_showcase_map.py IN.map OUT.map"""
import sys
sys.path.insert(0, __import__('os').path.dirname(__file__))
from make_bench_map import append_lines, section  # noqa: E402

VEHICLES = ['MTNK', 'SREF', 'HTNK', 'APOC', 'TTNK', 'LTNK']
inp, out = sys.argv[1], sys.argv[2]
text = open(inp, 'rb').read().decode('latin-1')
# Cells in a row east of the human start (rx 147, ry 209), spaced 3 cells.
cells = [(150 + 3 * i, 200) for i in range(len(VEHICLES))]
wps, tfs, teams, scripts, trig, ev, act, tags, secs = [], [], [], [], [], [], [], [], []
does = []
for i, (unit, (rx, ry)) in enumerate(zip(VEHICLES, cells)):
    wp = 120 + i
    wps.append(f'{wp}={ry * 1000 + rx}')
    letters = chr(65 + (wp - 26) // 26) + chr(65 + (wp - 26) % 26)
    tfs.append(f'{i}=TFS{i}')
    secs.append(f'[TFS{i}]\nName=TFS{i}\n0=1,{unit}\nGroup=-1\n')
    scripts.append(f'{i}=SCS{i}')
    secs.append(f'[SCS{i}]\n0=16,{wp}\n')
    teams.append(f'{i}=TTS{i}')
    secs.append(f'[TTS{i}]\nName=TTS{i}\nHouse=<Player @ A>\nScript=SCS{i}\nTaskForce=TFS{i}\n'
                f'Waypoint={letters}\nPriority=100\nAreTeamMembersRecruitable=no\nAggressive=no\n')
    does.append(f'80,1,TTS{i},0,0,0,0,{letters}')
trig += ['SHOWREV=Neutral,<none>,SHOWREV,0,1,1,1,0', 'SHOWVEH=Neutral,<none>,SHOWVEH,0,1,1,1,0']
ev += ['SHOWREV=1,13,0,1', 'SHOWVEH=1,13,0,2']
act += ['SHOWREV=1,16,0,0,0,0,0,0,A', f'SHOWVEH={len(does)},' + ','.join(does)]
tags += ['GSHOWREV=0,GSHOWREV,SHOWREV', 'GSHOWVEH=0,GSHOWVEH,SHOWVEH']
text = append_lines(text, 'Waypoints', wps)
for name, lines in (('Triggers', trig), ('Events', ev), ('Actions', act), ('Tags', tags),
                    ('TaskForces', tfs), ('ScriptTypes', scripts), ('TeamTypes', teams)):
    text = append_lines(text, name, lines)
text = text.rstrip('\r\n') + '\n\n' + '\n'.join(secs)
open(out, 'wb').write(text.encode('latin-1'))
print('ok', cells)
