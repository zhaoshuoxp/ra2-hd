#!/usr/bin/env python3
"""Phase 4 (topic 49): recolour the HD picture of one SHP into a sibling SHP.

RA2 HD has no picture of the Navy SEAL `SEAL`, only of its arctic variant
`SEALA` (white snow suit). Both retail SHPs have the same 1238 frames and
outlines and differ in colours, so the arctic picture becomes a SEAL picture
by adding, at each HD pixel, the retail colour change (SEAL palette colour
minus SEALA palette colour) of the retail pixel under it. The change field
is blurred and filled a little past the retail outline (the HD picture is
anti-aliased past it) and scaled up bilinearly; owner pixels (nonzero mask)
keep their colours. The HD shading and detail stay.

Usage: recolor_shp_picture.py <from.shp> <to.shp> <palette.pal>
       <from picture.png> <from picture.mask.png> <out.png> [<out.mask.png>]
(the SHPs and palette as raw files, e.g. from `asset extract`; run once for
the 2x picture and once for `4x/`).
"""
import sys, os
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'phase1'))
from convert_pictures import decode_shp, load_palette
from apng_frames import read_apng, save_apng
import numpy as np
from PIL import Image

def canvas(fr, size):
    cw, ch = size; out = np.zeros((ch, cw), np.uint8)
    x, y, w, h, px = fr
    if px is not None:
        out[y:y+h, x:x+w] = np.frombuffer(px, np.uint8).reshape(h, w)
    return out

def blur_fill(delta, weight, sigma=0.8, r=2):
    x = np.arange(-r, r + 1); k = np.exp(-x * x / (2 * sigma * sigma)); k /= k.sum()
    def g(a):
        a = np.pad(a, r, mode='constant')
        a = sum(k[i] * a[:, i:i + a.shape[1] - 2 * r] for i in range(2 * r + 1))
        return sum(k[i] * a[i:i + a.shape[0] - 2 * r, :] for i in range(2 * r + 1))
    w = g(weight)
    return np.stack([np.where(w > 1e-3, g(delta[..., c] * weight) / np.maximum(w, 1e-3), 0) for c in range(3)], -1), w

def main(src_shp, dst_shp, pal_path, picture, mask, out, out_mask):
    pal = load_palette(pal_path).astype(np.float32)
    size, fa = decode_shp(open(src_shp, 'rb').read())
    _, fs = decode_shp(open(dst_shp, 'rb').read())
    frames = read_apng(picture); masks = read_apng(mask)
    H, W = frames[0].shape[:2]; k = W // size[0]
    res = []
    for i, f in enumerate(frames):
        a = canvas(fa[i], size); s = canvas(fs[i], size)
        both = (a > 0) & (s > 0)
        delta = np.where(both[..., None], pal[s] - pal[a], 0)
        d, w = blur_fill(delta, both.astype(np.float32))
        d2, w2 = blur_fill(delta, both.astype(np.float32), sigma=2.0, r=5)
        d = np.where((w > 0.25)[..., None], d, d2)
        dimg = np.stack([np.asarray(Image.fromarray(d[..., c].astype(np.float32)).resize((W, H), Image.BILINEAR)) for c in range(3)], -1)
        f = f.copy(); m = masks[i][..., :3].max(2) == 0
        sel = (f[..., 3] > 0) & m
        f[sel, :3] = np.clip(f[sel, :3].astype(np.float32) + dimg[sel], 0, 255).astype(np.uint8)
        res.append(f)
    save_apng(res, out, mask=False)
    if out_mask:
        save_apng(masks, out_mask, mask=True)

if __name__ == '__main__':
    if len(sys.argv) not in (7, 8):
        sys.exit(__doc__)
    main(*(sys.argv[1:8] + [''] * (8 - len(sys.argv))))
