#!/usr/bin/env python3
"""Phase 2: hold HD buildup frames still on their footing.

    python3 fix_buildup_wobble.py --keep DIR [--dry-run] PICTURE.png [...]

A buildup (`Buildup=`, the `...MK` pictures) grows a building in place: its
footing, the lowest rows of the silhouette, stays where the finished
building stands. Several RA2 HD buildups were rendered with the model a
little off between stages, so the footing steps sideways by about a picture
pixel from one stage to the next and back (GACNSTMK: -0.56 px for frames
8-20, +0.76 px for 21-24, 0 from 25), and the whole picture jerks while the
building goes up.

Each body frame's footing silhouette (the lowest quarter of the last body
frame's silhouette) is registered against the last body frame's, whole
pixels within `--radius` and then a parabola through the best score. A
frame whose footing is mostly drawn (at least `COVERAGE` of the last
frame's) and whose shift is found inside the search window is moved by
the shift found when it is at least `MIN_SHIFT` px: its body frame, the shadow
frame of the same stage (frame + body count) and both frames of the
picture's `.mask.png`, resampled by a cubic spline on premultiplied colour.
The earliest stages, with only part of the footing drawn, are left as they
are.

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
sys.path.insert(0, HERE)
from apng_frames import read_apng, save_apng  # noqa: E402
from buildup_wobble import shift as footing_shift  # noqa: E402

COVERAGE = 0.6
MIN_SHIFT = 0.25
FOOTING = 0.25


def moved(frame, dy, dx, mask=False):
    """`frame` moved by (dy, dx) picture pixels."""
    f = frame.astype(float)
    if mask:
        rgb = np.stack([ndimage.shift(f[..., c], (dy, dx), order=3, mode='constant')
                        for c in range(3)], axis=-1)
        return np.clip(np.rint(rgb), 0, 255).astype(np.uint8)
    a = f[..., 3:] / 255
    pre = np.concatenate([f[..., :3] * a, a], axis=-1)
    out = np.stack([ndimage.shift(pre[..., c], (dy, dx), order=3, mode='constant')
                    for c in range(4)], axis=-1)
    alpha = np.clip(out[..., 3], 0, 1)
    rgb = np.where(alpha[..., None] > 1e-3, out[..., :3] / np.maximum(alpha[..., None], 1e-3), 0)
    rgba = np.dstack([np.clip(rgb, 0, 255), alpha * 255])
    rgba = np.rint(rgba).astype(np.uint8)
    rgba[rgba[..., 3] == 0] = 0
    return rgba


def corrections(frames, radius):
    """{body frame: (dy, dx)} that puts each frame's footing on the last's."""
    body = len(frames) // 2 if len(frames) > 1 else 1
    alphas = [f[..., 3].astype(float) / 255 for f in frames[:body]]
    last = next((i for i in range(body - 1, -1, -1) if alphas[i].sum() > 0), None)
    if last is None:
        return {}, body
    ref = alphas[last]
    rows = np.nonzero(ref.sum(axis=1))[0]
    foot = np.zeros_like(ref)
    foot[rows.max() - int(ref.shape[0] * FOOTING):] = 1
    want = (ref * foot).sum()
    out = {}
    for i in range(body):
        if i == last or (alphas[i] * foot).sum() < COVERAGE * want:
            continue
        dy, dx = footing_shift(alphas[i] * foot, ref * foot, radius)
        if max(abs(dy), abs(dx)) >= radius - 1:
            continue  # not found inside the window: a stage still going up
        if max(abs(dy), abs(dx)) >= MIN_SHIFT:
            out[i] = (float(dy), float(dx))
    return out, body


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('pictures', nargs='+')
    ap.add_argument('--keep', required=True)
    ap.add_argument('--radius', type=int, default=0,
                    help='search window in picture px (default: 4 per 2x of scale)')
    ap.add_argument('--dry-run', action='store_true')
    a = ap.parse_args()
    for path in a.pictures:
        keep_dir = os.path.join(a.keep, os.path.basename(os.path.dirname(os.path.abspath(path))))
        kept = os.path.join(keep_dir, os.path.basename(path))
        source = kept if os.path.exists(kept) else path
        frames = read_apng(source)
        radius = a.radius or max(4, frames[0].shape[0] // 55)
        fixes, body = corrections(frames, radius)
        name = os.path.basename(path)
        if not fixes:
            print(f'{name}: still')
            continue
        worst = max(max(abs(dy), abs(dx)) for dy, dx in fixes.values())
        print(f'{name}: {len(fixes)} of {body} stages moved back, largest {worst:.2f} px')
        if a.dry_run:
            continue
        mask_path = path[:-4] + '.mask.png'
        mask_kept = os.path.join(keep_dir, os.path.basename(mask_path))
        os.makedirs(keep_dir, exist_ok=True)
        if not os.path.exists(kept):
            shutil.copy2(path, kept)
        if os.path.exists(mask_path) and not os.path.exists(mask_kept):
            shutil.copy2(mask_path, mask_kept)
        masks = read_apng(mask_kept) if os.path.exists(mask_kept) else None
        for i, (dy, dx) in fixes.items():
            # The shift found moves frame i's footing onto the last frame's.
            for n in (i, i + body):
                if n < len(frames):
                    frames[n] = moved(frames[n], dy, dx)
                if masks is not None and n < len(masks):
                    masks[n] = moved(masks[n], dy, dx, mask=True)
        save_apng(frames, path)
        if masks is not None:
            save_apng(masks, mask_path)


if __name__ == '__main__':
    main()
