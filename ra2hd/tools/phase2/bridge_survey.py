#!/usr/bin/env python3
"""Phase 2, W3.1: where each bridge kind sits on a map.

Usage: bridge_survey.py MAP [PREFIX ...]
Prints, per overlay type matching a prefix (default the bridge kinds), the
cells it covers grouped into connected runs, largest first, with each run's
middle cell (x,y as VERA20K_SPAWN_CAMERA_PAN takes it).
"""
import os as _os, sys as _sys
_sys.path.insert(0, _os.path.join(_os.path.dirname(_os.path.abspath(__file__)), '..'))
import ra2hd_paths as P  # noqa: E402  paths from ra2hd/config.toml
import base64
import collections
import os
import re
import subprocess
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from inventory_theaters import lcw_decode  # noqa: E402

ASSET = P.asset()


def sections(text):
    out, cur = collections.defaultdict(list), None
    for raw in text.split('\n'):
        line = raw.split(';', 1)[0].strip()
        m = re.match(r'^\[([^\]]+)\]', line)
        if m:
            cur = m.group(1).strip()
            continue
        if cur and '=' in line:
            k, v = line.split('=', 1)
            out[cur].append((k.strip(), v.strip()))
    return out


def overlay_types():
    with tempfile.TemporaryDirectory() as tmp:
        p = subprocess.run([ASSET, 'extract', 'rulesmd.ini', '--out', tmp], capture_output=True, text=True,
                           cwd=P.REPO)
        path = re.search(r'"path": "([^"]+)"', p.stdout).group(1)
        rules = sections(open(path, 'rb').read().decode('latin-1'))
    return [v.upper() for k, v in sorted(rules['OverlayTypes'], key=lambda kv: int(kv[0]) if kv[0].isdigit() else 0)]


def main():
    text = open(sys.argv[1], 'rb').read().decode('latin-1')
    prefixes = [p.upper() for p in sys.argv[2:]] or ['BRIDGE', 'LOBRD', 'BRIDGEB']
    s = sections(text)
    pack = [v for k, v in sorted(s['OverlayPack'], key=lambda kv: int(kv[0]))]
    raw = base64.b64decode(''.join(pack))
    data, i = bytearray(), 0
    while i + 4 <= len(raw):
        csize, usize = raw[i] | raw[i + 1] << 8, raw[i + 2] | raw[i + 3] << 8
        data += lcw_decode(raw[i + 4:i + 4 + csize], usize)
        i += 4 + csize
    names = overlay_types()
    cells = collections.defaultdict(set)
    for idx, b in enumerate(data):
        if b == 0xFF or b >= len(names):
            continue
        name = names[b]
        kind = next((p for p in sorted(prefixes, key=len, reverse=True) if name.startswith(p)), None)
        if kind:
            cells[kind].add((idx % 512, idx // 512))
    for kind, cs in cells.items():
        left, runs = set(cs), []
        while left:
            stack, run = [left.pop()], []
            while stack:
                c = stack.pop()
                run.append(c)
                for dx in (-1, 0, 1):
                    for dy in (-1, 0, 1):
                        n = (c[0] + dx, c[1] + dy)
                        if n in left:
                            left.remove(n)
                            stack.append(n)
            runs.append(sorted(run))
        runs.sort(key=len, reverse=True)
        for run in runs[:4]:
            mid = run[len(run) // 2]
            print(f'{kind}: {len(run)} cells, middle {mid[0]},{mid[1]}, from {run[0]} to {run[-1]}')


if __name__ == '__main__':
    main()
