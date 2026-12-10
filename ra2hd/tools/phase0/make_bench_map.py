#!/usr/bin/env python3
"""Phase-0 benchmark map: RA2 HD M4.1 workload approximated for VERA20K.

Takes a retail multiplayer map (YR xmp27t8.map, Long March, 8 starts) and
appends, for each start's house, an army of N units (half vehicles, half
infantry) reinforced by trigger action 80 near its start at FIRST_SECOND,
whose teams patrol (script action 16, attack on the way) to the map centre.
Differences from the RA2 HD contract: units arrive by reinforcement instead of
direct placement, no extra buildings are pre-placed, and the mix is chosen by
start slot (the spawn.ini must give each slot the matching side).

Usage: make_bench_map.py IN.map OUT.map --units 48 [--center rx,ry]
"""

import argparse
import math
import re

FIRST_SECOND = 8
TEAMS_PER_HOUSE = 4
STAGE_DISTANCE = 12
STAGE_SPREAD = 5
FIRST_WAYPOINT = 100
TEAM_PRIORITY = 100

# Per side (0 Allied, 1 Soviet, 2 Yuri): vehicles, infantry, each (type, weight).
ARMIES = {
    0: ((('MTNK', 2), ('FV', 1), ('MGTK', 1)), (('E1', 2), ('GGI', 1))),
    1: ((('HTNK', 2), ('HTK', 1), ('TTNK', 1)), (('E2', 2), ('FLAKT', 1))),
    2: ((('LTNK', 3), ('YTNK', 1)), (('INIT', 2), ('BRUTE', 1))),
}


def split(mix, count):
    total = sum(w for _, w in mix)
    out = [[name, count * w // total] for name, w in mix]
    out[0][1] += count - sum(n for _, n in out)
    return [(name, n) for name, n in out if n]


def letters(index):
    if index < 26:
        return chr(65 + index)
    index -= 26
    return chr(65 + index // 26) + chr(65 + index % 26)


def section(text, name):
    m = re.search(r'^\[' + re.escape(name) + r'\]\r?\n(.*?)(?=^\[|\Z)', text, re.S | re.M)
    return m


def append_lines(text, name, lines):
    m = section(text, name)
    if m is None:
        return text.rstrip('\r\n') + f'\n\n[{name}]\n' + '\n'.join(lines) + '\n'
    body = m.group(1).rstrip('\r\n') + '\n' + '\n'.join(lines) + '\n\n'
    return text[:m.start(1)] + body + text[m.end(1):]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('inp')
    ap.add_argument('out')
    ap.add_argument('--units', type=int, default=48)
    ap.add_argument('--center', default='137,148')
    ap.add_argument('--sides', default='0,1,2,0,1,2,0,1',
                    help='side of each start slot, matching spawn.ini')
    a = ap.parse_args()
    text = open(a.inp, 'rb').read().decode('latin-1')
    cx, cy = (int(v) for v in a.center.split(','))
    sides = [int(v) for v in a.sides.split(',')]
    wps = section(text, 'Waypoints').group(1)
    starts = {}
    for line in wps.splitlines():
        k, _, v = line.partition('=')
        if k.strip().isdigit() and int(k) < 8 and v.strip():
            val = int(v)
            starts[int(k)] = (val % 1000, val // 1000)
    next_wp = FIRST_WAYPOINT
    new_wps = []

    def waypoint(rx, ry):
        nonlocal next_wp
        n = next_wp
        next_wp += 1
        new_wps.append(f'{n}={ry * 1000 + rx}')
        return n

    centre = waypoint(cx, cy)
    task_forces, scripts, teams, triggers, events, actions, tags = [], [], [], [], [], [], []
    tf_sections, sc_sections, team_sections = [], [], []
    # Each house's teams patrol (attacking on the way) through the centre to
    # the opposite start, then back to their own: the routes cross the centre.
    for slot in sorted(starts):
        target = (slot + 4) % 8 if (slot + 4) % 8 in starts else (slot + 1) % len(starts)
        scripts.append(f'{len(scripts)}=SCB{slot}')
        sc_sections.append(f'[SCB{slot}]\n0=16,{centre}\n1=16,{target}\n2=16,{slot}\n3=6,1\n')
    for slot, (sx, sy) in sorted(starts.items()):
        side = sides[slot]
        vehicles, infantry = ARMIES[side]
        per_team = a.units // TEAMS_PER_HOUSE
        dx, dy = cx - sx, cy - sy
        length = math.hypot(dx, dy) or 1.0
        ux, uy = dx / length, dy / length
        px, py = -uy, ux
        does = []
        for t in range(TEAMS_PER_HOUSE):
            off = (t - (TEAMS_PER_HOUSE - 1) / 2) * STAGE_SPREAD
            wx = round(sx + ux * STAGE_DISTANCE + px * off)
            wy = round(sy + uy * STAGE_DISTANCE + py * off)
            wp = waypoint(wx, wy)
            n_veh = per_team // 2
            entries = split(vehicles, n_veh) + split(infantry, per_team - n_veh)
            tf = f'TFB{slot}{t}'
            task_forces.append(f'{len(task_forces)}={tf}')
            tf_sections.append(f'[{tf}]\nName={tf}\n' + ''.join(
                f'{i}={n},{name}\n' for i, (name, n) in enumerate(entries)) + 'Group=-1\n')
            team = f'TTB{slot}{t}'
            teams.append(f'{len(teams)}={team}')
            team_sections.append(
                f'[{team}]\nName={team}\nHouse=<Player @ {letters(slot)}>\nScript=SCB{slot}\n'
                f'TaskForce={tf}\nWaypoint={letters(wp)}\nPriority={TEAM_PRIORITY}\n'
                'Max=5\nAreTeamMembersRecruitable=no\nAggressive=yes\nAutocreate=no\n'
                'Prebuild=no\nReinforce=no\nFull=no\nWhiner=no\nDroppod=no\nSuicide=no\n'
                'Loadable=no\nAnnoyance=no\nIonImmune=no\nRecruiter=no\nLooseRecruit=no\n'
                'IsBaseDefense=no\nOnlyTargetHouseEnemy=no\nTransportsReturnOnUnload=no\n'
                'AvoidThreats=no\nGuardSlower=no\nTechLevel=0\nGroup=-1\nVeteranLevel=1\n')
            does.append(f'80,1,{team},0,0,0,0,{letters(wp)}')
        name = f'BENCH{slot}'
        triggers.append(f'{name}=Neutral,<none>,{name},0,1,1,1,0')
        events.append(f'{name}=1,13,0,{FIRST_SECOND}')
        actions.append(f'{name}={len(does)},' + ','.join(does))
        tags.append(f'G{name}=0,G{name},{name}')
    # Reveal the whole map at second 1, as the RA2 HD contract reveals the
    # human shroud (trigger action 16, Reveal all map).
    triggers.append('BENCHREV=Neutral,<none>,BENCHREV,0,1,1,1,0')
    events.append('BENCHREV=1,13,0,1')
    actions.append('BENCHREV=1,16,0,0,0,0,0,0,A')
    tags.append('GBENCHREV=0,GBENCHREV,BENCHREV')
    text = append_lines(text, 'Waypoints', new_wps)
    for sec, lines in (('Triggers', triggers), ('Events', events),
                       ('Actions', actions), ('Tags', tags)):
        text = append_lines(text, sec, lines)
    for sec, lines in (('TaskForces', task_forces), ('ScriptTypes', scripts),
                       ('TeamTypes', teams)):
        text = append_lines(text, sec, lines)
    text = text.rstrip('\r\n') + '\n\n' + '\n'.join(tf_sections + sc_sections + team_sections)
    text = append_lines(text, 'General', ['AINearestEnemy=yes'])
    open(a.out, 'wb').write(text.encode('latin-1'))
    print(f'starts={len(starts)} units/house={a.units} centre_wp={centre}')


if __name__ == '__main__':
    main()
