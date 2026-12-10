#!/usr/bin/env python3
"""Phase 2, W4.1: summary of the deviation A/B runs (w41_deviation_ab.sh).

For each setting and map: how many matches were decided within the run and
when, and per match the units and buildings the computer houses lost, what
they built and spent, and the simulation's mean frame time. Each setting is
set against `base` (the deviations on, as a real match plays): a change in
one deviation sends a match down another path from its first frames, so the
matches are compared as samples (Welch's t), not seed by seed. `all maps`
pools the maps, each match's value divided by its map's base mean.

Usage: w41_summary.py [DIR] (default phase2/work/w41)
"""
import os as _os, sys as _sys
_sys.path.insert(0, _os.path.join(_os.path.dirname(_os.path.abspath(__file__)), '..'))
import ra2hd_paths as P  # noqa: E402  paths from ra2hd/config.toml
import collections
import glob
import os
import re
import sys

import numpy as np
from scipy import stats

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = P.get('work')  # the work tree (was the tools' parent)
SETTINGS = ['base', 'paths', 'scans', 'stream', 'retail']
COMPUTER = re.compile(r'^computer (\S+) \(computer, [^)]*\) defeated=(\w+) buildings=(\d+) objects=(\d+) '
                      r'credits=(\d+) spent=(\d+) built=(\d+) units_lost=(\d+) buildings_lost=(\d+)')
METRICS = ['units_lost', 'buildings_lost', 'built', 'spent', 'mean_ms']


def read(path):
    text = open(path).read()
    if 'final_hash=' not in text:
        return None
    run = {'decided': None, 'units_lost': 0, 'buildings_lost': 0, 'built': 0, 'spent': 0}
    for line in text.splitlines():
        m = re.match(r'^tick=(\d+) match decided', line)
        if m:
            run['decided'] = int(m.group(1))
        m = COMPUTER.match(line)
        if m:
            run['units_lost'] += int(m.group(8))
            run['buildings_lost'] += int(m.group(9))
            run['built'] += int(m.group(7))
            run['spent'] += int(m.group(6))
        m = re.match(r'^measured ticks=\d+ mean_ms=([\d.]+)', line)
        if m:
            run['mean_ms'] = float(m.group(1))
    return run


def main():
    out = sys.argv[1] if len(sys.argv) > 1 else os.path.join(REPO, 'phase2/work/w41')
    runs = collections.defaultdict(dict)
    for setting in SETTINGS:
        for path in glob.glob(os.path.join(out, setting, '*.txt')):
            name = os.path.basename(path)[:-4]
            map_name, seed = name.rsplit('-', 1)
            run = read(path)
            if run:
                runs[(setting, map_name)][int(seed)] = run
    maps = sorted({m for _s, m in runs})

    def line(label, setting, rows, base_rows):
        n = len(rows)
        if not n:
            return
        dec = [r['decided'] for r in rows if r['decided']]
        cells = [f'{label:10s} {setting:7s} {n:3d}  decided {len(dec):3d} '
                 f'({np.mean(dec) / 900:5.1f} min)' if dec else
                 f'{label:10s} {setting:7s} {n:3d}  decided   0           ']
        for k in METRICS:
            v = np.array([r[k] for r in rows if k in r], float)
            b = np.array([r[k] for r in base_rows if k in r], float)
            mark = ''
            if setting != 'base' and len(v) > 2 and len(b) > 2 and v.std() + b.std() > 0:
                t, p = stats.ttest_ind(v, b, equal_var=False)
                mark = f' ({(v.mean() / b.mean() - 1) * 100:+.0f}%, p {p:.2f})'
            cells.append(f'{k} {v.mean():.4g}{mark}')
        print('  '.join(cells))

    for map_name in maps:
        base_rows = list(runs[('base', map_name)].values())
        for setting in SETTINGS:
            line(map_name, setting, list(runs[(setting, map_name)].values()), base_rows)
        print()
    # Pooled: each value over its map's base mean.
    pooled = collections.defaultdict(list)
    for (setting, map_name), by_seed in runs.items():
        base_rows = list(runs[('base', map_name)].values())
        if not base_rows:
            continue
        means = {k: np.mean([r[k] for r in base_rows if k in r]) for k in METRICS}
        for r in by_seed.values():
            q = dict(r)
            for k in METRICS:
                if k in r and means[k]:
                    q[k] = r[k] / means[k]
            pooled[setting].append(q)
    for setting in SETTINGS:
        line('all maps', setting, pooled[setting], pooled['base'])


if __name__ == '__main__':
    main()
