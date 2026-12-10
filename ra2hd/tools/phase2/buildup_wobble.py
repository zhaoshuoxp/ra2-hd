#!/usr/bin/env python3
"""Phase 2: how far each frame of an HD picture sways against its last frame.

A buildup grows in place: its footing (the lowest rows of each frame's
silhouette) should not move. Each frame's footing silhouette is registered
against the last frame's within +-R picture pixels (whole-pixel search, then
a parabola). Prints the frames whose footing moves, and a summary line.

Usage: buildup_wobble.py PICTURE.png [...] [--rows N] [--min PX]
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
from apng_frames import read_apng  # noqa: E402


def shift(a, b, r):
    score = np.full((2 * r + 1, 2 * r + 1), -1.0)
    for dy in range(-r, r + 1):
        for dx in range(-r, r + 1):
            score[dy + r, dx + r] = (np.roll(np.roll(a, dy, 0), dx, 1) * b).sum()
    iy, ix = np.unravel_index(score.argmax(), score.shape)

    def refine(m, lo, c, hi):
        d = lo - 2 * c + hi
        return m if d == 0 else m + 0.5 * (lo - hi) / d
    fy = refine(iy, score[iy - 1, ix], score[iy, ix], score[iy + 1, ix]) if 0 < iy < 2 * r else iy
    fx = refine(ix, score[iy, ix - 1], score[iy, ix], score[iy, ix + 1]) if 0 < ix < 2 * r else ix
    return fy - r, fx - r


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('pictures', nargs='+')
    ap.add_argument('--rows', type=float, default=0.25, help='footing share of the canvas height')
    ap.add_argument('--radius', type=int, default=8)
    ap.add_argument('--verbose', action='store_true')
    a = ap.parse_args()
    for path in a.pictures:
        frames = read_apng(path)
        # Buildups: the first half of the frames (the second half is damaged or shadow).
        h = frames[0].shape[0]
        alphas = [f[..., 3].astype(float) / 255 for f in frames]
        last = None
        n = len(alphas)
        # Use the last non-empty frame of the first half as the reference.
        half = n // 2 if n > 1 else 1
        for i in range(half - 1, -1, -1):
            if alphas[i].sum() > 0:
                last = i
                break
        if last is None:
            continue
        ref = alphas[last]
        rows = np.nonzero(ref.sum(axis=1))[0]
        lo = rows.max() - int(h * a.rows)
        foot = np.zeros_like(ref)
        foot[lo:] = 1
        out = []
        for i in range(half):
            if alphas[i][lo:].sum() < 0.2 * ref[lo:].sum():
                continue
            dy, dx = shift(alphas[i] * foot, ref * foot, a.radius)
            out.append((i, dx, dy))
            if a.verbose:
                print(f'  frame {i:2d}: footing at ({dx:+5.2f}, {dy:+5.2f}) px against frame {last}')
        if not out:
            continue
        r = np.array(out)[:, 1:]
        step = np.abs(np.diff(r, axis=0)).max() if len(r) > 1 else 0
        print(f'{os.path.basename(path)}: frames {half}, footing spread x {np.ptp(r[:, 0]):.2f} '
              f'y {np.ptp(r[:, 1]):.2f}, largest step {step:.2f} px')


if __name__ == '__main__':
    main()
