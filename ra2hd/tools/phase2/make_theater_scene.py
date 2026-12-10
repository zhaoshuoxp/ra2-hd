#!/usr/bin/env python3
"""Phase 2, W4.3: the phase-1 benchmark scenes on a map of another theater.

The phase-1 scenes (`phase1/bench/make_phase1_map.py`: 8 houses, armies on a
ring 22 cells from a centre, attack-moving to it) need eight start
waypoints, as the bench seats 1 human and 7 computers on starts 0-7. A map
with fewer starts gets the missing ones on land as far as can be
from every other start and clear of the ring (farthest-point picks on the
map's preview, whose water is told by colour), so no house starts in another's base (a shared
start lost the human its base at once). The centre is the mean of the map's
own starts, which also serves as the camera pan (Long March's bench pan,
137,133, is its starts' mean). `--overlay PNG` draws the starts, the ring and
the centre on the preview, to check them by eye.

Usage: make_theater_scene.py IN.map OUT.map --mode once|constant --units N
       [--inflow N] [--center rx,ry] [--overlay PNG]
Prints the centre to use as `PAN`.
"""
import os as _os, sys as _sys
_sys.path.insert(0, _os.path.join(_os.path.dirname(_os.path.abspath(__file__)), '..'))
import ra2hd_paths as P  # noqa: E402  paths from ra2hd/config.toml
import argparse
import base64
import math
import os
import re
import struct
import subprocess
import sys
import tempfile

import numpy as np
from PIL import Image, ImageDraw

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from inventory_theaters import lzo1x_decode  # noqa: E402

PHASE1 = os.path.join(HERE, '..', 'phase1', 'bench', 'make_phase1_map.py')


def starts(text):
    m = re.search(r'^\[Waypoints\]\r?\n(.*?)(?=^\[|\Z)', text, re.S | re.M)
    out = {}
    for line in m.group(1).splitlines():
        key, _, value = line.partition('=')
        if key.strip().isdigit() and int(key) < 8 and value.strip():
            v = int(value)
            out[int(key)] = (v % 1000, v // 1000)
    return out


def preview(text):
    """The map's preview picture (LZO chunks of RGB) and its origin and scale:
    preview pixel (px, py) is map-local cell X = LX + px / 2, Y = LY + py."""
    w, h = (int(v) for v in re.search(r'^\[Preview\]\r?\nSize=0,0,(\d+),(\d+)', text, re.M).groups())
    pack = section_body(text, 'PreviewPack')
    data = base64.b64decode(''.join(line.split('=', 1)[1] for line in pack.splitlines() if '=' in line))
    out, i = bytearray(), 0
    while i < len(data):
        size, _full = struct.unpack('<HH', data[i:i + 4])
        out += lzo1x_decode(data[i + 4:i + 4 + size])
        i += 4 + size
    return Image.frombytes('RGB', (w, h), bytes(out[:w * h * 3]))


def section_body(text, name):
    return re.search(r'^\[' + name + r'\]\r?\n(.*?)(?=^\[|\Z)', text, re.S | re.M).group(1)


def frame(text):
    width = int(re.search(r'^Size=0,0,(\d+),\d+', section_body(text, 'Map'), re.M).group(1))
    lx, ly = (int(v) for v in re.search(r'^LocalSize=(\d+),(\d+)', section_body(text, 'Map'), re.M).groups())
    return width, lx, ly


def to_preview(text, rx, ry):
    width, lx, ly = frame(text)
    return ((rx - ry + width) / 2 - lx) * 2, (rx + ry - width - 2) / 2 - ly


def to_cell(text, px, py):
    width, lx, ly = frame(text)
    x, y = lx + px / 2, ly + py
    return round(x + y + 1), round(width - x + y + 1)


# A padded start keeps this far from the centre (cells), clear of the ring.
CLEAR_OF_CENTRE = 36


def pad_starts(text, found, centre):
    """Start waypoints 0-7 the map lacks, on land, each as far as can be
    from every start so far, 6 preview pixels from the edge and
    `CLEAR_OF_CENTRE` cells from the centre."""
    img = np.asarray(preview(text)).astype(int)
    r, g, b = img[..., 0], img[..., 1], img[..., 2]
    land = ~((b > r + 25) & (b > g)) & (img.sum(-1) > 60)
    land[:6], land[-6:], land[:, :8], land[:, -8:] = False, False, False, False
    ys, xs = np.nonzero(land)
    # Map-local X, Y to cells: a step in X or Y is a step in both rx and ry.
    cx, cy = to_preview(text, *centre)
    clear = np.hypot(xs / 2 - cx / 2, ys - cy) * math.sqrt(2) >= CLEAR_OF_CENTRE
    if clear.any():
        ys, xs = ys[clear], xs[clear]
    taken = [to_preview(text, *found[k]) for k in sorted(found)]
    lines = []
    for k in range(8):
        if k in found:
            continue
        dist = np.min([np.hypot(xs / 2 - x / 2, ys - y) for x, y in taken], axis=0)
        best = int(np.argmax(dist))
        rx, ry = to_cell(text, xs[best], ys[best])
        found[k] = (rx, ry)
        taken.append((xs[best], ys[best]))
        lines.append(f'{k}={ry * 1000 + rx}')
    if not lines:
        return text
    m = re.search(r'^\[Waypoints\]\r?\n', text, re.M)
    return text[:m.end()] + '\n'.join(lines) + '\n' + text[m.end():]


def overlay(text, found, centre, out, scale=3):
    im = preview(text)
    im = im.resize((im.width * scale, im.height * scale))
    d = ImageDraw.Draw(im)
    for k, (rx, ry) in found.items():
        x, y = to_preview(text, rx, ry)
        d.rectangle([x * scale - 6, y * scale - 6, x * scale + 6, y * scale + 6], outline=(255, 0, 0), width=3)
        d.text((x * scale + 8, y * scale - 8), str(k), fill=(255, 0, 0))
    cx, cy = centre
    for slot in range(8):
        a = slot * math.pi / 4
        x, y = to_preview(text, round(cx + math.cos(a) * 22), round(cy + math.sin(a) * 22))
        d.ellipse([x * scale - 7, y * scale - 7, x * scale + 7, y * scale + 7], outline=(255, 255, 0), width=3)
    x, y = to_preview(text, cx, cy)
    d.ellipse([x * scale - 9, y * scale - 9, x * scale + 9, y * scale + 9], fill=(255, 255, 255))
    im.save(out)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('inp')
    ap.add_argument('out')
    ap.add_argument('--mode', choices=('once', 'constant'), required=True)
    ap.add_argument('--units', type=int, required=True)
    ap.add_argument('--inflow', type=int, default=24)
    ap.add_argument('--center')
    ap.add_argument('--overlay')
    a = ap.parse_args()
    text = open(a.inp, 'rb').read().decode('latin-1')
    found = starts(text)
    if not found:
        sys.exit(f'{a.inp}: no start waypoints')
    if a.center:
        cx, cy = (int(v) for v in a.center.split(','))
    else:
        cx = round(sum(p[0] for p in found.values()) / len(found))
        cy = round(sum(p[1] for p in found.values()) / len(found))
    own = dict(found)
    text = pad_starts(text, found, (cx, cy))
    if a.overlay:
        overlay(text, found, (cx, cy), a.overlay)
    with tempfile.NamedTemporaryFile('wb', suffix='.map', delete=False) as tmp:
        tmp.write(text.encode('latin-1'))
    try:
        subprocess.run([sys.executable, PHASE1, tmp.name, a.out, '--mode', a.mode, '--units', str(a.units),
                        '--inflow', str(a.inflow), '--center', f'{cx},{cy}'], check=True)
    finally:
        os.unlink(tmp.name)
    added = ' '.join(f'{k}:{found[k][0]},{found[k][1]}' for k in sorted(found) if k not in own)
    print(f'starts={len(own)} centre={cx},{cy}' + (f' added {added}' if added else ''))


if __name__ == '__main__':
    main()
