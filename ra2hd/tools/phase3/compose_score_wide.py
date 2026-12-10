#!/usr/bin/env python3
"""Phase-3 W2.3: the campaign score page's widescreen pictures.

VERA draws `<mod>/widescreen/MenuBackground-CampaignScore<Side>.png` in
place of the score page's SCRBK on a wide page ([VERA] WideMainMenu=yes),
as tall as SCRBK and centred on it. This widens the Electron app's score
backdrops (public/res/presentation/campaign-backdrop-*-score-*.png) as
the app does (src/gui/campaign/CampaignBackdrop.tsx): the picture keeps
its middle 1:1 without the 12 px silver frame, and only the empty outer
rays reach further. Where the app stretches a 16 px edge strip, which
streaks across a wide window, each outer pixel here takes the colour
where its ray from the art's centre leaves the picture, so the rays run
on. The top and bottom frame bands take the next rows in.

Usage: compose_score_wide.py <backdrop.png> <out.png> [width]
"""
import sys

import numpy as np
from PIL import Image

INSET = 12
# Keep this far inside the picture's edge when sampling a ray.
MARGIN = 3


def main():
    source = Image.open(sys.argv[1]).convert('RGB')
    width = int(sys.argv[3]) if len(sys.argv) > 3 else 1364
    w, h = source.size
    inner = source.crop((INSET, INSET, w - INSET, h - INSET))
    iw, ih = inner.size
    # The middle at full height: the inner picture, its frame rows filled
    # from the rows just inside.
    middle = Image.new('RGB', (iw, h))
    middle.paste(inner, (0, INSET))
    middle.paste(inner.crop((0, 0, iw, 1)).resize((iw, INSET)), (0, 0))
    middle.paste(inner.crop((0, ih - 1, iw, ih)).resize((iw, INSET)), (0, h - INSET))
    left = (width - iw) // 2
    src = np.asarray(middle).astype(np.float32)
    ys, xs = np.mgrid[0:h, 0:width].astype(np.float32)
    cx, cy = left + iw / 2, h / 2
    dx, dy = xs - cx, ys - cy
    half_w = iw / 2 - MARGIN
    # How far along its ray each pixel's colour is taken: the picture's
    # own pixels stay, the outer ones come in to the edge.
    scale = np.minimum(1.0, half_w / np.maximum(np.abs(dx), 1e-3))
    sx = np.clip(cx + dx * scale - left, 0, iw - 1).astype(np.int32)
    sy = np.clip(cy + dy * scale, 0, h - 1).astype(np.int32)
    picture = Image.fromarray(src[sy, sx].astype(np.uint8))
    picture.save(sys.argv[2])
    print(f'{sys.argv[2]}: {width}x{h}')


if __name__ == '__main__':
    main()
