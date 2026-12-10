#!/usr/bin/env python3
"""Hide the joints between HD high-bridge deck pieces (phase 1).

    python3 fix_bridge_seams.py <BRIDGE.tem.png> --keep DIR [--out PATH] [--bodies 18] [--white-dashes]

A high bridge draws one deck piece per cell (`BRIDGE`, state frames 0-8 on
one axis and 9-17 on the other, `CellClass::DrawOverlay_Body`). The retail
pieces abut along their long edges pixel for pixel, and their colours run on
across the joint, so the deck reads as one surface. The RA2 HD pictures keep
the silhouettes but not the continuity: each piece has a dark band of uneven
width along both long edges, and its lane lines drift by 1 to 3.5 pixels
across the piece, so every joint shows a dark line and a kink in the yellow
lines. This tool repaints each body frame, keeping its alpha:

1. Joint bands: the pixels within `BAND` steps (along the travel axis) of a
   long edge take the deck's colour `BAND` steps further in: asphalt copies
   that texture (asphalt, concrete, walls, and marks onto marks). Where a
   lane mark (yellow, or bright against the deck around it) would be copied
   onto deck or deck onto a mark, the pixel keeps its texture and takes the
   band's mean colour difference at its step instead, so dashes keep their
   length.
2. Lane lines: each yellow line is fitted (perpendicular position against
   position along the travel axis) and the deck is shifted along the joint
   edges, nearest pixel, so every line runs straight along the axis at the
   mean position of that line over all frames of the axis. Any two pieces
   then meet with their lines in line. The shift fades out over the
   sidewalks.

With `--white-dashes` (snow, where snow covers the yellow lines) the white
dash lines are fitted too and straightened the same way: the two lines
`LANE_GAP` apart across the axis that frame a centre line, each frame's
fit at the median of all frames' (a snow deck's dashes drift up to 4
pixels across a piece and step back at the next, a saw tooth along the
deck). Without it the output is as before.

The travel axis of a piece is the step to the next cell along the bridge:
(2, 1) on the canvas for frames 0-8, (-2, 1) for frames 9-17, at any scale.
Frames past `--bodies` (the shadow halves) are left as they are. When the
output replaces the input, the input is first kept in `--keep` (outside the
mod: every picture in a mod folder is loaded and packed) and is the source of
every later run, so the tool can run again after it changes. Run it after
`convert_pictures.py`, on the 2x and the 4x picture.
"""
import argparse
import os
import shutil
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from apng_frames import read_apng, save_apng  # noqa: E402

# Joint band in steps along the travel axis at 2x (one step crosses about
# 1.8 pixels of the long edge); scaled with the picture.
BAND = 3
# Half width, in steps along the joint, of the window the brightness
# difference is measured over, at 2x.
WINDOW = 6
# Sidewalk fade of the lane shift, in pixels past the outermost line, at 2x.
FADE = 20
# Across the axis between the deck's two white dash lines, at 2x.
LANE_GAP = 66


def shifted(a, dx, dy, fill=0):
    """`a` moved by (dx, dy): out[y, x] = a[y - dy, x - dx]."""
    out = np.full_like(a, fill)
    h, w = a.shape[:2]
    if abs(dx) >= w or abs(dy) >= h:
        return out
    ys, yd = slice(max(0, dy), h + min(0, dy)), slice(max(0, -dy), h + min(0, -dy))
    xs, xd = slice(max(0, dx), w + min(0, dx)), slice(max(0, -dx), w + min(0, -dx))
    out[ys, xs] = a[yd, xd]
    return out


def axes(u):
    un = np.array(u, float) / np.hypot(*u)
    return un, np.array([-un[1], un[0]])


def yellow_lines(f, u, scale):
    """Fitted yellow lines: (slope, intercept, mid position, pixels), the
    perpendicular position as a linear function of the position along `u`."""
    rgb = f[..., :3].astype(float)
    r, g, b = rgb[..., 0], rgb[..., 1], rgb[..., 2]
    yellow = (f[..., 3] >= 128) & (r > 150) & (g > 110) & (b < 90) & (r - b > 90)
    ys, xs = np.nonzero(yellow)
    if len(xs) < 40 * scale:
        return []
    un, nn = axes(u)
    along, perp = xs * un[0] + ys * un[1], xs * nn[0] + ys * nn[1]
    order = np.argsort(perp)
    groups, cur = [], [order[0]]
    for i in order[1:]:
        # A double line's two stripes stay one line.
        if perp[i] - perp[cur[-1]] > 6 * scale:
            groups.append(cur)
            cur = [i]
        else:
            cur.append(i)
    groups.append(cur)
    lines = []
    for gp in groups:
        a, p = along[gp], perp[gp]
        if len(gp) < 80 * scale or a.max() - a.min() < 30 * scale:
            continue
        k, c = np.polyfit(a, p, 1)
        mid = (a.min() + a.max()) / 2
        at_mid = c + k * mid
        # A steeper fit is a broken line, not a drift: keep its mid point.
        k = float(np.clip(k, -0.08, 0.08))
        lines.append((k, at_mid - k * mid, at_mid, len(gp)))
    return lines


def dash_lines(f, u, scale):
    """Fitted bright lines, as `yellow_lines` has them: thin bright marks
    with darker deck on both sides across the axis, grouped across the
    axis (dash lines, and railings and curbs: `dash_targets` tells)."""
    m = f[..., 3] >= 128
    rgb = f[..., :3].astype(float)
    lum, sat = rgb.mean(-1), rgb.max(-1) - rgb.min(-1)
    h, w = m.shape
    un, nn = axes(u)
    yy, xx = np.mgrid[0:h, 0:w]
    thin = m & (lum > 140) & (sat < 40)
    for side in (1, -1):
        px = np.rint(xx + side * 5 * scale * nn[0]).astype(int).clip(0, w - 1)
        py = np.rint(yy + side * 5 * scale * nn[1]).astype(int).clip(0, h - 1)
        thin &= m[py, px] & (lum[py, px] < lum - 30)
    ys, xs = np.nonzero(thin)
    if len(xs) < 30 * scale:
        return []
    along, perp = xs * un[0] + ys * un[1], xs * nn[0] + ys * nn[1]
    lo = np.floor(perp.min())
    hist = np.bincount(np.floor(perp - lo).astype(int))
    reach = 2 * scale
    lines = []
    for i in range(len(hist)):
        if hist[i] < 15 * scale or hist[i] < hist[max(0, i - reach):i + reach + 1].max():
            continue
        sel = np.abs(perp - (lo + i + 0.5)) < 4 * scale
        a, p = along[sel], perp[sel]
        if len(a) < 30 * scale or a.max() - a.min() < 30 * scale:
            continue
        k, c = np.polyfit(a, p, 1)
        mid = (a.min() + a.max()) / 2
        at_mid = c + k * mid
        k = float(np.clip(k, -0.08, 0.08))
        lines.append((k, at_mid - k * mid, at_mid, len(a)))
    return lines


def dash_targets(fits, scale):
    """The dash lines' places across the axis: of the bright lines most
    frames have (each at the median of its fitted middles), the two
    `LANE_GAP` apart, and the centre line between them if it shows."""
    mids = sorted(m for fit in fits for _k, _c, m, _n in fit)
    groups = []
    for m in mids:
        if groups and m - groups[-1][-1] < 6 * scale:
            groups[-1].append(m)
        else:
            groups.append([m])
    common = [float(np.median(g)) for g in groups if len(g) >= 0.5 * len(fits)]
    # (A railing can stand a lane's width from a dash line too: the pair
    # with a centre line between them, nearest the usual layout.)
    pairs = []
    for a in common:
        for b in common:
            gap_off = abs(b - a - LANE_GAP * scale)
            if gap_off >= 4 * scale:
                continue
            centre = min(common, key=lambda c: abs(c - (a + b) / 2))
            centre_off = abs(centre - (a + b) / 2)
            has_centre = centre_off < 4 * scale
            pairs.append((not has_centre, gap_off + (centre_off if has_centre else 0),
                          [a, b] + ([centre] if has_centre else [])))
    if not pairs:
        return []
    return sorted(min(pairs, key=lambda p: p[:2])[2])


def line_targets(frames, u, scale):
    """Each lane line's mean mid position over `frames`, from a frame with
    the usual number of lines (a broken frame can miss one)."""
    fits = [yellow_lines(f, u, scale) for f in frames]
    counts = [len(fit) for fit in fits]
    usual = max(set(counts), key=counts.count)
    ref = next(fit for fit in fits if len(fit) == usual)
    targets = []
    for _k, _c, mid, _n in ref:
        mids = [m for fit in fits for _k2, _c2, m, _n2 in fit if abs(m - mid) < 6 * scale]
        targets.append(float(np.mean(mids)))
    return sorted(targets), fits


def straighten(f, u, fit, targets, scale):
    """Shift the deck across the axis so each fitted line runs at its target."""
    pairs = []
    for k, c, mid, _n in fit:
        near = [t for t in targets if abs(t - mid) < 6 * scale]
        if near:
            pairs.append((near[0], k, c))
    if not pairs:
        return f
    pairs.sort()
    m = f[..., 3] >= 128
    h, w = m.shape
    un, nn = axes(u)
    yy, xx = np.mgrid[0:h, 0:w].astype(float)
    along, perp = xx * un[0] + yy * un[1], xx * nn[0] + yy * nn[1]
    # Offset (source minus destination, across the axis) at each line.
    offs = np.stack([(c + k * along) - t for t, k, c in pairs])
    ts = np.array([t for t, _k, _c in pairs])
    if len(ts) == 1:
        off = offs[0]
    else:
        idx = np.clip(np.searchsorted(ts, perp) - 1, 0, len(ts) - 2)
        t0, t1 = ts[idx], ts[idx + 1]
        o0 = np.take_along_axis(offs, idx[None], 0)[0]
        o1 = np.take_along_axis(offs, (idx + 1)[None], 0)[0]
        s = np.clip((perp - t0) / (t1 - t0), 0, 1)
        off = o0 + (o1 - o0) * s
    past = np.maximum(ts[0] - perp, perp - ts[-1]).clip(0)
    off = off * np.clip(1 - past / (FADE * scale), 0, 1)
    # Move along the joint edges, never across them: the long edges run
    # along v = (u.x, -u.y), so a shift along v keeps the joint bands where
    # they are and changes the lines' cross-axis position by v.nn per pixel.
    v = np.array([u[0], -u[1]], float) / np.hypot(*u)
    along_v = off / float(v @ nn)
    sx = np.rint(xx + along_v * v[0]).astype(int)
    sy = np.rint(yy + along_v * v[1]).astype(int)
    ok = m & (sx >= 0) & (sx < w) & (sy >= 0) & (sy < h)
    ok[ok] = m[sy[ok], sx[ok]]
    out = f.copy()
    out[ok, :3] = f[sy[ok], sx[ok], :3]
    return out


def mend_joints(f, u, scale):
    """Repaint the bands along both long edges from further in."""
    band, window = BAND * scale, WINDOW * scale
    m = f[..., 3] >= 128
    ux, uy = u
    vx, vy = ux, -uy  # along the joint
    # Steps to the edge facing the previous piece (lead) and the next (trail).
    lead = np.zeros(m.shape, int)
    trail = np.zeros(m.shape, int)
    for j in range(band, 0, -1):
        lead[m & ~shifted(m, j * ux, j * uy)] = j
        trail[m & ~shifted(m, -j * ux, -j * uy)] = j
    rgb = f[..., :3].astype(float)
    lum = rgb.mean(-1)
    # Lane marks: yellow, or much brighter than the deck around them along
    # the joint (white dashes on asphalt; concrete is bright all round).
    lum_sum = np.zeros(m.shape)
    lum_cnt = np.zeros(m.shape)
    for s in range(-window, window + 1):
        lum_sum += shifted(lum * m, s * vx, s * vy)
        lum_cnt += shifted(m.astype(float), s * vx, s * vy)
    around = lum_sum / np.maximum(lum_cnt, 1)
    yellow = (rgb[..., 0] - rgb[..., 2] > 60) & (rgb[..., 0] > 120)
    marking = m & (yellow | (lum - around > 40))
    out = rgb.copy()
    for steps, sign in ((np.where(trail > 0, 0, lead), 1), (np.where(lead > 0, 0, trail), -1)):
        dx, dy = -sign * band * ux, -sign * band * uy
        src_ok = shifted(m, dx, dy, False) & (steps > 0)
        src_rgb = shifted(rgb, dx, dy)
        src_mark = shifted(marking, dx, dy, False)
        # Same kind on both ends (deck on deck, mark on mark): copy. A mark
        # against deck would grow or cut the mark: there the pixel keeps its
        # texture and takes the band's mean colour difference at its step.
        copy = src_ok & (marking == src_mark)
        out[copy] = src_rgb[copy]
        for j in range(1, band + 1):
            at = steps == j
            sample = copy & at & ~marking
            if not sample.any():
                continue
            diff = (src_rgb[sample] - rgb[sample]).mean(0)
            lift = src_ok & at & ~copy
            out[lift] = rgb[lift] + diff
    res = f.copy()
    res[..., :3] = np.clip(np.rint(out), 0, 255).astype(np.uint8)
    return res


def fix(frames, bodies, white_dashes=False):
    h = frames[0].shape[0]
    # 180-pixel canvas at 2x is 360: the scale of the joint constants.
    scale = max(1, round(h / 360))
    half = bodies // 2
    out = list(frames)
    for group, u in ((range(0, half), (2, 1)), (range(half, bodies), (-2, 1))):
        group = list(group)
        mended = [mend_joints(frames[n], u, scale) for n in group]
        targets, fits = line_targets(mended, u, scale)
        if white_dashes:
            # Snow covers the yellow lines; the white dashes show, and
            # drift across a piece as the yellow lines do elsewhere.
            dashes = [dash_lines(f, u, scale) for f in mended]
            dash_t = [t for t in dash_targets(dashes, scale) if all(abs(t - y) > 6 * scale for y in targets)]
            # (Per frame and line the fit with the most pixels: a dash line
            # can come out as two stripes.)
            fits = [fit + [max(near, key=lambda d: d[3]) for t in dash_t
                           for near in [[d for d in more if abs(d[2] - t) < 6 * scale]] if near]
                    for fit, more in zip(fits, dashes)]
            targets = sorted(targets + dash_t)
            print(f'frames {group[0]}-{group[-1]}: dash lines at', [round(t, 1) for t in dash_t],
                  'fitted', [len([d for d in fit if any(abs(d[2] - t) < 6 * scale for t in dash_t)])
                             for fit in fits])
        for n, f, fit in zip(group, mended, fits):
            out[n] = straighten(f, u, fit, targets, scale)
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('picture')
    ap.add_argument('--out')
    ap.add_argument('--bodies', type=int, default=18)
    ap.add_argument('--keep', help='folder for the original when replacing it')
    ap.add_argument('--white-dashes', action='store_true',
                    help='also straighten the white dash lines (snow, where the yellow lines are covered)')
    args = ap.parse_args()
    frames = read_apng(args.picture)
    out_path = args.out or args.picture
    if out_path == args.picture:
        if not args.keep:
            sys.exit('--keep DIR is needed to replace the picture')
        os.makedirs(args.keep, exist_ok=True)
        keep = os.path.join(args.keep, os.path.basename(args.picture))
        if not os.path.exists(keep):
            shutil.copy2(args.picture, keep)
        frames = read_apng(keep)
    fixed = fix(frames, args.bodies, args.white_dashes)
    for a, b in zip(frames, fixed):
        assert (a[..., 3] == b[..., 3]).all()
    save_apng(fixed, out_path)
    print(f'{out_path}: {args.bodies} deck frames mended, {len(frames)} frames')


if __name__ == '__main__':
    main()
