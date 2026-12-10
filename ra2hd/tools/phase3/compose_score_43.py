#!/usr/bin/env python3
"""Phase 3: the 4:3 skirmish score page's HD backdrop.

    python3 compose_score_43.py <hd.png> <normal.rgba> <dim.rgba> <shell dir> [focus]

On a 4:3 page the skirmish score draws the side's retail MP?SCRNL.SHP
(632x568, a 10 px silver frame round the picture), in two copies: the
picture as it is and a dimmed one (about a third as bright). The wide page
already shows RA2 HD's score picture (`widescreen/MenuBackground-Score*.png`,
1672x941, the Electron app's `score-<side>-hd.png` with its YR Soviet
dimming); the Electron app draws that picture with CSS `cover` on every
page. This lays the same picture, `cover`-cropped, inside
each copy's frame at 2x and keeps the retail frame (2x, Lanczos); the dimmed
copy takes the retail copies' brightness ratio channel by channel. Both go
to `<shell dir>/<hash>.png`, the hash being the retail piece's
(`VERA20K_HD_DUMP_SHELL` names the dumps by it), which topic 17's menu hook
packs in place of the 1x piece. The page is nearly square and the pictures
16:9, so `focus` (0-1, default the middle) is where across the picture the
cut is centred, kept inside it: the figure, not the empty middle.
"""
import os
import struct
import sys

import numpy as np
from PIL import Image

SCALE = 2
FRAME = 10


def load_dump(path):
    with open(path, 'rb') as f:
        data = f.read()
    w, h = struct.unpack('<HH', data[:4])
    return np.frombuffer(data[4:], dtype=np.uint8).reshape(h, w, 4)


def cover(picture, width, height, focus=0.5):
    """`picture` scaled to cover width x height, cut about `focus` across
    and its middle down."""
    pw, ph = picture.size
    k = max(width / pw, height / ph)
    scaled = picture.resize((round(pw * k), round(ph * k)), Image.LANCZOS)
    left = min(max(round(scaled.width * focus - width / 2), 0), scaled.width - width)
    top = (scaled.height - height) // 2
    return scaled.crop((left, top, left + width, top + height))


def compose(hd, retail, gain, focus):
    h, w = retail.shape[:2]
    out = Image.fromarray(retail).resize((w * SCALE, h * SCALE), Image.LANCZOS)
    inner = cover(hd, (w - 2 * FRAME) * SCALE, (h - 2 * FRAME) * SCALE, focus)
    rgb = np.asarray(inner).astype(np.float32) * gain
    inner = Image.fromarray(np.clip(np.round(rgb), 0, 255).astype(np.uint8)).convert('RGBA')
    out.paste(inner, (FRAME * SCALE, FRAME * SCALE))
    return out


def main():
    hd_path, normal_path, dim_path, shell = sys.argv[1:5]
    focus = float(sys.argv[5]) if len(sys.argv) > 5 else 0.5
    hd = Image.open(hd_path).convert('RGB')
    normal, dim = load_dump(normal_path), load_dump(dim_path)
    inside = (slice(FRAME, -FRAME), slice(FRAME, -FRAME))
    ratio = (dim[inside][..., :3].reshape(-1, 3).astype(float).mean(0)
             / np.maximum(normal[inside][..., :3].reshape(-1, 3).astype(float).mean(0), 1))
    for path, retail, gain in [(normal_path, normal, np.ones(3)), (dim_path, dim, ratio)]:
        name = os.path.splitext(os.path.basename(path))[0]
        target = os.path.join(shell, f'{name}.png')
        compose(hd, retail, gain, focus).save(target)
        print(f'{target}: gain {np.round(gain, 3).tolist()}')


if __name__ == '__main__':
    main()
