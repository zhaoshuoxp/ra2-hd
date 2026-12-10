#!/usr/bin/env python3
"""Phase 2: hold the finished parts of an HD buildup still.

    python3 steady_buildup.py --keep DIR --retail SHP PAL [--dry-run]
        [--whole] [--out DIR] PICTURE.png [...]

A buildup (`Buildup=`, the `...MK` pictures) adds parts stage by stage;
retail draws a part that is done the same in every later stage. RA2 HD
rendered every stage whole, so the parts already standing come out a
little different each time (GDPILEMK, the Allied barracks: where retail
holds still from stage 12 on, the HD shading changes 8-14 grey levels on
average from stage to stage, against 2-4 for most buildups), and the
building shimmers while it goes up.

Working back from the last stage, which leads into the finished building
and is kept as it is, each stage takes the next stage's pixel where retail
draws that pixel the same in both stages (the 3x3 retail neighbourhood
unchanged) and the HD change there is small: under `LOW` grey levels it
is taken whole, fading out by `HIGH`, so a part that HD builds in a
different stage than retail, a large change, still appears when HD has
it. Weights are softened by a `BLUR` px blur so held and moving parts meet
without a seam. Body frames only, with the picture's `.mask.png` body
frames by the same weights; shadow frames are left as they are.

`--whole` holds every retail-still pixel however much HD changes there, and
also takes the next stage's pixel where retail draws something in both
stages but HD leaves the current stage empty and draws the next: RA2 HD
built some parts lower than they will stand and raised them later
(GDPILEMK: the left hall's roof sits at retail y 82 in stages 5-8, where
retail has it at 75 from stage 5 on, then jumps up 8 px in stage 9), so
the halls change height while the barracks goes up. The barracks
buildups (G?PILEMK, 2x and 4x) are made with it. Growing the held area out
to the parts' rims was tried and dropped: it pulled later parts (crane
arms, smoke, trim) into earlier stages. `--out` writes the result to a
folder instead of over the picture, for a look first.

The originals are first kept in `--keep` (outside the mod: every picture in
a mod folder is loaded and packed) and are always the source, so the tool
can be run again.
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

LOW = 24.0
HIGH = 48.0
BLUR = 1.5
FILL = False


def retail_frames(shp):
    (cw, ch), frames = decode_shp(open(shp, 'rb').read())

    def frame(n):
        x, y, w, h, d = frames[n]
        a = np.zeros((ch, cw), int)
        if d is not None and w:
            a[y:y + h, x:x + w] = np.frombuffer(d, np.uint8).reshape(h, w)
        return a
    return (cw, ch), [frame(n) for n in range(len(frames))]


def retail_still(a, b):
    """Retail pixels drawn alike, with their 3x3 neighbourhood, in a and b."""
    same = (a == b) & (a > 0)
    return ndimage.binary_erosion(same, np.ones((3, 3)))


def lum(f):
    f = f.astype(float)
    return f[..., :3].mean(2) * f[..., 3] / 255


def premul(f):
    f = f.astype(float)
    f[..., :3] *= f[..., 3:] / 255
    return f


def unpremul(f):
    a = f[..., 3:] / 255
    f[..., :3] = np.where(a > 1e-3, f[..., :3] / np.maximum(a, 1e-3), 0)
    f = np.clip(np.rint(f), 0, 255).astype(np.uint8)
    f[f[..., 3] == 0] = 0
    return f


def steadied(frames, masks, retail, body):
    """The body frames (and mask body frames) held still; (frames, masks, weights)."""
    k = frames[0].shape[1] // retail[0].shape[1]
    size = frames[0].shape[:2]
    out = [premul(f) for f in frames[:body]]
    mout = [m[..., :3].astype(float) for m in masks[:body]] if masks is not None else None
    held = {}
    for n in range(body - 2, -1, -1):
        still = retail_still(retail[n], retail[n + 1]).astype(float)
        still = np.repeat(np.repeat(still, k, 0), k, 1)[:size[0], :size[1]]
        cur, nxt = out[n], out[n + 1]
        change = ndimage.gaussian_filter(np.abs(lum(unpremul(cur.copy())) - lum(unpremul(nxt.copy()))), BLUR)
        small = np.clip((HIGH - change) / (HIGH - LOW), 0, 1)
        hold = still * small
        if FILL:
            # Where retail draws something in both stages but HD leaves the
            # current stage empty and draws the next, HD has built that part
            # lower or smaller than it will stand: the next stage's pixel.
            both = ((retail[n] > 0) & (retail[n + 1] > 0)).astype(float)
            both = np.repeat(np.repeat(both, k, 0), k, 1)[:size[0], :size[1]]
            fill = both * (cur[..., 3] < 128) * (nxt[..., 3] >= 128)
            hold = np.maximum(hold, fill)
        w = ndimage.gaussian_filter(hold, BLUR)
        out[n] = cur * (1 - w[..., None]) + nxt * w[..., None]
        if mout is not None:
            mout[n] = mout[n] * (1 - w[..., None]) + mout[n + 1] * w[..., None]
        held[n] = w
    frames = [unpremul(f) for f in out] + list(frames[body:])
    if mout is not None:
        mb = []
        for n, m in enumerate(mout):
            src = masks[n].copy()
            src[..., :3] = np.clip(np.rint(m), 0, 255).astype(np.uint8)
            mb.append(src)
        masks = mb + list(masks[body:])
    return frames, masks, held


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('pictures', nargs='+')
    ap.add_argument('--keep', required=True)
    ap.add_argument('--retail', nargs=2, metavar=('SHP', 'PAL'), required=True)
    ap.add_argument('--dry-run', action='store_true')
    ap.add_argument('--whole', action='store_true',
                    help='hold every retail-still pixel, however much HD changes there, '
                    'and fill what HD leaves empty where retail draws')
    ap.add_argument('--out', help='write into this folder instead of over PICTURE')
    a = ap.parse_args()
    global LOW, HIGH, FILL
    if a.whole:
        LOW, HIGH, FILL = 1e9, 2e9, True
    _, retail = retail_frames(a.retail[0])
    for path in a.pictures:
        keep_dir = os.path.join(a.keep, os.path.basename(os.path.dirname(os.path.abspath(path))))
        kept = os.path.join(keep_dir, os.path.basename(path))
        mask_path = path[:-4] + '.mask.png'
        mask_kept = os.path.join(keep_dir, os.path.basename(mask_path))
        frames = read_apng(kept if os.path.exists(kept) else path)
        mask_src = mask_kept if os.path.exists(mask_kept) else mask_path
        masks = read_apng(mask_src) if os.path.exists(mask_src) else None
        body = len(frames) // 2
        if len(retail) // 2 != body:
            print(f'{os.path.basename(path)}: {body} stages, retail {len(retail) // 2}; skipped')
            continue
        new, new_masks, held = steadied(frames, masks, retail[:body], body)
        px = sum(int((w > 0.5).sum()) for w in held.values())
        print(f'{os.path.basename(path)}: {px} px held over {len(held)} stages')
        if a.dry_run:
            continue
        os.makedirs(keep_dir, exist_ok=True)
        if not os.path.exists(kept):
            shutil.copy2(path, kept)
        if masks is not None and not os.path.exists(mask_kept):
            shutil.copy2(mask_path, mask_kept)
        dest = os.path.join(a.out, os.path.basename(path)) if a.out else path
        save_apng(new, dest)
        if new_masks is not None:
            save_apng(new_masks, dest[:-4] + '.mask.png')


if __name__ == '__main__':
    main()
