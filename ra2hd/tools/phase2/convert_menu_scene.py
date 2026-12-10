#!/usr/bin/env python3
"""Convert RA2 HD's redrawn main-menu radar scene into the RA2HD mod.

RA2 HD (Electron) draws its main menu as a 1672x941 radar picture that
covers the space left of the side panel (`HdMenuScene.tsx`): the plate
darkened by an sRGB linear filter, a lit plate shown through a rotating
sweep, and the logo on top. The VERA20K fork draws the same scene
(`render/hd_menu_scene.rs`) from three pictures per edition, which this
tool bakes so the engine only mixes them:

  <edition>-dark.png  the plate through the darkening filter (RGB)
  <edition>-lit.png   what the sweep reveals (RGB)
  <edition>-logo.png  the logo over everything (RGBA)

Usage: convert_menu_scene.py [--source DIR] [--out DIR]
"""
import os as _os, sys as _sys
_sys.path.insert(0, _os.path.join(_os.path.dirname(_os.path.abspath(__file__)), '..'))
import ra2hd_paths as P  # noqa: E402  paths from ra2hd/config.toml
import argparse
import os

from PIL import Image

W, H = 1672, 941
DEFAULT_SOURCE = os.path.join(P.get('electron'), 'public', 'res', 'presentation')
DEFAULT_OUT = os.path.join(P.get('mod'), 'hd_art', 'ui', 'menu')


def plate(path):
    return Image.open(path).convert('RGB').resize((W, H), Image.LANCZOS)


def darkened(image):
    # HdMenuScene's `menu-dark-base`: feFuncR slope .27 intercept -.025,
    # feFuncG/B slope .2 intercept -.02, in sRGB.
    def channel(slope, intercept):
        return [max(0, min(255, round((slope * v / 255 + intercept) * 255))) for v in range(256)]
    r, g, b = image.split()
    return Image.merge('RGB', (r.point(channel(.27, -.025)), g.point(channel(.2, -.02)),
                               b.point(channel(.2, -.02))))


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--source', default=DEFAULT_SOURCE)
    parser.add_argument('--out', default=DEFAULT_OUT)
    args = parser.parse_args()
    src = lambda name: os.path.join(args.source, name)
    os.makedirs(args.out, exist_ok=True)

    # Red Alert 2: the neutral plate carries the logo; the mask cuts it out.
    neutral = plate(src('menu-radar-neutral-r2.png'))
    lit = plate(src('menu-radar-lit-r2.png'))
    mask = Image.open(src('menu-logo-mask-r2.png')).convert('RGBA').resize((W, H), Image.LANCZOS)
    logo = neutral.convert('RGBA')
    logo.putalpha(mask.getchannel('A'))
    darkened(neutral).save(os.path.join(args.out, 'ra2-dark.png'), optimize=True)
    lit.save(os.path.join(args.out, 'ra2-lit.png'), optimize=True)
    logo.save(os.path.join(args.out, 'ra2-logo.png'), optimize=True)

    # Yuri's Revenge: a clean plate, lit by itself, under its own badge
    # (`MenuEditionLogo.tsx`: 880x293.3 at 396,265).
    clean = plate(src('menu-yuri-radar-clean-r1.png'))
    badge = Image.open(src('menu-yuri-logo-r1-4x.png')).convert('RGBA').resize((880, 293), Image.LANCZOS)
    logo = Image.new('RGBA', (W, H), (0, 0, 0, 0))
    logo.alpha_composite(badge, (396, 265))
    darkened(clean).save(os.path.join(args.out, 'yr-dark.png'), optimize=True)
    clean.save(os.path.join(args.out, 'yr-lit.png'), optimize=True)
    logo.save(os.path.join(args.out, 'yr-logo.png'), optimize=True)
    print('wrote', args.out)


if __name__ == '__main__':
    main()
