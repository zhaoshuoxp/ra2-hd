#!/usr/bin/env python3
"""Phase 4 (topic 49): match an HD voxel picture's colours to the retail voxel.

Some RA2 HD voxel pictures were painted in a different finish from the unit
they replace: the Gattling Tank's body `YTNK` is off-white where the retail
voxel is dark olive camouflage. This tool maps the picture's own (non-owner)
pixels through per-channel histogram matching onto the colours of the retail
voxel's render, so the picture keeps its HD detail and takes the retail tone.

The reference is `asset render <name>.vxl` (the 8 compass facings with the
retail palette and lighting); its owner-colour band is left out of the
reference by hue (the render paints it red). Owner pixels of the picture
(nonzero `.mask.png`) keep their colours: the engine recolours them anyway.
`--strength` blends the matched colours with the originals (1 = fully
matched).

Usage: match_voxel_tone.py --picture <pack>/voxels/<hash>.png
       --reference DIR_OF_RENDER_PNGS [--strength 1.0] [--out PATH]
"""
import argparse
import glob
import os
import sys

import numpy as np
from PIL import Image

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)),
                                '..', 'phase1'))
from apng_frames import read_apng, save_apng  # noqa: E402


def reference_pixels(folder):
    """Opaque, non-owner pixels of the retail render's facing PNGs."""
    out = []
    for path in sorted(glob.glob(os.path.join(folder, '*.png'))):
        if path.endswith('.sheet.png'):
            continue
        a = np.asarray(Image.open(path).convert('RGBA')).astype(np.int32)
        opaque = a[..., 3] > 0
        r, g, b = a[..., 0], a[..., 1], a[..., 2]
        owner = (r > 50) & (r > 2 * g) & (r > 2 * b)
        # The render's opaque chrome: the grey checkerboard, the cyan
        # bounds and the yellow centre cross.
        chrome = (((r == g) & (g == b) & ((r == 32) | (r == 20)))
                  | ((r == 0) & (g == 200) & (b == 255))
                  | ((r > 200) & (g > 200) & (b < 60)))
        out.append(a[opaque & ~owner & ~chrome][:, :3])
    pixels = np.concatenate(out)
    if len(pixels) < 100:
        sys.exit('too few reference pixels in %s' % folder)
    return pixels


def channel_maps(source, target):
    """Per-channel 256-entry lookup tables matching `source`'s histogram to
    `target`'s."""
    maps = []
    for c in range(3):
        s = np.bincount(source[:, c], minlength=256).cumsum().astype(float)
        t = np.bincount(target[:, c], minlength=256).cumsum().astype(float)
        s /= s[-1]
        t /= t[-1]
        maps.append(np.interp(s, t, np.arange(256)))
    return maps


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--picture', required=True)
    ap.add_argument('--reference', required=True)
    ap.add_argument('--strength', type=float, default=1.0)
    ap.add_argument('--out')
    args = ap.parse_args()

    mask_path = args.picture[:-len('.png')] + '.mask.png'
    frames = read_apng(args.picture)
    masks = read_apng(mask_path) if os.path.exists(mask_path) else None

    def own(i):
        opaque = frames[i][..., 3] > 0
        if masks is None:
            return opaque
        return opaque & (masks[i][..., :3].max(axis=2) == 0)

    source = np.concatenate([frames[i][own(i)][:, :3] for i in range(len(frames))])
    maps = channel_maps(source.astype(np.int64),
                        reference_pixels(args.reference).astype(np.int64))

    out = []
    for i, f in enumerate(frames):
        f = f.copy()
        sel = own(i)
        rgb = f[sel][:, :3].astype(float)
        matched = np.stack([maps[c][f[sel][:, c]] for c in range(3)], axis=1)
        mixed = rgb + (matched - rgb) * args.strength
        f[sel, :3] = np.clip(np.rint(mixed), 0, 255).astype(np.uint8)
        out.append(f)

    path = args.out or args.picture
    save_apng(out, path, mask=False)
    before = source.mean(axis=0).round(1)
    after = np.concatenate([out[i][own(i)][:, :3] for i in range(len(out))]).mean(axis=0).round(1)
    print('%s: %d frames, own pixels mean %s -> %s' % (path, len(out), before, after))


if __name__ == '__main__':
    main()
