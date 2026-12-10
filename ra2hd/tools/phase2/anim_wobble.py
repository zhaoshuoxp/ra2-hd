#!/usr/bin/env python3
"""Phase 2: sub-pixel wobble of HD building animations.

A building animation (ActiveAnim, IdleAnim, ...) redraws parts of the
building that stay still in the retail art. Where the retail frames of one
state (normal or damaged half) do not change, the HD frames should not
either; a shift there is the HD render wobbling. Each HD frame is registered
against the first frame of its state over the pixels that retail keeps still
(and opaque in both), by upsampled cross-correlation in picture pixels.

Usage: anim_wobble.py SHP PAL PICTURE.png [--verbose]
Prints the largest wobble per state; with --verbose each frame's shift.
"""
import os as _os, sys as _sys
_sys.path.insert(0, _os.path.join(_os.path.dirname(_os.path.abspath(__file__)), '..'))
import ra2hd_paths as P  # noqa: E402  paths from ra2hd/config.toml
import argparse
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'phase1'))
sys.path.insert(0, HERE)
from apng_frames import read_apng  # noqa: E402
from convert_pictures import decode_shp  # noqa: E402
from frame_drift import xcorr  # noqa: E402


def retail_indices(frames, n, cw, ch):
    x, y, w, h, d = frames[n]
    a = np.zeros((ch, cw), np.int16) - 1
    if d is not None and w:
        ind = np.frombuffer(d, np.uint8).reshape(h, w)
        a[y:y + h, x:x + w] = np.where(ind != 0, ind, -1)
    return a


def states(count):
    """The frame ranges of the normal and damaged halves (shadows excluded)."""
    body = count // 2
    if body >= 2:
        return [(0, body // 2), (body // 2, body)] if body >= 4 else [(0, body)]
    return []


def wobble(shp, pal, picture, verbose=False):
    (cw, ch), frames = decode_shp(open(shp, 'rb').read())
    pics = read_apng(picture)
    k = pics[0].shape[1] // cw
    out = []
    for lo, hi in states(min(len(frames), len(pics))):
        if hi - lo < 2:
            continue
        ind = np.array([retail_indices(frames, n, cw, ch) for n in range(lo, hi)])
        still = (ind >= 0).all(axis=0) & (ind == ind[0]).all(axis=0)
        if still.sum() < 40:
            continue
        mask = np.repeat(np.repeat(still, k, 0), k, 1)
        ref = pics[lo]
        g0 = ref[..., :3].astype(float).mean(2) * (ref[..., 3] / 255)
        shifts = []
        for n in range(lo, hi):
            p = pics[n]
            g = p[..., :3].astype(float).mean(2) * (p[..., 3] / 255)
            m = mask & (ref[..., 3] > 200) & (p[..., 3] > 200)
            dy, dx = xcorr(g0 * m, g * m)
            shifts.append((n, dx, dy))
            if verbose:
                print(f'  frame {n:2d}: ({dx:+5.2f}, {dy:+5.2f}) px')
        s = np.array(shifts)[:, 1:]
        out.append((lo, hi, float(np.abs(s).max()), int(still.sum())))
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('shp')
    ap.add_argument('pal')
    ap.add_argument('picture')
    ap.add_argument('--verbose', action='store_true')
    a = ap.parse_args()
    for lo, hi, worst, still in wobble(a.shp, a.pal, a.picture, a.verbose):
        print(f'{os.path.basename(a.picture)} frames {lo}-{hi - 1}: largest wobble {worst:.2f} px '
              f'over {still} still retail px')


if __name__ == '__main__':
    main()
