#!/usr/bin/env python3
"""Phase 3: hold the White House fountain's basin still.

    python3 steady_fountain.py --keep DIR PICTURE.png [...]

RA2 HD rendered each of the fountain animation's ten frames (C?WSH18A)
anew, basin included: the rim's outline, width, texture and light differ a
little from frame to frame, most in frames 8 and 9, and so do the shadow
frames. Played in a loop the basin seems to wobble in place and size (the
owner saw it flicker, three times). Here every frame takes frame 0's basin,
from the rim's first row down, and keeps only its own water (the basin's
inside, two pixels in from frame 0's water edge) and its own jet (everything
above the rim, and its white column over the back rim and the pedestal).
The pedestal in the middle changes shape too (frames 8 and 9 draw it lower
and stepped), so the pedestal (what is neither water nor white in some frame, in a
box round it) takes frame 0's pixels except the jet's white. Frames 8 and 9 also draw the water lighter and with more contrast,
and their ripples are drawn in another style, so the water jumps going into
frame 8 and back to frame 0: their water is a cross-fade from frame 7's to
frame 0's, and then each frame's water is brought to the frames' median mean
and spread, channel by channel. Every shadow frame takes the first shadow frame. A
`.mask.png` beside the picture gets the same treatment, the water levels
aside. Originals are kept in --keep and are always the source.
"""
import os as _os, sys as _sys
_sys.path.insert(0, _os.path.join(_os.path.dirname(_os.path.abspath(__file__)), '..'))
import ra2hd_paths as P  # noqa: E402  paths from ra2hd/config.toml
import argparse
import os
import shutil
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'phase1'))
from apng_frames import read_apng, save_apng  # noqa: E402

# In 2x picture pixels (the 2x canvas is 180x192): the rim's first row less
# a margin, the jet column's half width over the basin, its last row (the
# pedestal's top), and how far inside frame 0's water edge a frame keeps
# its own water.
RIM_TOP = 126
COLUMN_HALF = 9
COLUMN_BOTTOM = 150
WATER_INSET = 2
# The pedestal's box, in 2x picture pixels: its rows and its half width
# round the jet column's centre.
PEDESTAL_ROWS = (128, 160)
PEDESTAL_HALF = 13
# The colour frames whose water is redrawn as a cross-fade between the
# frames on either side of the run.
REDRAWN_WATER = (8, 9)


def white(a):
    return (a[..., :3].min(axis=2) > 150) & (a[..., 3] > 0)


def water(a, top, inset):
    """Frame `a`'s water, filled row by row between its first and last blue
    pixel and shrunk by `inset` pixels."""
    blue = (a[..., 2].astype(int) > a[..., 0].astype(int) + 30) & (a[..., 3] > 0)
    blue[:top] = False
    filled = np.zeros_like(blue)
    for y in np.nonzero(blue.any(axis=1))[0]:
        xs = np.nonzero(blue[y])[0]
        filled[y, xs.min():xs.max() + 1] = True
    for _ in range(inset):
        shrunk = filled.copy()
        shrunk[1:] &= filled[:-1]
        shrunk[:-1] &= filled[1:]
        shrunk[:, 1:] &= filled[:, :-1]
        shrunk[:, :-1] &= filled[:, 1:]
        filled = shrunk
    return filled


def pedestal(colours, box, grow):
    """The pedestal: inside `box`, every pixel that is neither water nor
    the jet's white in some frame, grown by `grow` pixels, so the water round it stays its own."""
    solid = np.zeros(box.shape, dtype=bool)
    for a in colours:
        blue = (a[..., 2].astype(int) > a[..., 0].astype(int) + 30) & (a[..., 3] > 0)
        solid |= ~blue & ~white(a)
    solid &= box
    for _ in range(grow):
        grown = solid.copy()
        grown[1:] |= solid[:-1]
        grown[:-1] |= solid[1:]
        grown[:, 1:] |= solid[:, :-1]
        grown[:, :-1] |= solid[:, 1:]
        solid = grown & box
    return solid


def keep_own(frames, k, cx):
    """Per colour frame, the pixels that stay its own."""
    top = RIM_TOP * k // 2
    half = COLUMN_HALF * k // 2
    bottom = COLUMN_BOTTOM * k // 2
    inside = water(frames[0], top, WATER_INSET * k // 2)
    box = np.zeros_like(inside)
    box[PEDESTAL_ROWS[0] * k // 2:PEDESTAL_ROWS[1] * k // 2,
        cx - PEDESTAL_HALF * k // 2:cx + PEDESTAL_HALF * k // 2 + 1] = True
    inside &= ~pedestal(frames[:len(frames) // 2], box, k // 2)
    own = []
    for frame in frames[:len(frames) // 2]:
        keep = inside.copy()
        keep[:top] = True
        jet = white(frame)
        jet[:top] = False
        jet[bottom:] = False
        jet[:, :cx - half] = False
        jet[:, cx + half + 1:] = False
        own.append(keep | jet)
    return own, top, inside


def bridge_water(frames, inside):
    """Redraw the water of the REDRAWN_WATER run as a cross-fade from the
    frame before it to the frame after it."""
    colours = len(frames) // 2
    run = list(REDRAWN_WATER)
    before = frames[(run[0] - 1) % colours][inside][:, :3].astype(float)
    after = frames[(run[-1] + 1) % colours][inside][:, :3].astype(float)
    for step, k in enumerate(run, start=1):
        t = step / (len(run) + 1)
        rgb = frames[k][..., :3]
        rgb[inside] = np.clip(np.round(before * (1 - t) + after * t), 0, 255).astype(rgb.dtype)


def level_water(frames, inside):
    """Bring each colour frame's water to the frames' median mean and spread."""
    colours = frames[:len(frames) // 2]
    stats = [(f[inside][:, :3].astype(float).mean(0), f[inside][:, :3].astype(float).std(0))
             for f in colours]
    mean = np.median([m for m, _ in stats], axis=0)
    spread = np.median([d for _, d in stats], axis=0)
    for f, (m, d) in zip(colours, stats):
        px = f[inside][:, :3].astype(float)
        px = (px - m) / np.maximum(d, 1) * spread + mean
        rgb = f[..., :3]
        rgb[inside] = np.clip(np.round(px), 0, 255).astype(f.dtype)


def steady(frames, own, top):
    colours = len(frames) // 2
    out = []
    for i, frame in enumerate(frames):
        if i < colours:
            new = frames[0].copy()
            new[own[i]] = frame[own[i]]
        else:
            new = frames[colours].copy()
        out.append(new)
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('pictures', nargs='+')
    ap.add_argument('--keep', required=True)
    a = ap.parse_args()
    for path in a.pictures:
        keep_dir = os.path.join(a.keep, os.path.basename(os.path.dirname(os.path.abspath(path))))
        os.makedirs(keep_dir, exist_ok=True)
        mask = path[:-4] + '.mask.png'
        for p in [path] + ([mask] if os.path.exists(mask) else []):
            kept = os.path.join(keep_dir, os.path.basename(p))
            if not os.path.exists(kept):
                shutil.copy2(p, kept)
        frames = read_apng(os.path.join(keep_dir, os.path.basename(path)))
        k = frames[0].shape[1] * 2 // 180
        # The jet column's centre: the opaque columns' middle on the rim's row.
        row = frames[0][RIM_TOP * k // 2 + 4 * k, :, 3] > 0
        xs = np.nonzero(row)[0]
        cx = int((xs.min() + xs.max()) // 2)
        own, top, inside = keep_own(frames, k, cx)
        out = steady(frames, own, top)
        bridge_water(out, inside)
        level_water(out, inside)
        save_apng(out, path)
        if os.path.exists(mask):
            mframes = read_apng(os.path.join(keep_dir, os.path.basename(mask)))
            save_apng(steady(mframes, own, top), mask)
        print(f'{path}: every frame takes frame 0 basin (k={k}, column x={cx}, '
              f'water {int(own[0][top:].sum())} px)')


if __name__ == '__main__':
    main()
