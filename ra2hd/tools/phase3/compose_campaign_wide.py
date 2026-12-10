#!/usr/bin/env python3
"""Phase-3 W2.1: the RA2 campaign page's widescreen picture.

VERA draws `<mod>/widescreen/MenuBackground-Campaign_ra2.png` in place of the
campaign dialog's background on a wide page ([VERA] WideMainMenu=yes), as
tall as the dialog and centred on it. This composes it as the Electron app
paints its selection backdrop (src/gui/campaign/CampaignBackdrop.tsx):
the topography sheet (dimmed to the dialog's level) over the panel inset
by 8 px, then the HD dialog
background on top with its silver border removed and its edges faded
(inset 8, fade 40 px across, 16 px down).

Usage: compose_campaign_wide.py <topography.png> <selection-2x.png> <out.png>
The topography is scaled to the dialog's inner height, so the picture is as
wide as the sheet at that height (1264 logical px, 2528 at 2x).
"""
import sys

from PIL import Image, ImageChops

LOGICAL_W, LOGICAL_H = 632, 568
INSET, FADE_X, FADE_Y = 8, 40, 16
# The HD dialog background is darker than the topography sheet (mean red
# 6.3 vs 9.1, spread 7.5 vs 14.4 on the 2x art); the sheet is dimmed to it
# so the faded seam does not show.
TOPOGRAPHY_GAIN = 0.55


def fade_mask(width, height, sx, sy):
    """Alpha of the centre layer: 0 at the inset border, 1 past the fade."""
    def ramp(size, factor, fade):
        edge, fade = INSET * factor, fade * factor
        out = []
        for i in range(size):
            at = i + 0.5
            d = min(at, size - at)
            out.append(0.0 if d <= edge else min(1.0, (d - edge) / fade))
        return out
    xs = ramp(width, sx, FADE_X)
    ys = ramp(height, sy, FADE_Y)
    mask = Image.new('L', (width, height))
    mask.putdata([int(round(255 * x * y)) for y in ys for x in xs])
    return mask


def main():
    topo_path, center_path, out_path = sys.argv[1:4]
    center = Image.open(center_path).convert('RGBA')
    density = center.height / LOGICAL_H
    assert center.width == round(LOGICAL_W * density), center.size
    topo = Image.open(topo_path).convert('RGB')
    topo = topo.point(lambda v: round(v * TOPOGRAPHY_GAIN)).convert('RGBA')
    inner_h = round((LOGICAL_H - 2 * INSET) * density)
    inner_w = round(topo.width * inner_h / topo.height)
    width, height = inner_w, center.height
    picture = Image.new('RGBA', (width, height), (0, 0, 0, 255))
    picture.paste(topo.resize((inner_w, inner_h), Image.LANCZOS), (0, round(INSET * density)))
    layer = center.copy()
    mask = fade_mask(center.width, center.height, density, density)
    layer.putalpha(ImageChops.multiply(layer.getchannel('A'), mask))
    picture.alpha_composite(layer, ((width - center.width) // 2, 0))
    picture.convert('RGB').save(out_path)
    print(f'{out_path}: {width}x{height} (density {density:g})')


if __name__ == '__main__':
    main()
