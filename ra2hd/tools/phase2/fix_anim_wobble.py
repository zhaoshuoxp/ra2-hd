#!/usr/bin/env python3
"""Phase 2: hold HD building animations still in place.

    python3 fix_anim_wobble.py --keep DIR [--dry-run] [--min 0.05]
        [--retail SHP PAL] [--one-state] PICTURE.png [...]

A building animation (ActiveAnim, IdleAnim, ...) is drawn over its building
and redraws the parts of it that do not move. Several RA2 HD animations were
rendered with the whole picture a fraction of a pixel off from one frame to
the next (GAPOWR_A: x 0, +0.2, +0.25, 0, +0.2, +0.25, +0.05, +0.05 picture
px, a three-frame sawtooth), so the still tanks, their edges and the
building under them shimmer while the animation loops.

Each state (normal and damaged half of the body frames) is measured on its
own: every frame is registered against the state's first frame by upsampled
cross-correlation, of the alpha and of the alpha-weighted luminance, and the
two are averaged. The state's median offset is where the picture belongs;
a frame off it by at least `--min` px (0.05) is moved back onto it: its body
frame, its shadow frame (frame + body count) and both frames of the
picture's `.mask.png`, resampled by a cubic spline on premultiplied colour.
A state whose silhouette changes too much from frame to frame (alpha
overlap under `OVERLAP`) is a moving thing, not a still building, and is
left alone.

With `--retail` (the animation's retail SHP and a unit palette), the parts
that retail keeps still are then held still too: RA2 HD re-rendered every
frame whole, and the still parts come out a little different each time
(GAPOWR_A: the tank caps change shape in frames 6-7, the tank shading
flickers 5-17 grey levels from frame to frame where retail changes 0-7).
A retail pixel whose 3x3 mean luminance stays within `STILL` grey levels
over the state's frames is still; it fades to moving by `MOVING`. Each HD
frame takes its state's per-pixel median (premultiplied colour, alpha, and
the mask's channels alike) by that weight, scaled up and softened by a
one-pixel blur so the held parts meet the moving ones without a seam.

`--one-state` takes all body frames as one state, for an animation with no
damaged half: the White House fountain (C?WSH18A, ten frames of one loop),
whose basin rim RA2 HD rendered rounder and paler in frames 4-5, so the
basin jumped as the water played.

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
from convert_pictures import decode_shp  # noqa: E402
from fix_buildup_wobble import moved  # noqa: E402
from frame_drift import xcorr  # noqa: E402

OVERLAP = 0.9
STILL = 6.0
MOVING = 12.0


ONE_STATE = False


def states(count):
    """The frame ranges of the normal and damaged halves (shadows excluded)."""
    body = count // 2
    if body >= 4 and not ONE_STATE:
        return [(0, body // 2), (body // 2, body)], body
    if body >= 2:
        return [(0, body)], body
    return [], body


def offset(ref, frame):
    """(dy, dx) of `frame` against `ref`, alpha and luminance averaged."""
    ra = ref[..., 3].astype(float) / 255
    fa = frame[..., 3].astype(float) / 255
    rl = ref[..., :3].astype(float).mean(2) * ra
    fl = frame[..., :3].astype(float).mean(2) * fa
    return (np.array(xcorr(ra, fa)) + np.array(xcorr(rl, fl))) / 2


def overlap(a, b):
    a = a[..., 3] > 127
    b = b[..., 3] > 127
    return (a & b).sum() / max(1, (a | b).sum())


def corrections(frames, least):
    """{body frame: (dy, dx)} that puts each frame on its state's median."""
    spans, body = states(len(frames))
    out = {}
    for lo, hi in spans:
        if hi - lo < 2 or frames[lo][..., 3].max() == 0:
            continue
        if min(overlap(frames[lo], frames[n]) for n in range(lo, hi)) < OVERLAP:
            continue
        offs = np.array([offset(frames[lo], frames[n]) for n in range(lo, hi)])
        home = np.median(offs, axis=0)
        for n, o in zip(range(lo, hi), offs):
            d = home - o
            if np.abs(d).max() >= least:
                out[n] = (float(d[0]), float(d[1]))
    return out, body


def still_weights(shp, pal, spans, size):
    """{state span: weight in picture pixels, 1 where retail holds still}."""
    (cw, ch), shp_frames = decode_shp(open(shp, 'rb').read())
    colours = np.frombuffer(open(pal, 'rb').read()[:768], np.uint8).reshape(256, 3)
    lum = colours.astype(float).mean(1) * 255 / 63
    k = size[1] // cw

    def frame(n):
        x, y, w, h, d = shp_frames[n]
        a = np.zeros((ch, cw), int)
        if d is not None and w:
            a[y:y + h, x:x + w] = np.frombuffer(d, np.uint8).reshape(h, w)
        return a

    out = {}
    for lo, hi in spans:
        if hi > len(shp_frames):
            continue
        ind = np.array([frame(n) for n in range(lo, hi)])
        lums = np.array([ndimage.uniform_filter(lum[i] * (i > 0), 3) for i in ind])
        spread = lums.max(0) - lums.min(0)
        w = np.clip((MOVING - spread) / (MOVING - STILL), 0, 1) * (ind > 0).all(0)
        w = ndimage.gaussian_filter(np.repeat(np.repeat(w, k, 0), k, 1), 1.0)
        out[(lo, hi)] = w[:size[0], :size[1]]
    return out


def steadied(frames, lo, hi, w, mask=False):
    """Frames lo..hi with the parts weighted by `w` set to their median."""
    if mask:
        f = np.array([m[..., :3] for m in frames[lo:hi]]).astype(float)
    else:
        f = np.array(frames[lo:hi]).astype(float)
    if not mask:
        f[..., :3] *= f[..., 3:] / 255
    med = np.median(f, axis=0)
    f = f * (1 - w[None, ..., None]) + med[None] * w[None, ..., None]
    if not mask:
        a = f[..., 3:] / 255
        f[..., :3] = np.where(a > 1e-3, f[..., :3] / np.maximum(a, 1e-3), 0)
    f = np.clip(np.rint(f), 0, 255).astype(np.uint8)
    if not mask:
        f[f[..., 3] == 0] = 0
    return list(f)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('pictures', nargs='+')
    ap.add_argument('--keep', required=True)
    ap.add_argument('--min', type=float, default=0.05)
    ap.add_argument('--retail', nargs=2, metavar=('SHP', 'PAL'))
    ap.add_argument('--dry-run', action='store_true')
    ap.add_argument('--one-state', action='store_true')
    a = ap.parse_args()
    global ONE_STATE
    ONE_STATE = a.one_state
    for path in a.pictures:
        keep_dir = os.path.join(a.keep, os.path.basename(os.path.dirname(os.path.abspath(path))))
        kept = os.path.join(keep_dir, os.path.basename(path))
        source = kept if os.path.exists(kept) else path
        frames = read_apng(source)
        fixes, body = corrections(frames, a.min)
        if fixes:
            # A second look on the moved frames takes up what the first
            # registration, on frames still off, left over.
            trial = [moved(f, *fixes[n]) if n in fixes else f for n, f in enumerate(frames)]
            more, _ = corrections(trial, a.min / 2)
            for n, (dy, dx) in more.items():
                y, x = fixes.get(n, (0.0, 0.0))
                fixes[n] = (y + dy, x + dx)
        name = os.path.basename(path)
        spans = states(len(frames))[0]
        weights = still_weights(a.retail[0], a.retail[1], spans, frames[0].shape) if a.retail else {}
        if not fixes and not weights:
            print(f'{name}: still')
            continue
        if fixes:
            worst = max(max(abs(dy), abs(dx)) for dy, dx in fixes.values())
            print(f'{name}: {len(fixes)} of {body} frames moved back, largest {worst:.2f} px')
        for (lo, hi), w in weights.items():
            print(f'{name}: frames {lo}-{hi - 1} hold {int((w > 0.5).sum())} still px')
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
            for n in (i, i + body):
                if n < len(frames):
                    frames[n] = moved(frames[n], dy, dx)
                if masks is not None and n < len(masks):
                    masks[n] = moved(masks[n], dy, dx, mask=True)
        for (lo, hi), w in weights.items():
            frames[lo:hi] = steadied(frames, lo, hi, w)
            if masks is not None and hi <= len(masks):
                masks[lo:hi] = steadied(masks, lo, hi, w, mask=True)
        save_apng(frames, path)
        if masks is not None:
            save_apng(masks, mask_path)


if __name__ == '__main__':
    main()
