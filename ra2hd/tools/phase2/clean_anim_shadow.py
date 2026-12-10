#!/usr/bin/env python3
"""Phase 2: drop stray specks from HD animation shadows.

    python3 clean_anim_shadow.py --keep DIR --retail SHP [--dry-run]
        [--small FRACTION] PICTURE.png

The RA2 HD psychic sensor and psychic tower animations (NAPSIS_A, YAPSYT_A
and their G variants) cast, besides the arms' shadow on the ground, small
detached blots above and behind the tower that jump to a new place every
frame: shadow the renderer threw from parts high up the mast onto nothing.
Retail has none of them.

Each shadow frame (the second half of the frames) is split into connected
pieces of solid shadow (alpha above `SOLID`). A piece that falls mostly (more than `OUTSIDE`) outside the retail
shadow frame of the same index, scaled up and grown by `GROW` retail
pixels, is erased, with the faint edge around it; so is a small piece (under
`SMALL` of the largest) that lies wholly above the largest piece, the ground
shadow: retail has a few one-pixel blots up there that the HD render made
into dots several pixels wide. The arms' shadow, which retail casts too,
stays. `--small 1` drops every piece above the ground shadow, whatever its
size: the Yuri Grinder's grinding animation (YAGRND_B) throws debris whose
one-pixel retail shadows the HD render made into blots as large as a
cameo, half on the retail specks.

The originals are first kept in `--keep` (outside the mod) and are always
the source, so the tool can be run again.
"""
import os as _os, sys as _sys
_sys.path.insert(0, _os.path.join(_os.path.dirname(_os.path.abspath(__file__)), '..'))
import ra2hd_paths as P  # noqa: E402  paths from ra2hd/config.toml
import argparse
import os
import shutil
import sys

import numpy as np
from scipy import ndimage

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'phase1'))
from apng_frames import read_apng, save_apng  # noqa: E402
from convert_pictures import decode_shp  # noqa: E402

OUTSIDE = 0.8
GROW = 2
SOLID = 64
SMALL = 0.05


def retail_shadow(frames, n, cw, ch, k):
    x, y, w, h, d = frames[n]
    a = np.zeros((ch, cw), bool)
    if d is not None and w:
        a[y:y + h, x:x + w] = np.frombuffer(d, np.uint8).reshape(h, w) > 0
    a = ndimage.binary_dilation(a, iterations=GROW)
    return np.repeat(np.repeat(a, k, 0), k, 1)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('picture')
    ap.add_argument('--keep', required=True)
    ap.add_argument('--retail', required=True)
    ap.add_argument('--dry-run', action='store_true')
    ap.add_argument('--small', type=float, default=SMALL)
    a = ap.parse_args()
    path = a.picture
    keep_dir = os.path.join(a.keep, os.path.basename(os.path.dirname(os.path.abspath(path))))
    kept = os.path.join(keep_dir, os.path.basename(path))
    frames = read_apng(kept if os.path.exists(kept) else path)
    (cw, ch), shp = decode_shp(open(a.retail, 'rb').read())
    k = frames[0].shape[1] // cw
    body, rbody = len(frames) // 2, len(shp) // 2
    erased, touched = 0, 0
    for i in range(min(body, rbody)):
        f = frames[body + i]
        faint = f[..., 3] > 0
        # Pieces are found on the solid shadow: faint edge pixels would
        # join a speck to its neighbours at 4x.
        s = f[..., 3] > SOLID
        if not s.any():
            continue
        allowed = retail_shadow(shp, rbody + i, cw, ch, k)[:s.shape[0], :s.shape[1]]
        lab, count = ndimage.label(s, structure=np.ones((3, 3)))
        sizes = ndimage.sum(s, lab, range(1, count + 1))
        main_top = np.nonzero(lab == int(np.argmax(sizes)) + 1)[0].min()
        drop = np.zeros_like(s)
        for c in range(1, count + 1):
            piece = lab == c
            stray = (piece & ~allowed).sum() > OUTSIDE * piece.sum()
            aloft = np.nonzero(piece)[0].max() < main_top and sizes[c - 1] < a.small * sizes.max()
            if stray or aloft:
                drop |= piece
        drop = ndimage.binary_dilation(drop, iterations=k) & faint & ~s | drop
        if drop.any():
            erased += int(drop.sum())
            touched += 1
            f = f.copy()
            f[drop] = 0
            frames[body + i] = f
    name = os.path.basename(path)
    print(f'{name}: {erased} stray shadow px erased in {touched} of {body} shadow frames')
    if a.dry_run or not erased:
        return
    os.makedirs(keep_dir, exist_ok=True)
    if not os.path.exists(kept):
        shutil.copy2(path, kept)
    save_apng(frames, path)


if __name__ == '__main__':
    main()
