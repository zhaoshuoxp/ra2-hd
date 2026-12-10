#!/usr/bin/env python3
"""Phase 2: per-frame drift of an HD picture against its retail SHP.

Each picture frame is reduced to the SHP's canvas (box average of its
alpha-weighted luminance) and registered against the retail frame drawn
in the same palette-free way (luminance of the palette colour, transparent
index 0), by upsampled cross-correlation. A frame-to-frame change in the
offset is drift: the animation shakes in place while it plays. Prints each
frame's offset and the spread.

Usage: frame_drift.py SHP PAL PICTURE.png [--frames a-b] [--shadow]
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
from convert_pictures import decode_shp  # noqa: E402


def updft(data, ups, region, off):
    nr, nc = data.shape
    kc = np.exp((-1j * 2 * np.pi / (nc * ups)) * (np.fft.ifftshift(np.arange(nc))[:, None] - nc // 2)
                * (np.arange(region) - off[1])[None, :])
    kr = np.exp((-1j * 2 * np.pi / (nr * ups)) * (np.arange(region)[:, None] - off[0])
                * (np.fft.ifftshift(np.arange(nr))[None, :] - nr // 2))
    return kr @ data @ kc


def xcorr(a, b, ups=20):
    """The shift (dy, dx) that moves a onto b."""
    P = np.fft.fft2(b) * np.conj(np.fft.fft2(a))
    cc = np.fft.ifft2(P)
    y, x = np.unravel_index(np.abs(cc).argmax(), cc.shape)
    s = np.array([y, x], float)
    mid = np.array(cc.shape) // 2
    s[s > mid] -= np.array(cc.shape)[s > mid]
    s = np.round(s * ups) / ups
    reg = int(np.ceil(ups * 1.5))
    off = reg // 2 - s * ups
    cc = updft(np.conj(P), ups, reg, off).conj()
    y, x = np.unravel_index(np.abs(cc).argmax(), cc.shape)
    return s + (np.array([y, x]) - reg // 2) / ups


def ind_canvas(ch, cw, x, y, ind):
    c = np.zeros((ch, cw))
    c[y:y + ind.shape[0], x:x + ind.shape[1]] = ind != 0
    return c


def mask_shift(ret, hd, r=3):
    """The shift (dy, dx) of the HD silhouette against retail, searched
    within +-r px, refined to a tenth by a parabola through the best score."""
    best = None
    score = np.full((2 * r + 1, 2 * r + 1), -1.0)
    for dy in range(-r, r + 1):
        for dx in range(-r, r + 1):
            s = (np.roll(np.roll(ret, dy, 0), dx, 1) * hd).sum()
            score[dy + r, dx + r] = s
    iy, ix = np.unravel_index(score.argmax(), score.shape)

    def refine(m, l, c, rr):
        d = l - 2 * c + rr
        return m if d == 0 else m + 0.5 * (l - rr) / d
    fy = refine(iy, *(score[iy - 1, ix], score[iy, ix], score[iy + 1, ix])) if 0 < iy < 2 * r else iy
    fx = refine(ix, *(score[iy, ix - 1], score[iy, ix], score[iy, ix + 1])) if 0 < ix < 2 * r else ix
    return fy - r, fx - r


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('shp')
    ap.add_argument('pal')
    ap.add_argument('picture')
    ap.add_argument('--frames')
    ap.add_argument('--mask', action='store_true',
                    help='register silhouettes within +-3 px (sparse buildup frames)')
    a = ap.parse_args()
    (cw, ch), frames = decode_shp(open(a.shp, 'rb').read())
    pal = np.frombuffer(open(a.pal, 'rb').read()[:768], np.uint8).reshape(256, 3).astype(float) * 4
    pics = read_apng(a.picture)
    k = pics[0].shape[1] // cw
    lo, hi = 0, len(frames)
    if a.frames:
        lo, hi = (int(v) for v in a.frames.split('-'))
        hi += 1
    rows = []
    for n in range(lo, min(hi, len(frames), len(pics))):
        x, y, w, h, idx = frames[n]
        if idx is None:
            continue
        ret = np.zeros((ch, cw))
        ind = np.frombuffer(idx, np.uint8).reshape(h, w)
        lum = pal[ind].mean(axis=2) * (ind != 0)
        ret[y:y + h, x:x + w] = lum
        p = pics[n].astype(float)
        hd = (p[..., :3].mean(axis=2) * p[..., 3] / 255).reshape(ch, k, cw, k).mean(axis=(1, 3))
        if ret.sum() == 0 or hd.sum() == 0:
            continue
        if a.mask:
            dy, dx = mask_shift(ind_canvas(ch, cw, x, y, ind), p[..., 3].reshape(ch, k, cw, k).mean(axis=(1, 3)) / 255)
        else:
            dy, dx = xcorr(ret, hd)
        rows.append((n, dx, dy))
        print(f'frame {n:3d}: HD against retail ({dx:+5.2f}, {dy:+5.2f}) game px')
    if rows:
        r = np.array(rows)[:, 1:]
        print(f'spread x {np.ptp(r[:, 0]):.2f} y {np.ptp(r[:, 1]):.2f}; '
              f'frame-to-frame max |dx| {np.abs(np.diff(r[:, 0])).max() if len(r) > 1 else 0:.2f} '
              f'|dy| {np.abs(np.diff(r[:, 1])).max() if len(r) > 1 else 0:.2f}')


if __name__ == '__main__':
    main()
