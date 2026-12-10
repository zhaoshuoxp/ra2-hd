#!/usr/bin/env python3
"""Phase 1 benchmark maps for VERA20K, matched to the RA2 HD M4.1 harness.

Long March (`xmp27t8.map`), 8 houses. As RA2 HD's `scene.mjs`: houses on odd
slots are Soviet, slots 6 and 7 Yuri, the others Allied; each house's army is
two thirds vehicles (Allied MTNK, MTNK, FV, SREF; Soviet HTNK, HTNK, APOC, V3;
Yuri LTNK, YTNK, TELE, LTNK) and one third infantry (E1, E2, INIT), placed on
a ring 22 cells from the map centre at the house's 45-degree bearing, and
sent to attack-move (patrol, action 16) to the centre. The map is revealed at
second 1.

Modes:
- `--mode once --units N`: N units a house at second 8 (dense 48, overload 96).
- `--mode constant --units N`: N units a house in squads of 10; each squad's
  marker carries a Tag that reinforces a new squad at the house's ring point
  when the marker dies (as VERA20K's own scale battle), so the population stays
  near N for the whole window.

Usage: make_phase1_map.py IN.map OUT.map --mode once|constant --units N
"""
import argparse
import math
import re
import sys

sys.path.insert(0, __import__('os').path.dirname(__file__))
from make_bench_map import append_lines, letters, section  # noqa: E402

VEHICLES = {'allied': ['MTNK', 'MTNK', 'FV', 'SREF'], 'soviet': ['HTNK', 'HTNK', 'APOC', 'V3'],
            'yuri': ['LTNK', 'YTNK', 'TELE', 'LTNK']}
INFANTRY = {'allied': 'E1', 'soviet': 'E2', 'yuri': 'INIT'}
SQUAD = 10
FIRST_SECOND = 8


def side_of(slot):
    return 'yuri' if slot >= 6 else 'soviet' if slot % 2 else 'allied'


def army(side, count):
    names = VEHICLES[side]
    return [INFANTRY[side] if j % 3 == 2 else names[j % len(names)] for j in range(count)]


def entries(members):
    out = {}
    for name in members:
        out[name] = out.get(name, 0) + 1
    return list(out.items())


def map_centre(text):
    m = re.search(r'^Size=(\d+),(\d+),(\d+),(\d+)', section(text, 'Map').group(1), re.M)
    _x, _y, w, h = (int(v) for v in m.groups())
    # The diamond's centre in cell coordinates (rx = ry offset by width).
    return (w + h) // 2 + 1, (h - w) // 2 + w + 1


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('inp')
    ap.add_argument('out')
    ap.add_argument('--mode', choices=('once', 'constant'), required=True)
    ap.add_argument('--units', type=int, required=True)
    ap.add_argument('--center', default='137,148')
    ap.add_argument('--inflow', type=int, default=24)
    ap.add_argument('--inflow-seconds', type=int, default=10)
    a = ap.parse_args()
    text = open(a.inp, 'rb').read().decode('latin-1')
    cx, cy = (int(v) for v in a.center.split(','))
    wps, tfs, scripts, teams, trig, ev, act, tags, secs = [], [], [], [], [], [], [], [], []
    next_wp = [100]

    def waypoint(rx, ry):
        n = next_wp[0]
        next_wp[0] += 1
        wps.append(f'{n}={ry * 1000 + rx}')
        return n

    centre = waypoint(cx, cy)
    scripts.append('0=SCP1')
    secs.append(f'[SCP1]\n0=16,{centre}\n1=6,0\n')

    def task_force(name, members):
        tfs.append(f'{len(tfs)}={name}')
        secs.append(f'[{name}]\nName={name}\n' + ''.join(
            f'{i}={n},{t}\n' for i, (t, n) in enumerate(entries(members))) + 'Group=-1\n')

    def team(name, slot, tf, home, tag=None):
        teams.append(f'{len(teams)}={name}')
        secs.append(f'[{name}]\nName={name}\nHouse=<Player @ {letters(slot)}>\nScript=SCP1\n'
                    f'TaskForce={tf}\nWaypoint={letters(home)}\nPriority=100\n'
                    'Max=2000\nAreTeamMembersRecruitable=no\nAggressive=yes\n' + (f'Tag={tag}\n' if tag else ''))

    first = {}
    for slot in range(8):
        side = side_of(slot)
        angle = slot * math.pi / 4
        home = waypoint(round(cx + math.cos(angle) * 22), round(cy + math.sin(angle) * 22))
        members = army(side, a.units)
        if a.mode == 'once':
            for t in range(0, len(members), 24):
                key = f'P{slot}{t // 24:02}'
                task_force('TF' + key, members[t:t + 24])
                team('TT' + key, slot, 'TF' + key, home)
                first.setdefault(slot, []).append(f'80,1,TT{key},0,0,0,0,{letters(home)}')
            continue
        # Constant inflow: N units at second 8, then every INFLOW_SECONDS a
        # further INFLOW units at the ring point (a repeating Tag on elapsed
        # time), all attack-moving to the centre.
        for t in range(0, len(members), 24):
            key = f'P{slot}{t // 24:02}'
            task_force('TF' + key, members[t:t + 24])
            team('TT' + key, slot, 'TF' + key, home)
            first.setdefault(slot, []).append(f'80,1,TT{key},0,0,0,0,{letters(home)}')
        key = f'I{slot}'
        task_force('TF' + key, army(side, a.inflow))
        team('TT' + key, slot, 'TF' + key, home)
        trig.append(f'R{key}=Neutral,<none>,R{key},0,1,1,1,0')
        ev.append(f'R{key}=1,13,0,{a.inflow_seconds}')
        act.append(f'R{key}=1,80,1,TT{key},0,0,0,0,{letters(home)}')
        tags.append(f'G{key}=2,G{key},R{key}')
    for slot, does in first.items():
        part = 0
        while does:
            chunk = []
            while does and len(','.join(chunk + [does[0]])) < 450:
                chunk.append(does.pop(0))
            name = f'FW{slot}{part}'
            trig.append(f'{name}=Neutral,<none>,{name},0,1,1,1,0')
            ev.append(f'{name}=1,13,0,{FIRST_SECOND}')
            act.append(f'{name}={len(chunk)},' + ','.join(chunk))
            tags.append(f'G{name}=0,G{name},{name}')
            part += 1
    trig.append('REVEAL=Neutral,<none>,REVEAL,0,1,1,1,0')
    ev.append('REVEAL=1,13,0,1')
    act.append('REVEAL=1,16,0,0,0,0,0,0,A')
    tags.append('GREVEAL=0,GREVEAL,REVEAL')
    text = append_lines(text, 'Waypoints', wps)
    for name, lines in (('Triggers', trig), ('Events', ev), ('Actions', act), ('Tags', tags),
                        ('TaskForces', tfs), ('ScriptTypes', scripts), ('TeamTypes', teams)):
        text = append_lines(text, name, lines)
    text = text.rstrip('\r\n') + '\n\n' + '\n'.join(secs)
    text = append_lines(text, 'General', ['AINearestEnemy=yes'])
    open(a.out, 'wb').write(text.encode('latin-1'))
    print(f'{a.mode} units/house={a.units} squads={len(teams)} triggers={len(trig)}')


if __name__ == '__main__':
    main()
