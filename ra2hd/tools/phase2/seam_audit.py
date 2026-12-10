#!/usr/bin/env python3
"""Phase 2, W3.2: seam audit of terrain cell edges, RA2 HD against retail.

Takes one view of a map captured twice at the same zoom (200%), with the HD
mod and without it (survey scripts in `phase2/work/bridges`), and measures
every edge between two terrain cells of one level:

- step: how far the mean colour on one side of the edge is from the other
  side's (a band 8 px deep along the edge, its corners left out);
- line: how far the edge itself (the 3 px on it) is from both sides (a
  thin dark or light line along the joint).

Retail's own step and line at the same edge are the reference: textures
change across many edges in retail too. What RA2 HD adds is the HD value
minus retail's. Edges are grouped by the two tile sets that meet and by
art source (an HD picture in the pack, or retail where RA2 HD registered
none), so a class of joint that steps everywhere shows as a class.

The cell grid is found by drawing the retail tiles around the camera cell
and correlating that with the retail capture; the HD capture is aligned to
the retail one. Pixels another cell's tile draws over (cliff and shore
extra images) and pixels that do not look like the cell's tile in the
retail capture (units, buildings, trees) are left out; an edge needs most
of both bands clear. Cells with an overlay (ore, walls, bridges) and the
cells around them are left out too: HD and retail draw those differently.

Usage: seam_audit.py --map MAP --theater THEATER --pan X,Y --hd HD.png
       --retail RT.png --label LABEL --out DIR [--dump DIR] [--pack DIR]
Writes DIR/LABEL.json (every edge measured) and DIR/LABEL-worst.png (the
worst edges, HD and retail side by side), and prints the classes.
"""
import os as _os, sys as _sys
_sys.path.insert(0, _os.path.join(_os.path.dirname(_os.path.abspath(__file__)), '..'))
import ra2hd_paths as P  # noqa: E402  paths from ra2hd/config.toml
import argparse
import base64
import collections
import glob
import json
import os
import re
import struct
import sys

import numpy as np
from PIL import Image, ImageDraw
from scipy.signal import fftconvolve

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'phase1'))
from convert_pictures import THEATER_EXT, Retail  # noqa: E402
from convert_terrain import ISO_PALETTE, decode_tmp  # noqa: E402
from iso_map import map_cells  # noqa: E402
sys.path.insert(0, HERE)
from inventory_theaters import lcw_decode  # noqa: E402

THEATER_INI = {'TEMPERATE': 'temperatmd.ini', 'SNOW': 'snowmd.ini', 'URBAN': 'urbanmd.ini',
               'NEWURBAN': 'urbannmd.ini', 'DESERT': 'desertmd.ini', 'LUNAR': 'lunarmd.ini'}
DUMPS = {'TEMPERATE': 'phase1/work/terrain-dump'}
REPO = P.get('work')  # the work tree (was the tools' parent)
# Cells drawn around the camera cell for the grid search.
REACH = 30
# Band depth either side of an edge and the part of the edge measured, in
# cell units (a cell is 120x60 px at 200%: 0.12 is about 8 px across).
DEPTH, ON_EDGE, ALONG = 0.12, 0.04, (0.2, 0.8)
# Share of a band that must show the cell's own tile.
CLEAR = 0.7
# Worst edges shown.
SHOW = 12


def tile_sets(ini_text):
    """[(first tile index, count, file name, set name)] of a theater INI."""
    out, first = [], 0
    for m in re.finditer(r'^\[TileSet(\d{4})\][^\n]*\n((?:(?:[^\[\n][^\n]*)?\n)*)', ini_text, re.M):
        body = m.group(2)
        count = re.search(r'^TilesInSet\s*=\s*(\d+)', body, re.M)
        name = re.search(r'^FileName\s*=\s*(\S+)', body, re.M)
        set_name = re.search(r'^SetName\s*=\s*(.+?)\s*$', body, re.M)
        if not count:
            continue
        out.append((first, int(count.group(1)), name.group(1) if name else '',
                    set_name.group(1) if set_name else m.group(1)))
        first += int(count.group(1))
    return out


def find_set(sets, tile):
    for first, count, name, set_name in sets:
        if first <= tile < first + count:
            return first, name, set_name
    return None


def overlay_cells(map_text):
    """Cells with an overlay (ore, walls, fences, bridges): HD and retail
    draw those differently, so their edges are no terrain seam."""
    m = re.search(r'^\[OverlayPack\][^\n]*\n((?:(?:[^\[\n][^\n]*)?\n)*)', map_text.replace('\r\n', '\n'), re.M)
    if not m:
        return set()
    lines = [ln.split('=', 1) for ln in m.group(1).split('\n') if '=' in ln]
    raw = base64.b64decode(''.join(v.strip() for k, v in sorted(lines, key=lambda kv: int(kv[0]))))
    data, i = bytearray(), 0
    while i + 4 <= len(raw):
        csize, usize = raw[i] | raw[i + 1] << 8, raw[i + 2] | raw[i + 3] << 8
        data += lcw_decode(raw[i + 4:i + 4 + csize], usize)
        i += 4 + csize
    return {(n % 512, n // 512) for n, b in enumerate(data) if b != 0xFF}


def masked_ncc(image, template):
    t = template - template.mean()
    n = template.size
    num = fftconvolve(image, t[::-1, ::-1], 'valid')
    ones = np.ones_like(template)
    s1 = fftconvolve(image, ones, 'valid')
    s2 = fftconvolve(image * image, ones, 'valid')
    var = np.maximum(s2 - s1 * s1 / n, 1e-6)
    return num / np.sqrt(var * (t * t).sum())


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--map', required=True)
    ap.add_argument('--theater', required=True)
    ap.add_argument('--pan', required=True, help='X,Y: the cell the camera was centred on')
    ap.add_argument('--hd', required=True)
    ap.add_argument('--retail', required=True)
    ap.add_argument('--label', required=True)
    ap.add_argument('--out', required=True)
    ap.add_argument('--dump', help='VERA terrain dump of the theater (default by theater)')
    ap.add_argument('--pack', default=os.path.join(P.get('mod'), 'hd_art', 'pack'))
    ap.add_argument('--asset', default=P.asset())
    ap.add_argument('--cache', default=os.path.join(REPO, 'phase1/work/retail-cache'))
    args = ap.parse_args()
    os.makedirs(args.out, exist_ok=True)
    retail = Retail(args.asset, args.cache, args.theater)
    sets = tile_sets(open(retail.file(THEATER_INI[args.theater]), encoding='latin1').read())
    raw = open(retail.file(ISO_PALETTE[args.theater]), 'rb').read()[:768]
    pal = (np.frombuffer(raw, np.uint8).reshape(256, 3).astype(np.uint16) << 2).astype(np.uint8)
    dump = args.dump or os.path.join(REPO, DUMPS.get(args.theater, f'phase2/work/terrain-dump/{args.theater}'))
    dumps = {}
    for path in glob.glob(os.path.join(dump, '*.rgba')):
        data = open(path, 'rb').read()
        w, h = struct.unpack_from('<HH', data, 0)
        rgba = np.frombuffer(data, np.uint8, w * h * 4, 4).reshape(h, w, 4)
        dumps[(w, h, (rgba[..., :3] * (rgba[..., 3:4] > 0)).tobytes())] = os.path.basename(path)[:16]

    px, py = (int(v) for v in args.pan.split(','))
    # (HD ore and gems are drawn larger than retail's, into the cells
    # around: those are left out as well.)
    overlays = {(x + i, y + j) for x, y in overlay_cells(open(args.map, 'rb').read().decode('latin-1'))
                for i in (-1, 0, 1) for j in (-1, 0, 1)}
    cells = {}
    for x, y, tile, sub, level in map_cells(args.map):
        if abs(x - px) <= REACH and abs(y - py) <= REACH:
            # (No tile is the theater's first, clear ground.)
            cells[(x, y)] = (0, 0, level) if tile in (-1, 0xFFFF) else (tile, sub, level)
    # Retail tiles drawn at 1x, in VERA's order (back to front), keeping
    # which cell each pixel belongs to.
    templates, info = {}, {}
    span_x = [(x - y) * 30 for x, y in cells]
    span_y = [(x + y) * 15 - 15 * cells[(x, y)][2] for x, y in cells]
    bx, by = min(span_x) - 64, min(span_y) - 160
    cw, ch = max(span_x) - bx + 128, max(span_y) - by + 128
    canvas = np.zeros((ch, cw, 3), np.uint8)
    owner = np.full((ch, cw), -1, np.int64)
    keys = sorted(cells, key=lambda c: (c[0] + c[1], cells[c][2]))
    index = {c: i for i, c in enumerate(keys)}
    for c in keys:
        x, y = c
        tile, sub, level = cells[c]
        found = find_set(sets, tile)
        if not found:
            continue
        first, name, set_name = found
        member = f'{name}{tile - first + 1:02d}.{THEATER_EXT[args.theater]}'
        if member not in templates:
            path = retail.file(member)
            templates[member] = decode_tmp(open(path, 'rb').read())[1] if path else []
        subs = templates[member]
        if sub >= len(subs) or subs[sub] is None:
            continue
        ind, alpha, (w, h), (ox, oy) = subs[sub]
        key = (w, h, (pal[ind] * alpha[..., None]).astype(np.uint8).tobytes())
        picture = dumps.get(key)
        hd = bool(picture) and os.path.exists(os.path.join(args.pack, 'terrain', picture + '.png'))
        info[c] = {'set': set_name, 'member': member, 'level': level, 'hd': hd}
        X, Y = (x - y) * 30 + ox - bx, (x + y) * 15 - 15 * level + oy - by
        region = canvas[Y:Y + h, X:X + w]
        region[alpha] = pal[ind][alpha]
        owner[Y:Y + h, X:X + w][alpha] = index[c]

    rt = np.asarray(Image.open(args.retail).convert('RGB')).astype(float)
    hd_shot = np.asarray(Image.open(args.hd).convert('RGB')).astype(float)
    H, W = rt.shape[:2]
    # The grid: the retail capture (at 1x) against the drawn tiles.
    small = rt.reshape(H // 2, 2, W // 2, 2, 3).mean((1, 3)).mean(-1)
    drawn = canvas.astype(float).mean(-1)
    if drawn.shape[0] < small.shape[0] or drawn.shape[1] < small.shape[1]:
        sys.exit('the drawn area is smaller than the view: raise REACH')
    score = masked_ncc(drawn, small)
    iy, ix = np.unravel_index(np.argmax(score), score.shape)
    print(f'grid: view at ({ix}, {iy}) of the drawn tiles, match {score[iy, ix]:.2f}')
    if os.environ.get('SEAM_DEBUG'):
        Image.fromarray(canvas[iy:iy + H // 2, ix:ix + W // 2]).save(os.environ['SEAM_DEBUG'])
    if score[iy, ix] < 0.35:
        sys.exit('the retail capture does not match the map around the camera cell')
    # HD capture against retail (same camera up to a few pixels).
    g_rt, g_hd = rt.mean(-1), hd_shot.mean(-1)
    t = g_rt[200:H - 200, 200:W - 200]
    t = t - t.mean()
    s = fftconvolve(g_hd - g_hd.mean(), t[::-1, ::-1], 'valid')
    sy, sx = np.unravel_index(np.argmax(s), s.shape)
    dx, dy = sx - 200, sy - 200
    print(f'HD capture off the retail one by ({dx}, {dy})')

    # Screen pixel -> drawn canvas (1x) and cell coordinates.
    yy, xx = np.mgrid[0:H, 0:W]
    cx, cy = xx // 2 + ix, yy // 2 + iy
    own = owner[cy.clip(0, ch - 1), cx.clip(0, cw - 1)]
    ref = canvas[cy.clip(0, ch - 1), cx.clip(0, cw - 1)].astype(float)
    # Clear: the retail capture looks like the cell's tile under a light
    # fitted per cell.
    clear = np.zeros((H, W), bool)
    for c, i in index.items():
        m = own == i
        if m.sum() < 50:
            continue
        a, b = ref[m], rt[m]
        gain = (a * b).sum(0) / np.maximum((a * a).sum(0), 1)
        clear[m] = np.abs(b - a * gain).mean(-1) < 18
    hd_al = np.zeros_like(rt)
    y0, y1, x0, x1 = max(0, -dy), min(H, H - dy), max(0, -dx), min(W, W - dx)
    hd_al[y0:y1, x0:x1] = hd_shot[y0 + dy:y1 + dy, x0 + dx:x1 + dx]
    inside = np.zeros((H, W), bool)
    inside[y0:y1, x0:x1] = True
    # Continuous cell coordinates (u, v) of a pixel for a given level: the
    # top corner of cell (x, y) is (x - y) * 30 + 30, (x + y) * 15 at 1x.
    fx = (xx / 2 + ix + bx).astype(float)
    fy = (yy / 2 + iy + by).astype(float)

    def uv(level):
        a, b = (fx - 30) / 30, (fy + 15 * level) / 15
        return (a + b) / 2, (b - a) / 2

    by_level = {}
    edges = []
    for (x, y), ci in info.items():
        for nx, ny, across in ((x + 1, y, 'u'), (x, y + 1, 'v')):
            cj = info.get((nx, ny))
            if not cj or cj['level'] != ci['level'] or (x, y) in overlays or (nx, ny) in overlays:
                continue
            level = ci['level']
            if level not in by_level:
                by_level[level] = uv(level)
            u, v = by_level[level]
            if across == 'u':
                d, a = u - (x + 1), v - y
            else:
                d, a = v - (y + 1), u - x
            along = (a > ALONG[0]) & (a < ALONG[1])
            near = along & (np.abs(d) < DEPTH)
            if not near.any():
                continue
            ys, xs = np.nonzero(near)
            dd = d[ys, xs]
            o = own[ys, xs]
            ok = inside[ys, xs]
            side_a = ok & (dd < 0) & (dd > -DEPTH) & (o == index[(x, y)])
            side_b = ok & (dd > 0) & (dd < DEPTH) & (o == index[(nx, ny)])
            n_a = ((dd < 0) & (dd > -DEPTH)).sum()
            n_b = ((dd > 0) & (dd < DEPTH)).sum()
            if n_a < 100 or n_b < 100:
                continue
            ca = side_a & clear[ys, xs]
            cb = side_b & clear[ys, xs]
            if ca.sum() < CLEAR * n_a or cb.sum() < CLEAR * n_b:
                continue
            on = (np.abs(dd) < ON_EDGE) & ok
            flank_a = ca & (dd < -ON_EDGE * 1.5)
            flank_b = cb & (dd > ON_EDGE * 1.5)
            row = {'cells': [[x, y], [nx, ny]], 'sets': [ci['set'], cj['set']],
                   'members': [ci['member'], cj['member']], 'hd': [ci['hd'], cj['hd']], 'level': level}
            for tag, img in (('hd', hd_al), ('rt', rt)):
                pix = img[ys, xs]
                ma, mb = pix[ca].mean(0), pix[cb].mean(0)
                step = float(np.abs(ma - mb).mean())
                lum = pix.mean(-1)
                line = float(lum[on].mean() - (lum[flank_a].mean() + lum[flank_b].mean()) / 2)
                row[tag] = {'step': round(step, 1), 'line': round(line, 1)}
            row['extra_step'] = round(row['hd']['step'] - row['rt']['step'], 1)
            row['extra_line'] = round(abs(row['hd']['line']) - abs(row['rt']['line']), 1)
            cyx = (int(ys.mean()), int(xs.mean()))
            row['screen'] = [cyx[1], cyx[0]]
            edges.append(row)
    print(f'{len(edges)} edges measured of {len(info)} cells')
    json.dump({'map': os.path.basename(args.map), 'theater': args.theater, 'pan': [px, py],
               'hd_offset': [int(dx), int(dy)], 'edges': edges},
              open(os.path.join(args.out, args.label + '.json'), 'w'), indent=1)

    classes = collections.defaultdict(list)
    for e in edges:
        a, b = sorted(zip(e['sets'], e['hd']))
        same = 'same set' if a[0] == b[0] else 'two sets'
        src = 'HD|HD' if a[1] and b[1] else ('retail|retail' if not a[1] and not b[1] else 'HD|retail')
        classes[(a[0], b[0], src, same)].append(e)
    print(f'{"class":60s} {"n":>4s} {"step+ med":>9s} {"p90":>6s} {"line+ med":>9s} {"p90":>6s}')
    rows = []
    for k, es in classes.items():
        st = np.array([e['extra_step'] for e in es])
        ln = np.array([e['extra_line'] for e in es])
        rows.append((float(np.median(st)), k, len(es), float(np.percentile(st, 90)), float(np.median(ln)),
                     float(np.percentile(ln, 90))))
    for med, k, n, p90, lmed, lp90 in sorted(rows, reverse=True):
        name = f'{k[0]} | {k[1]} ({k[2]})' if k[0] != k[1] else f'{k[0]} ({k[2]})'
        print(f'{name[:60]:60s} {n:4d} {med:9.1f} {p90:6.1f} {lmed:9.1f} {lp90:6.1f}')

    # The worst edges by either measure, HD and retail side by side.
    worst = sorted(edges, key=lambda e: -max(e['extra_step'], e['extra_line']))[:SHOW]
    tiles = []
    for e in worst:
        X, Y = e['screen']
        box = (max(X - 90, 0), max(Y - 60, 0), min(X + 90, W), min(Y + 60, H))
        pair = []
        for img in (hd_al, rt):
            im = Image.fromarray(np.clip(img[box[1]:box[3], box[0]:box[2]], 0, 255).astype(np.uint8))
            im = im.resize((im.width * 2, im.height * 2), Image.NEAREST)
            dr = ImageDraw.Draw(im)
            dr.ellipse([2 * (X - box[0]) - 4, 2 * (Y - box[1]) - 4, 2 * (X - box[0]) + 4, 2 * (Y - box[1]) + 4],
                       outline=(255, 0, 0))
            pair.append(im)
        row = Image.new('RGB', (pair[0].width * 2 + 6, pair[0].height + 22), (20, 20, 20))
        row.paste(pair[0], (0, 22))
        row.paste(pair[1], (pair[0].width + 6, 22))
        ImageDraw.Draw(row).text((4, 4), f"{e['sets'][0]} | {e['sets'][1]}  step +{e['extra_step']}  "
                                        f"line +{e['extra_line']}  cells {e['cells']}", fill=(255, 220, 120))
        tiles.append(row)
    if tiles:
        cols = 2
        tw, th = max(t.width for t in tiles), max(t.height for t in tiles)
        sheet = Image.new('RGB', (cols * (tw + 8), ((len(tiles) + cols - 1) // cols) * (th + 8)), (10, 10, 10))
        for n, t in enumerate(tiles):
            sheet.paste(t, ((n % cols) * (tw + 8), (n // cols) * (th + 8)))
        sheet.save(os.path.join(args.out, args.label + '-worst.png'))


if __name__ == '__main__':
    main()
