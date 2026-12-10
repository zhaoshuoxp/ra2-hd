#!/usr/bin/env python3
"""Phase-3 W4: what a campaign map starts with, for planning a route.

Lists the map's houses (player first), then each house's structures,
vehicles, infantry and aircraft as `TYPE@rx/ry` grouped by type, and its
waypoints. Cells are the map's own (rx, ry), as the trainer test steps
`ClickCell:<rx>/<ry>` take them.

Usage: map_objects.py <MAP> [house ...]
"""
import collections
import os
import sys

sys.path.insert(0, os.path.dirname(__file__))
from mission_checklists import map_path, read_ini  # noqa: E402

SECTIONS = (('Structures', 3, 4), ('Units', 3, 4), ('Infantry', 3, 4), ('Aircraft', 3, 4))


def main():
    name = sys.argv[1].upper().removesuffix('.MAP')
    wanted = {house.lower() for house in sys.argv[2:]}
    ini = read_ini(map_path(name))
    player = ini.get('Basic', {}).get('Player', '?')
    print(f'{name}: player {player}')
    objects = collections.defaultdict(lambda: collections.defaultdict(list))
    for section, xi, yi in SECTIONS:
        for value in ini.get(section, {}).values():
            fields = value.split(',')
            house, kind = fields[0], fields[1]
            objects[house][(section, kind)].append(f'{fields[xi]}/{fields[yi]}')
    houses = sorted(objects, key=lambda h: (h != player, h))
    for house in houses:
        if wanted and house.lower() not in wanted:
            continue
        rows = objects[house]
        total = sum(len(cells) for cells in rows.values())
        print(f'\n[{house}] {total} objects')
        for (section, kind), cells in sorted(rows.items()):
            shown = ' '.join(cells[:12]) + (' ...' if len(cells) > 12 else '')
            print(f'  {section[:4]} {kind} x{len(cells)}: {shown}')
    waypoints = ini.get('Waypoints', {})
    if waypoints and not wanted:
        cells = [f'{k}={int(v) % 1000}/{int(v) // 1000}' for k, v in waypoints.items()]
        print('\nWaypoints: ' + ' '.join(cells))


if __name__ == '__main__':
    main()
