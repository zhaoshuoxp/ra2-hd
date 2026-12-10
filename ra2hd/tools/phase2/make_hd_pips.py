#!/usr/bin/env python3
"""Phase 2: an HD `pips.png` for the RA2 HD mod (VERA's interface picture
for PIPS.SHP, `docs/en/picture-model-art.md`, "Interface art").

Retail draws a building's health bar as a row of 10x7 PIPS frames (filled
frames 1/2/4 for green/yellow/red, empty frame 0), which at the battlefield's
2x or more show as blocks. RA2 HD (the Electron app, `createHdBuildingHealthBar`
with its `qs` box drawing) redraws each building pip as a small vector cube on
a box one pip wide and two pixels taller (it reaches two pixels above the
pip), with its colours taken from the retail frame: the top face's fill from
pixel (4,1) and outline from (4,0), the left face from (1,3), the right from
(8,3), the side outlines from (4,6); the empty pip is the three faces'
outlines in (4,0)'s colour. This draws the same cubes, antialiased, at
`--scale` times the game's pixels, and keeps every other frame (unit pips,
rank, cargo) as retail's pixels, enlarged. Colours are PALETTE.PAL's, each
6-bit value times 4, as the game draws them.

The picture has the SHP's canvas and frame count (VERA uses a picture only
when they match), so it is made per edition: YR's PIPS.SHP (21 frames, 16x16)
for the mod's `pips.png`, RA2's (19 frames, 10x15) for `pips.ra2.png`.

Usage: make_hd_pips.py PIPS.SHP PALETTE.PAL OUT.png [--scale 4] [--sheet PNG]
"""
import os as _os, sys as _sys
_sys.path.insert(0, _os.path.join(_os.path.dirname(_os.path.abspath(__file__)), '..'))
import ra2hd_paths as P  # noqa: E402  paths from ra2hd/config.toml
import argparse
import os
import sys

import numpy as np
from PIL import Image, ImageDraw

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'phase1'))
from apng_frames import save_apng  # noqa: E402
from convert_pictures import decode_shp  # noqa: E402

# The building pips' frames: the filled ones and the empty one.
FILLED = (1, 2, 4)
EMPTY = 0
# RA2 HD's cube on a 10x9 box (pip width, pip height + 2), in box pixels.
TOP = [(5, .35), (9.6, 2.65), (5, 4.95), (.4, 2.65)]
LEFT = [(.4, 2.65), (5, 4.95), (5, 8.65), (.4, 6.35)]
RIGHT = [(5, 4.95), (9.6, 2.65), (9.6, 6.35), (5, 8.65)]
LINE = .35
# Supersampling of the drawing before it is reduced to the picture's scale.
SUPER = 8


def colour(pal, frame, x, y):
    fx, fy, w, h, px = frame
    return tuple(int(v) * 4 for v in pal[px[y * w + x]]) + (255,)


def cube(pal, frame, empty, scale):
    """The cube on its 10x9 box at `scale`, antialiased (RGBA)."""
    k = scale * SUPER
    im = Image.new('RGBA', (10 * k, 9 * k), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)

    def face(points, fill, line):
        pts = [(x * k, y * k) for x, y in points]
        if fill:
            d.polygon(pts, fill=fill)
        if line:
            width = max(1, round(LINE * k))
            d.line(pts + [pts[0]], fill=line, width=width, joint='curve')
            r = width / 2
            for x, y in pts:
                d.ellipse([x - r, y - r, x + r, y + r], fill=line)

    if empty:
        edge = colour(pal, frame, 4, 0)
        for points in (LEFT, RIGHT, TOP):
            face(points, None, edge)
    else:
        edge = colour(pal, frame, 4, 6)
        face(LEFT, colour(pal, frame, 1, 3), edge)
        face(RIGHT, colour(pal, frame, 8, 3), edge)
        face(TOP, colour(pal, frame, 4, 1), colour(pal, frame, 4, 0))
    # Reduce with premultiplied alpha, so edges do not darken.
    a = np.asarray(im).astype(np.float64) / 255.0
    a[..., :3] *= a[..., 3:4]
    h, w = 9 * scale, 10 * scale
    a = a.reshape(h, SUPER, w, SUPER, 4).mean(axis=(1, 3))
    rgb = np.where(a[..., 3:4] > 0, a[..., :3] / np.maximum(a[..., 3:4], 1e-9), 0)
    return Image.fromarray((np.dstack([rgb, a[..., 3:4]]).clip(0, 1) * 255).round().astype(np.uint8))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('shp')
    ap.add_argument('pal')
    ap.add_argument('out')
    ap.add_argument('--scale', type=int, default=4)
    ap.add_argument('--sheet')
    a = ap.parse_args()
    (cw, ch), frames = decode_shp(open(a.shp, 'rb').read())
    pal = np.frombuffer(open(a.pal, 'rb').read()[:768], np.uint8).reshape(256, 3)
    s = a.scale
    out = []
    for i, frame in enumerate(frames):
        fx, fy, w, h, px = frame
        canvas = Image.new('RGBA', (cw * s, ch * s), (0, 0, 0, 0))
        if px is not None and i in FILLED + (EMPTY,):
            if (w, h) != (10, 7):
                sys.exit(f'frame {i} is {w}x{h}, not a 10x7 building pip')
            # The box starts two pixels above the pip.
            canvas.alpha_composite(cube(pal, frame, i == EMPTY, s), (fx * s, (fy - 2) * s))
        elif px is not None:
            idx = np.frombuffer(px, np.uint8).reshape(h, w)
            rgba = np.zeros((h, w, 4), np.uint8)
            rgba[..., :3] = pal[idx].astype(np.uint16) * 4
            rgba[..., 3] = np.where(idx > 0, 255, 0)
            big = Image.fromarray(rgba).resize((w * s, h * s), Image.NEAREST)
            canvas.alpha_composite(big, (fx * s, fy * s))
        out.append(canvas)
    save_apng(out, a.out)
    print(f'{a.out}: {len(out)} frames, {cw * s}x{ch * s} ({cw}x{ch} at {s}x)')
    if a.sheet:
        # The building frames beside retail's, enlarged, to check by eye.
        z = 12
        sheet = Image.new('RGBA', (8 * 10 * z + 70, 2 * 11 * z + 30), (40, 44, 48, 255))
        for n, i in enumerate((EMPTY,) + FILLED):
            fx, fy, w, h, px = frames[i]
            idx = np.frombuffer(px, np.uint8).reshape(h, w)
            rgba = np.zeros((h, w, 4), np.uint8)
            rgba[..., :3] = pal[idx].astype(np.uint16) * 4
            rgba[..., 3] = np.where(idx > 0, 255, 0)
            retail = Image.fromarray(rgba).resize((w * z, h * z), Image.NEAREST)
            sheet.alpha_composite(retail, (10 + n * (10 * z + 20), 10 + 2 * z))
            hd = out[i].crop((fx * s, (fy - 2) * s, (fx + 10) * s, (fy + 7) * s))
            sheet.alpha_composite(hd.resize((10 * z, 9 * z), Image.LANCZOS), (10 + n * (10 * z + 20), 11 * z + 20))
        sheet.save(a.sheet)


if __name__ == '__main__':
    main()
