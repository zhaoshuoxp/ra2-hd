#!/usr/bin/env python3
"""Phase 1 converter: RA2 HD terrain tiles -> VERA20K HD terrain pack.

RA2 HD registers terrain by TMP member and sub-tile (`tmp-terrain-hd-v1`):
per group, raw RGBA atlases at 2X and 4X with one rectangle per image in
member order. VERA20K's HD terrain (`render::hd_terrain`, docs/hd-art.md)
looks a tile up by FNV-1a 64 of (width u16, height u16, the RGBA it colours
the tile with) and wants `terrain/<hash>.png`, exactly 2x the tile.

VERA's own dump (`VERA20K_HD_DUMP_TERRAIN`) gives the hash and RGBA of every
tile a map load draws. Each retail sub-tile RA2 HD registered is decoded and
coloured with the theater's iso palette; a dumped tile whose coloured pixels
equal it takes RA2 HD's 4X image, box-filtered to 2x in premultiplied alpha,
alpha restricted to the native tile's coverage.

Usage: convert_terrain.py --resources DIR --dump DIR --pack DIR [--theater TEMPERATE]
"""
import os as _os, sys as _sys
_sys.path.insert(0, _os.path.join(_os.path.dirname(_os.path.abspath(__file__)), '..'))
import ra2hd_paths as P  # noqa: E402  paths from ra2hd/config.toml
import argparse
import glob
import json
import os
import struct
import sys

import numpy as np
from PIL import Image

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from convert_pictures import THEATER_EXT, Retail, load_palette, premul_box  # noqa: E402

ISO_PALETTE = {'TEMPERATE': 'isotem.pal', 'SNOW': 'isosno.pal', 'URBAN': 'isourb.pal',
               'NEWURBAN': 'isoubn.pal', 'DESERT': 'isodes.pal', 'LUNAR': 'isolun.pal'}


def diamond_rows(bw, bh):
    """(x, width) of each row of a bw x bh iso tile's diamond."""
    rows, half = [], bh // 2
    for y in range(bh):
        w = 4 * (y + 1) if y < half else 4 * (bh - y - 1)
        w = min(w, bw)
        rows.append(((bw - w) // 2, w))
    return rows


def decode_tmp(data):
    """Sub-tiles of a TS/RA2 TMP as VERA20K decodes them (`tmp_decode`):
    per cell (indices, alpha, logical size, diamond offset) or None. The
    canvas spans the diamond and any extra image; inside the diamond every
    index is opaque (index 0 included), outside it only the extra image's
    non-zero indices are."""
    tw, th, bw, bh = struct.unpack_from('<iiii', data, 0)
    tiles = []
    for i in range(tw * th):
        off = struct.unpack_from('<i', data, 16 + 4 * i)[0]
        if off == 0:
            tiles.append(None)
            continue
        (sx, sy, extra_off, _z_off, _ez_off, rex, rey, ew, eh, flags) = struct.unpack_from('<iiiiiiiIII', data, off)
        has_extra = flags & 1
        ex, ey = (rex - sx, rey - sy) if has_extra else (0, 0)
        if has_extra:
            min_x, min_y = min(0, ex), min(0, ey)
            max_x, max_y = max(bw, ex + ew), max(bh, ey + eh)
        else:
            min_x, min_y, max_x, max_y = 0, 0, bw, bh
        W, H = max_x - min_x, max_y - min_y
        ind = np.zeros((H, W), np.uint8)
        alpha = np.zeros((H, W), bool)
        p = off + 52
        for y, (x0, w) in enumerate(diamond_rows(bw, bh)):
            if w:
                ind[y - min_y, x0 - min_x:x0 - min_x + w] = np.frombuffer(data, np.uint8, w, p)
                alpha[y - min_y, x0 - min_x:x0 - min_x + w] = True
            p += w
        if has_extra and ew and eh:
            extra = np.frombuffer(data, np.uint8, ew * eh, off + extra_off).reshape(eh, ew)
            region = ind[ey - min_y:ey - min_y + eh, ex - min_x:ex - min_x + ew]
            mask = extra != 0
            region[mask] = extra[mask]
            alpha[ey - min_y:ey - min_y + eh, ex - min_x:ex - min_x + ew] |= mask
        tiles.append((ind, alpha, (W, H), (min_x, min_y)))
    return (bw, bh), tiles


def fnv1a64(width, height, rgba):
    h = 0xcbf29ce484222325
    for b in struct.pack('<HH', width, height) + rgba:
        h ^= b
        h = (h * 0x100000001b3) & 0xFFFFFFFFFFFFFFFF
    return h


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--resources', required=True)
    ap.add_argument('--dump', required=True)
    ap.add_argument('--pack', required=True)
    ap.add_argument('--theater', default='TEMPERATE')
    ap.add_argument('--asset', default=P.asset())
    ap.add_argument('--cache', default=P.work('phase1', 'work', 'retail-cache'))
    a = ap.parse_args()
    retail = Retail(a.asset, a.cache, a.theater)
    # VERA colours tiles with the 6-bit palette shifted left by two (57 -> 228).
    raw = open(retail.file(ISO_PALETTE[a.theater]), 'rb').read()[:768]
    pal = (np.frombuffer(raw, np.uint8).reshape(256, 3).astype(np.uint16) << 2).astype(np.uint8)
    sel_name = 'terrain-selection.json' if a.theater == 'TEMPERATE' else f'terrain-{a.theater.lower()}-selection.json'
    rev = json.load(open(os.path.join(a.resources, sel_name)))['revision']
    root = os.path.join(a.resources, 'terrain-packs', rev)
    manifest = json.load(open(os.path.join(root, 'manifest.json')))

    # Dumped tiles: key = the coloured RGB of the drawn pixels.
    dumps = {}
    for path in glob.glob(os.path.join(a.dump, '*.rgba')):
        data = open(path, 'rb').read()
        w, h = struct.unpack_from('<HH', data, 0)
        rgba = np.frombuffer(data, np.uint8, w * h * 4, 4).reshape(h, w, 4)
        key = (w, h, (rgba[..., :3] * (rgba[..., 3:4] > 0)).tobytes())
        dumps[key] = os.path.basename(path)[:16]

    out_dir = os.path.join(a.pack, 'terrain')
    os.makedirs(out_dir, exist_ok=True)
    stats = {'dumped': len(dumps), 'images': 0, 'matched': 0, 'written': 0, 'no_member': 0, 'unmatched': []}
    atlases = {}
    for group in manifest['groups']:
        variant = max(group['variants'], key=lambda v: v['density'])
        d = variant['density']
        factor = d // 2
        rects = variant['rects']
        flat = [(m, im) for m in group['members'] for im in m['images']]
        for (member, image), rect in zip(flat, rects):
            stats['images'] += 1
            tmp = retail.file(image['member'])
            if not tmp:
                stats['no_member'] += 1
                continue
            (bw, bh), tiles = decode_tmp(open(tmp, 'rb').read())
            sub = image['subTile']
            if sub >= len(tiles) or tiles[sub] is None:
                continue
            ind, covered, (cw, ch), _origin = tiles[sub]
            rgb = pal[ind]
            key = (cw, ch, (rgb * covered[..., None]).astype(np.uint8).tobytes())
            name = dumps.get(key)
            if not name:
                stats['unmatched'].append(f"{image['member']}#{sub}")
                continue
            stats['matched'] += 1
            if variant['file'] not in atlases:
                W, H = variant['size']
                raw = np.fromfile(os.path.join(root, variant['file']), np.uint8).reshape(H, W, 4)
                atlases[variant['file']] = raw.astype(np.float64) / 255
            atlas = atlases[variant['file']]
            x, y, w, h = rect
            crop = atlas[y:y + h, x:x + w]
            want = (ch * 2 * factor, cw * 2 * factor)
            if crop.shape[0] < want[0] or crop.shape[1] < want[1]:
                pad = np.zeros(want + (4,))
                pad[:crop.shape[0], :crop.shape[1]] = crop[:want[0], :want[1]]
                crop = pad
            baked = premul_box(crop[:want[0], :want[1]], factor)
            cover2 = covered.repeat(2, 0).repeat(2, 1)
            baked[..., 3] = np.where(cover2, 1.0, 0.0)
            img = Image.fromarray((np.clip(baked, 0, 1) * 255 + 0.5).astype(np.uint8), 'RGBA')
            img.save(os.path.join(out_dir, name + '.png'))
            stats['written'] += 1
    stats['unmatched_count'] = len(stats['unmatched'])
    stats['unmatched'] = stats['unmatched'][:40]
    json.dump(stats, open(os.path.join(a.pack, 'terrain-report.json'), 'w'), indent=1)
    print(json.dumps({k: v for k, v in stats.items() if k != 'unmatched'}))


if __name__ == '__main__':
    sys.exit(main())
