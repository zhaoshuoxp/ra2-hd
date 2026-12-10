#!/usr/bin/env python3
"""Phase 3: drop the HD-only shadow blots from every building animation.

    python3 clean_anim_shadows_all.py --keep DIR [--dry-run] [--only NAMES]
        MOD_DIR [MOD_DIR/4x]

Many RA2 HD building animations (shipyard cranes, Psychic Dominator,
missile silo, Tesla coil, radar, Grinder, ...) cast, besides their ground
shadow, detached blots that hang in the air above and around the building
and jump with the frames: the HD render threw the shadow of high parts onto
nothing. Retail has none of them. The owner saw them on the Grinder and on
the Soviet radar.

For every animation picture a building's art names (every theater variant
the mod holds: the engine loads e.g. YGGRND_B in temperate and YAGRND_B in
snow), each shadow frame (the second half) is split into connected pieces
of solid shadow (alpha above SOLID). A piece other than the largest (the
ground shadow) is erased, with its faint edge, when more than OUTSIDE of it
lies outside the retail shadow frame of the same index, scaled up and grown
by GROW retail pixels; so is any piece wholly above the ground shadow when
the retail frame has no shadow up there at all. The ground shadow is never
touched. Originals are kept in --keep (outside the mod) and are always the
source, so the tool can be run again.
"""
import os as _os, sys as _sys
_sys.path.insert(0, _os.path.join(_os.path.dirname(_os.path.abspath(__file__)), '..'))
import ra2hd_paths as P  # noqa: E402  paths from ra2hd/config.toml
import argparse
import glob
import os
import re
import shutil
import sys

import numpy as np
from scipy import ndimage

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'phase1'))
from apng_frames import read_apng, save_apng  # noqa: E402
from convert_pictures import decode_shp  # noqa: E402

RETAIL = P.work('phase2', 'work', 'retail-cache')
OUTSIDE = 0.8
GROW = 2
SOLID = 64
ANIM_KEY = re.compile(r'^(activeanim|idleanim|specialanim|productionanim|superanim|'
                      r'preproductionanim|turretanim)(two|three|four)?(damaged|garrisoned)?$')


def read_ini(path):
    secs, cur = {}, None
    for line in open(path, encoding='latin-1'):
        line = line.split(';')[0].strip()
        if not line:
            continue
        if line.startswith('['):
            cur = line[1:line.index(']')].upper()
            secs.setdefault(cur, {})
        elif cur and '=' in line:
            k, v = line.split('=', 1)
            secs[cur][k.strip().lower()] = v.strip()
    return secs


def shadowed_anim_images(art):
    images = set()
    for d in art.values():
        for k, v in d.items():
            if ANIM_KEY.match(k) and v.lower() != 'none':
                a = art.get(v.upper(), {})
                if a.get('shadow', 'no').lower() in ('yes', 'true', '1'):
                    images.add(a.get('image', v).upper())
    return images


def retail_mask(shp, n, cw, ch):
    x, y, w, h, d = shp[n]
    a = np.zeros((ch, cw), bool)
    if d is not None and w:
        a[y:y + h, x:x + w] = np.frombuffer(d, np.uint8).reshape(h, w) > 0
    return a


def top_of_largest(mask):
    lab, count = ndimage.label(mask, structure=np.ones((3, 3)))
    if not count:
        return None
    sizes = ndimage.sum(mask, lab, range(1, count + 1))
    return np.nonzero(lab == int(np.argmax(sizes)) + 1)[0].min()


def clean(frames, shp, cw, ch):
    k = frames[0].shape[1] // cw
    body, rbody = len(frames) // 2, len(shp) // 2
    erased = touched = 0
    for i in range(min(body, rbody)):
        f = frames[body + i]
        s = f[..., 3] > SOLID
        if not s.any():
            continue
        r = retail_mask(shp, rbody + i, cw, ch)
        r_top = top_of_largest(r)
        r_aloft = r_top is not None and r[:r_top].any()
        allowed = np.repeat(np.repeat(ndimage.binary_dilation(r, iterations=GROW), k, 0), k, 1)
        allowed = allowed[:s.shape[0], :s.shape[1]]
        lab, count = ndimage.label(s, structure=np.ones((3, 3)))
        sizes = ndimage.sum(s, lab, range(1, count + 1))
        main = int(np.argmax(sizes)) + 1
        main_top = np.nonzero(lab == main)[0].min()
        drop = np.zeros_like(s)
        for c in range(1, count + 1):
            if c == main:
                continue
            piece = lab == c
            stray = (piece & ~allowed).sum() > OUTSIDE * piece.sum()
            aloft = not r_aloft and np.nonzero(piece)[0].max() < main_top
            if stray or aloft:
                drop |= piece
        if drop.any():
            drop = ndimage.binary_dilation(drop, iterations=k) & (f[..., 3] > 0) & ~s | drop
            f = f.copy()
            f[drop] = 0
            frames[body + i] = f
            erased += int(drop.sum())
            touched += 1
    return erased, touched, body


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('dirs', nargs='+')
    ap.add_argument('--keep', required=True)
    ap.add_argument('--dry-run', action='store_true')
    ap.add_argument('--only', default='')
    a = ap.parse_args()
    art = read_ini(os.path.join(a.dirs[0], 'artmd.ini'))
    images = shadowed_anim_images(art)
    only = {n.strip().upper() for n in a.only.split(',') if n.strip()}
    retail = {}
    for p in sorted(glob.glob(os.path.join(RETAIL, '*', '*.shp'))):
        retail.setdefault(os.path.basename(p)[:-4].upper(), p)
    for d in a.dirs:
        keep_dir = os.path.join(a.keep, os.path.basename(os.path.abspath(d)))
        for img in sorted(images):
            for t in sorted(set('AGTUDLN' + img[1])):
                name = img[0] + t + img[2:]
                if only and name not in only:
                    continue
                path = os.path.join(d, name + '.png')
                if not os.path.exists(path):
                    continue
                shp_path = (retail.get(name) or retail.get(name[0] + 'G' + name[2:])
                            or retail.get(img))
                if not shp_path:
                    print(f'{d}/{name}: no retail SHP, skipped')
                    continue
                kept = os.path.join(keep_dir, name + '.png')
                frames = read_apng(kept if os.path.exists(kept) else path)
                (cw, ch), shp = decode_shp(open(shp_path, 'rb').read())
                erased, touched, body = clean(frames, shp, cw, ch)
                print(f'{os.path.basename(os.path.abspath(d))}/{name}: {erased} px in '
                      f'{touched} of {body} shadow frames', flush=True)
                if a.dry_run or not erased:
                    continue
                os.makedirs(keep_dir, exist_ok=True)
                if not os.path.exists(kept):
                    shutil.copy2(path, kept)
                save_apng(frames, path)


if __name__ == '__main__':
    main()
