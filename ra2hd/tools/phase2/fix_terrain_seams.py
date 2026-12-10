#!/usr/bin/env python3
"""Phase 2, W3.2: fix terrain seams the seam audit found, in the HD tile art.

The HD terrain pictures live in the art pack as `terrain/<hash>.png`, one
per retail sub-tile (the hash is VERA's name for the retail tile's pixels;
a theater's terrain dump maps retail pixels to it). Every fix keeps the
picture it replaces in `--keep` the first time, and starts from that kept
original on later runs, so a run can be repeated.

Fixes:

  variant MEMBER=SOURCE ...
      The HD picture of a tile variant RA2 HD drew unlike its siblings
      (new urban `clerx01`/`clerx01a`: flat pale grey where retail and the
      other variants have textured pavement, so each such cell shows as a
      pale diamond) is replaced by a sibling's, mirrored left to right so
      the two do not repeat side by side, its colour moved by the ratio of
      the two retail tiles' mean colours.

  ground GROUND MEMBER ...
      The plain ground on other tiles (urban and desert cliffs: the sand
      at a cliff's foot and on top) is drawn with its own ripples and
      brightness, so each tile's diamond shows where it meets the plain
      tiles beside it. The ground there (pixels of the base diamond that
      retail paints with the plain tile's colours, in pieces of some size) takes the plain
      tile's HD texture at the same place in the diamond, so it runs on
      across the edge into a plain neighbour (the few pixels of rim along
      the diamond's edge next to it too: HD drew them darker, and retail
      in other colours); the tile's own light and
      shade (its shadow at the rock's foot) are kept inside, faded out
      toward the diamond's edges, and the change is feathered into the
      rest of the tile. With --own-texture the tile keeps its texture and
      only its light is moved toward the plain tile's near the edges (snow
      cliffs: the same snow a little lighter, where a new texture would
      smooth the snow in the rock); --reach N keeps the change to N pixels
      in from the diamond's edge.

  kerb MEMBER ...
      Kerbs RA2 HD drew with a dark outline on the diamond's edge
      (temperate paved roads: a dark line along the kerb where it meets
      the sand, grass or pavement beside it; retail's kerb is light right
      up to the edge). Edge pixels in front of a light grey kerb, darker
      than it, where retail is light too, take the kerb's colour from just
      behind them.

  band MEMBER:SUB:EDGES ...
      A band along given edges (NW, NE, SW, SE; SUB a sub-tile or `*`)
      RA2 HD drew darker or lighter than retail (new urban pave shore: a
      dark groove and a light line on the pavement side) has its lightness
      follow retail's, ring by ring in from the edge, smoothed along it;
      the texture is kept.

  wall MEMBER ...
      Wall faces RA2 HD drew darker in their first or last few columns
      (urban stone walls such as `cliff15`: a dark column at the wall's
      end, so where two pieces meet a dark post shows at every cell;
      retail's face is even there). The member is drawn whole from its
      HD pictures; in each run of wall-face columns (stone-dark pixels),
      an end column darker than the face just inside it is lifted to it,
      unless retail draws that column dark too (timber frames' beams).

  rim MEMBER ...
      A dark rim RA2 HD drew along the base diamond's edges (desert cliffs
      such as `cliff02`: three pixels darker than the sand just inside
      along the edge where the cliff's foot meets plain sand, a dark line
      where retail has none). On each edge, ring by ring in from it and
      smoothed along it, a ring darker than retail's contrast with the
      sand just inside says it should be is lifted toward it, never above
      that sand (retail's rim is a little lighter than its sand, but HD's
      lifted that far shows as a light line). The lift is added to the
      three channels alike, so the sand keeps its colour; nothing is
      darkened. Works on any sub-tile with a base diamond, tall cliff faces
      too.

Every fix but wall and rim reads the kept originals, so a run repeated with other
settings starts again from RA2 HD's pictures (kerb puts back the ones it no
longer changes). Wall and rim work on the pictures as the earlier fixes left them
(urban cliffs take the ground fix first, desert cliffs the ground fix
before the rim fix); `seam_fixes.sh` puts every kept
original back before it runs the fixes in order.

Usage: fix_terrain_seams.py --theater THEATER [--pack DIR] [--keep DIR]
       [--reach N] [--own-texture]
       variant MEMBER=SOURCE ... | ground GROUND MEMBER ... | kerb MEMBER ...
       | band MEMBER:SUB:EDGES ... | wall MEMBER ... | rim MEMBER ...
"""
import os as _os, sys as _sys
_sys.path.insert(0, _os.path.join(_os.path.dirname(_os.path.abspath(__file__)), '..'))
import ra2hd_paths as P  # noqa: E402  paths from ra2hd/config.toml
import argparse
import glob
import os
import shutil
import struct
import sys

import numpy as np
from PIL import Image
from scipy.ndimage import binary_closing, binary_dilation, binary_opening, distance_transform_edt, gaussian_filter, gaussian_filter1d
from scipy.ndimage import label as ndimage_label

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = P.get('work')  # the work tree (was the tools' parent)
sys.path.insert(0, os.path.join(HERE, '..', 'phase1'))
from convert_pictures import Retail  # noqa: E402
from convert_terrain import ISO_PALETTE, decode_tmp  # noqa: E402

DUMPS = {'TEMPERATE': 'phase1/work/terrain-dump'}
# Ground: the least piece size, HD pixels.
GROUND_PIECE = 150
# Shade kept from the tile's own ground: Gaussian sigma, and how far in from
# the diamond's edge it is faded in (HD pixels).
SHADE_SIGMA, SHADE_FROM, SHADE_OVER = 6, 3, 14
# Feather from the ground into the rest of the tile, HD pixels.
FEATHER = 5
# The rim along the diamond's edge (HD pixels in) taken into the ground
# next to it: retail paints it in other colours, and the HD tiles have a
# dark rim there that shows as a line against the plain tile.
GROUND_RIM = 4
# With --reach, the ground fix fades out over this many HD pixels before it.
REACH_FADE = 8
# Kerbs: the edge band redrawn (HD pixels in from the diamond's edge), the
# kerb behind it (that many pixels on, light and grey; retail light there
# too), how much darker the band must be, and the least pixels worth a change.
KERB_EDGE, KERB_WIDTH = 3, 5
KERB_LIGHT, KERB_GREY, KERB_DARK = 150, 40, 0.9
KERB_LEAST = 20
# The least connected piece of kerb edge redrawn, HD pixels.
KERB_RUN = 12
# Edge bands: how far in from the diamond's edge the lightness follows
# retail's (HD pixels, the last two faded), the smoothing along the edge
# (Gaussian sigma, HD pixels), and the gain's limits.
BAND, BAND_ALONG, BAND_GAIN = 6, 6, (0.6, 1.6)
# Walls: the most lightness of wall-face pixels, the least of them that makes a
# column part of the face, the least run of face columns, the end columns
# looked at and the columns inside them taken as the face (HD pixels), how
# much darker an end column must be, and the most it is lifted.
WALL_LUM = 140
WALL_LEAST, WALL_RUN = 40, 24
WALL_END, WALL_REF = 5, 8
WALL_DARK, WALL_GAIN = 0.95, 1.6


# Rims: the rings looked at (HD pixels in from the diamond's edge), the sand
# just inside them taken as the reference, the smoothing along the edge
# (Gaussian sigma, HD pixels), the most a ring is lifted and the least lift
# worth making (levels), and the least retail lightness at the rim (sand,
# not rock shade).
RIM, RIM_REF, RIM_ALONG, RIM_LIFT, RIM_LEAST, RIM_LIGHT = 4, 3, 6, 60, 3, 110


class Tiles:
    """Retail sub-tiles of a theater and their HD pictures."""

    def __init__(self, args):
        self.retail = Retail(args.asset, args.cache, args.theater)
        raw = open(self.retail.file(ISO_PALETTE[args.theater]), 'rb').read()[:768]
        self.pal = (np.frombuffer(raw, np.uint8).reshape(256, 3).astype(np.uint16) << 2).astype(np.uint8)
        dump = os.path.join(REPO, DUMPS.get(args.theater, f'phase2/work/terrain-dump/{args.theater}'))
        self.dumps = {}
        for path in glob.glob(os.path.join(dump, '*.rgba')):
            data = open(path, 'rb').read()
            w, h = struct.unpack_from('<HH', data, 0)
            rgba = np.frombuffer(data, np.uint8, w * h * 4, 4).reshape(h, w, 4)
            self.dumps[(w, h, (rgba[..., :3] * (rgba[..., 3:4] > 0)).tobytes())] = os.path.basename(path)[:16]
        self.pack, self.keep = args.pack, args.keep
        self.origins = {}

    def subtiles(self, member):
        """[(sub-tile, retail RGB, alpha, HD picture name)] of a TMP member."""
        path = self.retail.file(member)
        if not path:
            sys.exit(f'{member}: not in the retail data')
        out = []
        for n, t in enumerate(decode_tmp(open(path, 'rb').read())[1]):
            if t is None:
                continue
            ind, alpha, (w, h), origin = t
            rgb = (self.pal[ind] * alpha[..., None]).astype(np.uint8)
            name = self.dumps.get((w, h, rgb.tobytes()))
            self.origins[name] = origin
            out.append((n, rgb, alpha, name + '.png' if name else None))
        return out

    def placement(self, member):
        """[(x, y, height)] of a TMP member's sub-tiles in the template (1x
        pixels), in the order `subtiles` gives them."""
        data = open(self.retail.file(member), 'rb').read()
        tw, th = struct.unpack_from('<ii', data, 0)
        out = []
        for i in range(tw * th):
            off = struct.unpack_from('<i', data, 16 + 4 * i)[0]
            if off:
                x, y = struct.unpack_from('<ii', data, off)
                out.append((x, y, data[off + 40]))
        return out

    def indices(self, member):
        """[(retail palette indices, alpha)] of a TMP member's sub-tiles, in
        the order `subtiles` gives them."""
        path = self.retail.file(member)
        return [(t[0], t[1]) for t in decode_tmp(open(path, 'rb').read())[1] if t is not None]

    def original(self, picture):
        """The HD picture as RA2 HD made it (kept on first use)."""
        kept = os.path.join(self.keep, picture)
        if not os.path.exists(kept):
            os.makedirs(self.keep, exist_ok=True)
            shutil.copy2(os.path.join(self.pack, 'terrain', picture), kept)
        return np.asarray(Image.open(kept).convert('RGBA')).copy()

    def current(self, picture):
        """The HD picture as the pack has it now (an earlier fix of this
        run may have changed it); its original is kept first."""
        self.original(picture)
        return np.asarray(Image.open(os.path.join(self.pack, 'terrain', picture)).convert('RGBA')).copy()

    def save(self, picture, rgba):
        Image.fromarray(rgba).save(os.path.join(self.pack, 'terrain', picture))

    def restore(self, picture):
        """Put back the original of a picture an earlier run changed."""
        kept = os.path.join(self.keep, picture)
        if os.path.exists(kept):
            shutil.copy2(kept, os.path.join(self.pack, 'terrain', picture))


def fix_variants(tiles, pairs):
    for pair in pairs:
        member, source = pair.split('=', 1)
        dst, src = tiles.subtiles(member), tiles.subtiles(source)
        if len(dst) != len(src):
            sys.exit(f'{member} and {source} have different sub-tiles')
        for (n, d_rgb, d_alpha, d_pic), (_n, s_rgb, s_alpha, s_pic) in zip(dst, src):
            if not d_pic or not s_pic:
                sys.exit(f'{member} or {source} sub-tile {n}: no HD picture')
            hd = tiles.original(s_pic)[:, ::-1].copy()
            target = tiles.original(d_pic)
            if hd.shape != target.shape or not (hd[..., 3] == target[..., 3]).all():
                sys.exit(f'{source} mirrored does not cover {member} sub-tile {n} the same')
            ratio = d_rgb[d_alpha].mean(0) / np.maximum(s_rgb[s_alpha].mean(0), 1)
            on = hd[..., 3] > 0
            rgb = hd[..., :3].astype(float)
            rgb[on] *= ratio
            hd[..., :3] = np.clip(np.rint(rgb), 0, 255).astype(np.uint8)
            tiles.save(d_pic, hd)
            print(f'{member} sub-tile {n} ({d_pic}): {source} mirrored, colour x {np.round(ratio, 3)}')


def diamond(h, w):
    """Inside of the base diamond (w x h HD pixels) and the distance to its edge."""
    yy, xx = np.mgrid[0:h, 0:w] + 0.5
    edge = np.minimum(h / 2 - np.abs(yy - h / 2) * 1.0 - np.abs(xx - w / 2) * h / w, 1e9)
    # Distance to the nearest edge line, measured perpendicular to it.
    dist = edge * w / np.hypot(w, h)
    return dist > 0, dist


def fix_ground(tiles, plain, members, reach=0, own_texture=False):
    (_n, _rgb, _alpha, p_pic), = tiles.subtiles(plain)
    base = tiles.original(p_pic)
    bh, bw = base.shape[:2]
    inside_d, dist_d = diamond(bh, bw)
    tex = base[..., :3].astype(float)
    # The plain tile's retail colours (palette indices): ground on another
    # tile is where retail paints it with them.
    p_ind = tiles.indices(plain)[0]
    counts = np.bincount(p_ind[0][p_ind[1]], minlength=256)
    order = np.argsort(counts)[::-1]
    cum = np.cumsum(counts[order]) / counts.sum()
    plain_colours = np.zeros(256, bool)
    plain_colours[order[:np.searchsorted(cum, 0.98) + 1]] = True
    for member in members:
        inds = tiles.indices(member)
        for (n, _rgb, _alpha, pic), (ind, ind_alpha) in zip(tiles.subtiles(member), inds):
            if not pic or not os.path.exists(os.path.join(tiles.pack, 'terrain', pic)):
                continue
            img = tiles.original(pic)
            h, w = img.shape[:2]
            ox, oy = (2 * v for v in tiles.origins[pic[:-4]])
            # Picture pixel (x, y) is diamond pixel (x + ox, y + oy).
            yy, xx = np.mgrid[0:h, 0:w]
            dx, dy = xx + ox, yy + oy
            on_d = (dx >= 0) & (dx < bw) & (dy >= 0) & (dy < bh)
            inside = np.zeros((h, w), bool)
            inside[on_d] = inside_d[dy[on_d], dx[on_d]]
            inside &= img[..., 3] > 128
            rgb = img[..., :3].astype(float)
            rt_ground = np.repeat(np.repeat(plain_colours[ind] & ind_alpha, 2, 0), 2, 1)
            if rt_ground.shape != (h, w):
                continue
            ground = binary_opening(inside & rt_ground, iterations=2)
            lab, k = ndimage_label(ground)
            if k:
                sizes = np.bincount(lab.ravel())
                ground = (sizes[lab] >= GROUND_PIECE) & (lab > 0)
            if ground.sum() < GROUND_PIECE:
                continue
            plain_here = np.zeros((h, w, 3))
            plain_here[on_d] = tex[dy[on_d], dx[on_d]]
            edge_dist = np.zeros((h, w))
            edge_dist[on_d] = dist_d[dy[on_d], dx[on_d]]
            on_diamond = np.zeros((h, w), bool)
            on_diamond[on_d] = inside_d[dy[on_d], dx[on_d]]
            rim = on_diamond & (img[..., 3] > 128) & (edge_dist < GROUND_RIM)
            ground |= rim & binary_dilation(ground, iterations=GROUND_RIM + 2)
            inside |= rim
            # The tile's own shade, against the plain tile's, over the ground.
            wgt = gaussian_filter(ground.astype(float), SHADE_SIGMA)
            own = np.stack([gaussian_filter(rgb[..., c] * ground, SHADE_SIGMA) for c in range(3)], -1)
            pln = np.stack([gaussian_filter(plain_here[..., c] * ground, SHADE_SIGMA) for c in range(3)], -1)
            shade = (own - pln) / np.maximum(wgt, 1e-3)[..., None]
            keep_shade = np.clip((edge_dist - SHADE_FROM) / SHADE_OVER, 0, 1)[..., None]
            if own_texture:
                # The tile's own texture, only its light moved toward the
                # plain tile's near the edge.
                new = rgb - shade * (1 - keep_shade)
            else:
                new = plain_here + shade * keep_shade
            # (Feathered from the rest of the tile, not from the diamond's
            # edge: a dark rim on the edge is part of the seam.)
            blend = np.clip(distance_transform_edt(~(inside & ~ground)) / FEATHER, 0, 1)[..., None]
            if reach:
                # Only near the diamond's edge, faded out further in.
                blend = blend * np.clip((reach - edge_dist) / REACH_FADE, 0, 1)[..., None]
            out = rgb * (1 - blend) + new * blend
            img[..., :3] = np.where(ground[..., None], np.clip(np.rint(out), 0, 255), rgb).astype(np.uint8)
            tiles.save(pic, img)
            print(f'{member} sub-tile {n} ({pic}): {ground.sum()} ground pixels take {plain}')


def fix_kerbs(tiles, members):
    h_w = None
    for member in members:
        for n, rt_rgb, rt_alpha, pic in tiles.subtiles(member):
            if not pic or not os.path.exists(os.path.join(tiles.pack, 'terrain', pic)):
                continue
            img = tiles.original(pic)
            h, w = img.shape[:2]
            if tiles.origins[pic[:-4]] != (0, 0) or (h, w) != (60, 120):
                continue
            if h_w != (h, w):
                h_w = (h, w)
                _inside, dist = diamond(h, w)
                yy, xx = np.mgrid[0:h, 0:w] + 0.5
                top, left = yy < h / 2, xx < w / 2
                # Inward unit normal of the nearest edge.
                nx = np.where(left, 1.0, -1.0) / np.sqrt(5)
                ny = np.where(top, 2.0, -2.0) / np.sqrt(5)
            alpha = img[..., 3].astype(float)
            rgb = img[..., :3].astype(float)
            # The pictures keep colour times alpha on the edge's soft pixels.
            straight = rgb * 255 / np.maximum(alpha, 1)[..., None]

            # Retail, at HD size, with its alpha as 0 or 255.
            rt = np.repeat(np.repeat(rt_rgb.astype(float), 2, 0), 2, 1)
            rt_a = np.repeat(np.repeat(rt_alpha, 2, 0), 2, 1) * 255.0

            def sample(d, pixels=None, alphas=None):
                sx = np.clip(np.floor(xx + (d - dist) * nx).astype(int), 0, w - 1)
                sy = np.clip(np.floor(yy + (d - dist) * ny).astype(int), 0, h - 1)
                pixels = straight if pixels is None else pixels
                alphas = alpha if alphas is None else alphas
                return pixels[sy, sx], alphas[sy, sx]

            band = (alpha > 0) & (dist < KERB_EDGE)
            kerb = band.copy()
            for d in range(KERB_EDGE, KERB_EDGE + KERB_WIDTH):
                c, a = sample(d)
                kerb &= (a == 255) & (c.mean(-1) >= KERB_LIGHT) & (np.ptp(c, -1) < KERB_GREY)
            src, _a = sample(KERB_EDGE + 1)
            kerb &= straight.mean(-1) < KERB_DARK * src.mean(-1)
            # Retail has the kerb light right up to the edge there.
            for d in (2, 3):
                c, a = sample(d, rt, rt_a)
                kerb &= (a == 255) & (c.mean(-1) >= KERB_LIGHT)
            lab, k = ndimage_label(kerb, np.ones((3, 3)))
            if k:
                kerb &= np.bincount(lab.ravel())[lab] >= KERB_RUN
            if kerb.sum() < KERB_LEAST:
                tiles.restore(pic)
                continue
            new = np.where(kerb[..., None], src * alpha[..., None] / 255, rgb)
            img[..., :3] = np.clip(np.rint(new), 0, 255).astype(np.uint8)
            tiles.save(pic, img)
            print(f'{member} sub-tile {n} ({pic}): {kerb.sum()} kerb edge pixels')


EDGES = ('NW', 'NE', 'SW', 'SE')


def fix_bands(tiles, items):
    h, w = 60, 120
    _inside, dist = diamond(h, w)
    yy, xx = np.mgrid[0:h, 0:w] + 0.5
    top, left = yy < h / 2, xx < w / 2
    quarter = {'NW': top & left, 'NE': top & ~left, 'SW': ~top & left, 'SE': ~top & ~left}
    # Position along each edge, HD pixels.
    along = {e: np.rint(xx).astype(int) for e in EDGES}
    for item in items:
        member, sub, edges = item.split(':')
        edges = edges.split(',')
        if any(e not in EDGES for e in edges):
            sys.exit(f'{item}: edges are {", ".join(EDGES)}')
        for n, rt_rgb, rt_alpha, pic in tiles.subtiles(member):
            if sub != '*' and n != int(sub):
                continue
            img = tiles.original(pic)
            if img.shape[:2] != (h, w) or tiles.origins[pic[:-4]] != (0, 0):
                sys.exit(f'{member} sub-tile {n}: not a plain diamond')
            on = img[..., 3] > 0
            rgb = img[..., :3].astype(float)
            lum = rgb.mean(-1)
            rt = np.repeat(np.repeat(rt_rgb.astype(float), 2, 0), 2, 1).mean(-1)
            rt_on = np.repeat(np.repeat(rt_alpha, 2, 0), 2, 1)
            gain = np.ones((h, w))
            for e in edges:
                q = quarter[e]
                last = None
                for d in range(BAND - 1, -1, -1):
                    ring = q & (dist >= d - 1) & (dist < d)
                    hd_sum = np.bincount(along[e][ring & on], lum[ring & on], w + 1)
                    hd_n = np.bincount(along[e][ring & on], None, w + 1)
                    rt_sum = np.bincount(along[e][ring & rt_on], rt[ring & rt_on], w + 1)
                    rt_n = np.bincount(along[e][ring & rt_on], None, w + 1)
                    if rt_n.sum() < 10:
                        # Retail does not reach this ring (a south edge's
                        # last): the ring takes the gain of the one inside.
                        g = last
                    else:
                        hd_mean = gaussian_filter1d(hd_sum, BAND_ALONG) / np.maximum(gaussian_filter1d(hd_n, BAND_ALONG), 1e-3)
                        rt_mean = gaussian_filter1d(rt_sum, BAND_ALONG) / np.maximum(gaussian_filter1d(rt_n, BAND_ALONG), 1e-3)
                        g = np.clip(rt_mean / np.maximum(hd_mean, 1), *BAND_GAIN)
                    last = g
                    if g is None:
                        continue
                    fade = np.clip((BAND - d) / 2, 0, 1)
                    gain[ring] = 1 + (g[along[e][ring]] - 1) * fade
            out = np.where(on[..., None], rgb * gain[..., None], rgb)
            img[..., :3] = np.clip(np.rint(out), 0, 255).astype(np.uint8)
            tiles.save(pic, img)
            print(f'{member} sub-tile {n} ({pic}): edges {",".join(edges)} follow retail')


def fix_rims(tiles, members):
    h, w = 60, 120
    yy, xx = np.mgrid[0:h, 0:w] + 0.5
    # Vertical distance below each edge line (HD pixels; an edge's own
    # quarter is where it is the nearest).
    dists = np.stack([yy - (30 - xx / 2), yy - (xx / 2 - 30), (30 + xx / 2) - yy, (90 - xx / 2) - yy])
    nearest, dist = np.argmin(dists, 0), dists.min(0)
    along = np.rint(xx).astype(int)
    for member in members:
        for n, rt_rgb, rt_alpha, pic in tiles.subtiles(member):
            if not pic or not os.path.exists(os.path.join(tiles.pack, 'terrain', pic)):
                continue
            img = tiles.current(pic)
            oy = -2 * tiles.origins[pic[:-4]][1]
            ox = -2 * tiles.origins[pic[:-4]][0]
            if img.shape[0] < oy + h or img.shape[1] < ox + w:
                continue
            part = img[oy:oy + h, ox:ox + w]
            rgb = part[..., :3].astype(float)
            on = (part[..., 3] > 128) & (dist > 0)
            # Edge pixels partly see-through are lifted too, by their ring's
            # lift, though only solid ones are measured.
            drawn = (part[..., 3] > 0) & (dist > 0)
            lum = rgb.mean(-1)
            rt_full = np.repeat(np.repeat(rt_rgb.astype(float), 2, 0), 2, 1)
            rt_on_full = np.repeat(np.repeat(rt_alpha, 2, 0), 2, 1)
            rt = rt_full[oy:oy + h, ox:ox + w].mean(-1)
            rt_on = rt_on_full[oy:oy + h, ox:ox + w] & (dist > 0)

            def ring_mean(values, mask):
                total = np.bincount(along[mask], values[mask], w + 1)
                count = np.bincount(along[mask], None, w + 1).astype(float)
                return (gaussian_filter1d(total, RIM_ALONG) / np.maximum(gaussian_filter1d(count, RIM_ALONG), 1e-3),
                        gaussian_filter1d(count, RIM_ALONG))

            lift = np.zeros((h, w))
            changed = []
            for e, name in enumerate(EDGES):
                q = nearest == e
                ref = q & (dist >= RIM) & (dist < RIM + RIM_REF)
                hd_ref, hd_ref_n = ring_mean(lum, ref & on)
                rt_ref, rt_ref_n = ring_mean(rt, ref & rt_on)
                lifted = 0
                inner = np.zeros(w + 1)
                # From the innermost ring out: where a ring has too few solid
                # pixels to measure (the edge's own, mostly see-through), it
                # takes the lift of the ring inside it.
                for d in range(RIM - 1, -1, -1):
                    ring = q & (dist >= d) & (dist < d + 1)
                    hd_d, hd_n = ring_mean(lum, ring & on)
                    rt_d, rt_n = ring_mean(rt, ring & rt_on)
                    measured = (hd_n > 0.5) & (rt_n > 0.5) & (hd_ref_n > 0.5) & (rt_ref_n > 0.5)
                    want = np.minimum(hd_ref * rt_d / np.maximum(rt_ref, 1), hd_ref)
                    g = np.clip(want - hd_d, 0, RIM_LIFT)
                    g = np.where(measured, np.where(rt_d >= RIM_LIGHT, g, 0), inner)
                    g = np.where(g >= RIM_LEAST, g, 0)
                    inner = g
                    sel = ring & drawn
                    lift[sel] = np.maximum(lift[sel], g[along[sel]])
                    lifted += int((g[along[sel]] > 0).sum())
                if lifted:
                    changed.append(f'{name} {lifted}')
            if not changed:
                continue
            out = np.where(drawn[..., None], rgb + lift[..., None], rgb)
            part[..., :3] = np.clip(np.rint(out), 0, 255).astype(np.uint8)
            img[oy:oy + h, ox:ox + w] = part
            tiles.save(pic, img)
            print(f'{member} sub-tile {n} ({pic}): rim lifted on {", ".join(changed)} pixels')


def fix_walls(tiles, members):
    for member in members:
        parts = []
        retail = {}
        for (n, rgb, alpha, pic), (sx, sy, height) in zip(tiles.subtiles(member), tiles.placement(member)):
            if pic and os.path.exists(os.path.join(tiles.pack, 'terrain', pic)):
                ox, oy = tiles.origins[pic[:-4]]
                parts.append((sx + sy, height, 2 * (sx + ox), 2 * (sy - 15 * height + oy), n, pic))
                retail[pic] = (np.repeat(np.repeat(rgb.astype(float).mean(-1), 2, 0), 2, 1),
                               np.repeat(np.repeat(alpha, 2, 0), 2, 1))
        if not parts:
            continue
        # On the pictures as the ground fix left them (the face is not ground).
        imgs = {pic: tiles.current(pic) for *_, pic in parts}
        x0 = min(p[2] for p in parts)
        y0 = min(p[3] for p in parts)
        W = max(p[2] + imgs[p[5]].shape[1] for p in parts) - x0
        H = max(p[3] + imgs[p[5]].shape[0] for p in parts) - y0
        # The member drawn whole: which picture shows at each pixel.
        owner = np.full((H, W), -1)
        lum = np.zeros((H, W))
        rt_lum = np.zeros((H, W))
        rt_on = np.zeros((H, W), bool)
        for k, (_o, _h, X, Y, _n, pic) in enumerate(sorted(parts)):
            img = imgs[pic]
            h, w = img.shape[:2]
            on = img[..., 3] > 128
            owner[Y - y0:Y - y0 + h, X - x0:X - x0 + w][on] = k
            lum[Y - y0:Y - y0 + h, X - x0:X - x0 + w][on] = img[..., :3].mean(-1)[on]
            r_lum, r_on = retail[pic]
            if r_lum.shape == (h, w):
                rt_lum[Y - y0:Y - y0 + h, X - x0:X - x0 + w][r_on] = r_lum[r_on]
                rt_on[Y - y0:Y - y0 + h, X - x0:X - x0 + w] |= r_on
        order = sorted(parts)
        face = (owner >= 0) & (lum < WALL_LUM)
        # (A column or two where the pictures meet can have fewer face pixels:
        # closed over.)
        cols = binary_closing(np.pad(face.sum(0) >= WALL_LEAST, 2, mode='edge'), np.ones(3, bool))[2:-2]
        col_mean = np.array([lum[face[:, x], x].mean() if face[:, x].any() else 0 for x in range(W)])
        # Retail over the same pixels: an end it draws dark too (timber
        # frames: a beam at each end) is the wall's design.
        rt_face = face & rt_on
        rt_mean = np.array([rt_lum[rt_face[:, x], x].mean() if rt_face[:, x].any() else 0 for x in range(W)])
        gain = np.ones((H, W))
        lifted = []
        x = 0
        while x < W:
            if not cols[x]:
                x += 1
                continue
            end = x
            while end < W and cols[end]:
                end += 1
            if end - x >= WALL_RUN:
                for ends, inner in ((range(x, x + WALL_END), range(x + WALL_END, x + WALL_END + WALL_REF)),
                                    (range(end - 1, end - 1 - WALL_END, -1),
                                     range(end - 1 - WALL_END, end - 1 - WALL_END - WALL_REF, -1))):
                    ref = np.median(col_mean[list(inner)])
                    rt_ref = np.median(rt_mean[list(inner)])
                    for c in ends:
                        if 0 < col_mean[c] < WALL_DARK * ref and rt_mean[c] >= WALL_DARK * rt_ref:
                            gain[face[:, c], c] = min(ref / col_mean[c], WALL_GAIN)
                            lifted.append(c)
            x = end
        if not lifted:
            continue
        changed = set()
        for k, (_o, _h, X, Y, n, pic) in enumerate(order):
            img = imgs[pic]
            h, w = img.shape[:2]
            here = (owner[Y - y0:Y - y0 + h, X - x0:X - x0 + w] == k)
            g = gain[Y - y0:Y - y0 + h, X - x0:X - x0 + w]
            if not (here & (g != 1)).any():
                continue
            rgb = img[..., :3].astype(float)
            rgb[here] *= g[here][:, None]
            img[..., :3] = np.clip(np.rint(rgb), 0, 255).astype(np.uint8)
            changed.add((n, pic))
        for n, pic in sorted(changed):
            tiles.save(pic, imgs[pic])
            print(f'{member} sub-tile {n} ({pic}): wall end columns lifted')
        print(f'{member}: {len(lifted)} wall end columns lifted')


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--theater', required=True)
    ap.add_argument('--pack', default=os.path.join(P.get('mod'), 'hd_art', 'pack'))
    ap.add_argument('--keep', default=os.path.join(REPO, 'phase1/work/seam-fix-orig/terrain'))
    ap.add_argument('--asset', default=P.asset())
    ap.add_argument('--cache', default=os.path.join(REPO, 'phase1/work/retail-cache'))
    ap.add_argument('--reach', type=float, default=0,
                    help='ground: change only this many HD pixels in from the diamond edge')
    ap.add_argument('--own-texture', action='store_true',
                    help='ground: keep the tile\'s texture, move only its light')
    ap.add_argument('fix', choices=['variant', 'ground', 'kerb', 'band', 'wall', 'rim'])
    ap.add_argument('items', nargs='+')
    args = ap.parse_args()
    tiles = Tiles(args)
    if args.fix == 'variant':
        fix_variants(tiles, args.items)
    elif args.fix == 'ground':
        fix_ground(tiles, args.items[0], args.items[1:], args.reach, args.own_texture)
    elif args.fix == 'kerb':
        fix_kerbs(tiles, args.items)
    elif args.fix == 'band':
        fix_bands(tiles, args.items)
    elif args.fix == 'wall':
        fix_walls(tiles, args.items)
    elif args.fix == 'rim':
        fix_rims(tiles, args.items)


if __name__ == '__main__':
    main()
