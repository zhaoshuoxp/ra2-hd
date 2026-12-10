#!/usr/bin/env python3
"""Match the HD high-bridge heads to the deck between them (phase 1).

    python3 fix_bridge_heads.py --shot SCRN0000.pcx --map MAP --pack DIR \\
        --keep DIR [--dump DIR] [--theater TEMPERATE] [--near X,Y,R] [--covered-deck]

A concrete high bridge is two kinds of art: the deck over the water is the
`BRIDGE` overlay (a picture, fixed by `fix_bridge_seams.py`), and each head
on the land is a terrain template of the theater's `BridgeSet` (`ovrpsNN`),
drawn from the art pack's terrain tiles (`convert_terrain.py`). Retail's
heads match the deck within a pixel; RA2 HD's do not: the asphalt of the
heads is some 15-25% brighter and coarser than the deck's, the sidewalks
cooler, and the three yellow lines sit 3-7 pixels off the deck's at 2x, with
steps between sub-tiles. This tool repaints the head tiles so the deck runs
on into them.

It measures on a capture rather than on the art, since the deck and the
heads only meet in the game: `--shot` is a screenshot at 200% zoom with 2x
art (one art pixel to one screen pixel), with one empty concrete bridge and
both its heads in view, taken with the original tiles in the pack. Each head
cell of `--map` is placed on the shot from its cell and level (one masked
correlation fixes the camera; the tool stops when the tiles do not match).
Then, in screen space:

1. Colour: the asphalt and sidewalk pixels of the heads take the deck's mean
   colour, through a gain from a smoothed local mean (so gradients inside a
   tile go too), and the asphalt the deck's texture contrast.
2. Lane marks: the deck's lanes (the three yellow lines and the two white
   dash lines) are found on the deck. On each head, the old marks of a lane
   (a band about each tile's fitted mark, so steps between sub-tiles go
   too) are erased by mirroring the plain asphalt beside them across the
   axis. The lane is then drawn at the deck's position over the whole
   length of the head's own marks: its coverage comes from the deck's lane
   a whole number of cells further along (so the dashes keep the deck's
   shape and rhythm, and every line is straight), its colour is the deck's
   mark colour over the heads' light. An edge line stops where a head's
   curb juts into the road. Retail bends some lines at the land end; these
   run straight to their end.

3. Joints: where a head meets the deck, the head's asphalt and sidewalk
   colour at each distance from the joint is moved to the deck's just
   across it, fully at the joint and fading out `JOINT` pixels in, so no
   step and no dark band shows along the joint.

Snow (phase 2, `--covered-deck`): snow covers the deck's lines and the
heads' edge lines; only a pale centre line stays on the heads, and it
stopped short at the joint. The centre line is then found on the heads
(yellow where the heads' art is yellow too, so crates and ore are left
out), the edge lines are put at the temperate deck's distances from it
(`EDGES`), no yellow line is redrawn, and the heads' yellow marks fade out
from their land end to nothing `FADE_TO` of the way to the joint. The white
dash lines show on the snow deck (thin white lines with asphalt on both
sides, snow being white too, about `DASHES` from the centre line). They
are not redrawn: each head's own dashes are bent across the axis (the art
resampled, nothing erased or pasted) onto a line that leaves the road on
the land where that road has them and meets the deck where the deck has
them just past the joint, eased in between. The deck's end piece lies
over the heads near the joint, so the joint is where a head stops showing
(a local correlation of the capture with the art tells). How far a head's
dashes sit from the deck's or the land's is measured by sliding the
cross-axis brightness profile of one stretch over the other's: snow
specks and ragged dashes average out and no brightness level is assumed.
Straighten the snow deck's own dashes first (`fix_bridge_seams.py
--white-dashes`) and take the capture with that deck. Colour and joints
are fixed as above. Last, the far
railing: a head tile with a narrow column rising from its top over the far
railing (a pillar top, `PILLAR_ROWS`/`PILLAR_WIDTH`) is drawn by the HD art
as a pale block that hides the railing at the joint, and that head's own
railing sits off the deck's. The head's railing band is moved across the
axis onto the deck's (whole screen rows, from the dark-pixel profile
across the railing), then the block (the column and the far sidewalk under
it, half as wide again on the land side) takes the railing from the deck a
whole cell further on (as the capture shows it, through the heads' light)
and the snow under the railing from the head on the land side.
A pillar top over the near railing is handled the same way: the head's
near railing band is moved across onto the deck's (profile just past the
road edge, so water does not win), and the column takes the deck a whole
cell further on, except where the deck there is water: there it keeps the
head's own land-side pixels. The sidewalk band gets no colour gain on snow
(the snow on it varies; matched to the deck's mean it goes flat grey).
Where a head's near railing shows (the deck's end piece hides it on some
heads), the HD art can draw it unlike the deck's: two thin pale bars, a
post missing. Unless it already correlates with the deck's (`RAIL_MATCH`),
the rail's rows and the posts below it take the deck's, from the joint to
just short of the head's end post. Retail spaces a head's posts evenly
from the deck's last post to the end post, so the deck is taken from as
far along as puts one of its posts midway.

The capture's colour is the art's through the heads' light, fitted per
channel as a gain and a lift. Only pixels that show in the capture as the
art has them serve as sources
(not those under the deck or another tile). Each tile is written back from
the pixels where it is the topmost tile, alpha unchanged. The originals go
to `--keep` first and are the source of every later run, so the tool can
run again; its capture must still show the originals (point
`VERA20K_HD_ART_PACK` at a pack with the kept tiles). Run it after
`convert_terrain.py` writes the terrain tiles.
"""
import os as _os, sys as _sys
_sys.path.insert(0, _os.path.join(_os.path.dirname(_os.path.abspath(__file__)), '..'))
import ra2hd_paths as P  # noqa: E402  paths from ra2hd/config.toml
import argparse
import glob
import os
import re
import shutil
import struct
import sys

import numpy as np
from PIL import Image
from scipy.ndimage import (binary_closing, binary_dilation, binary_fill_holes, distance_transform_edt,
                           gaussian_filter, map_coordinates, uniform_filter)
from scipy.ndimage import label as ndimage_label
from scipy.signal import fftconvolve

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from convert_pictures import THEATER_EXT, Retail  # noqa: E402
from convert_terrain import ISO_PALETTE, decode_tmp  # noqa: E402
from iso_map import map_cells  # noqa: E402

THEATER_INI = {'TEMPERATE': 'temperatmd.ini', 'SNOW': 'snowmd.ini', 'URBAN': 'urbanmd.ini',
               'NEWURBAN': 'urbannmd.ini', 'DESERT': 'desertmd.ini', 'LUNAR': 'lunarmd.ini'}
# Smoothing of the local colour and contrast, in screen pixels.
SIGMA = 12
# Depth of the colour blend into a head at its joint to the deck, pixels.
JOINT = 24
# With a covered deck, where along a head (land end 0, joint 1) its lane
# marks are gone.
FADE_TO = 0.7
# The edge lines across the axis from the centre line, screen pixels at 2x
# and 200% (the temperate deck: 1157.6, 1221.4, 1287.1).
EDGES = (-64, 66)
# The white dash lines across the axis from the centre line (the same).
DASHES = (-32, 32)
# A pillar top: at least this many rows at the top of a head tile no wider
# than this, pixels at 2x.
PILLAR_ROWS, PILLAR_WIDTH = 20, 32
# A head's near railing already drawn like the deck's: its brightness
# correlates at least this well with the deck's a whole number of cells on.
RAIL_MATCH = 0.6


def bridge_set(ini_text):
    """(first tile index, tiles) of the theater's BridgeSet."""
    index = int(re.search(r'^BridgeSet\s*=\s*(\d+)', ini_text, re.M).group(1))
    base = 0
    for n in range(index):
        body = re.search(r'^\[TileSet%04d\]\s*\n((?:[^\[].*\n)*)' % n, ini_text, re.M).group(1)
        base += int(re.search(r'TilesInSet\s*=\s*(\d+)', body).group(1))
    body = re.search(r'^\[TileSet%04d\]\s*\n((?:[^\[].*\n)*)' % index, ini_text, re.M).group(1)
    name = re.search(r'FileName\s*=\s*(\S+)', body).group(1)
    return base, int(re.search(r'TilesInSet\s*=\s*(\d+)', body).group(1)), name


def masked_ncc(image, template, mask):
    n = mask.sum()
    t = (template - (template * mask).sum() / n) * mask
    num = fftconvolve(image, t[::-1, ::-1], 'valid')
    s1 = fftconvolve(image, mask[::-1, ::-1], 'valid')
    s2 = fftconvolve(image * image, mask[::-1, ::-1], 'valid')
    var = np.maximum(s2 - s1 * s1 / n, 1e-6)
    return num / np.sqrt(var * (t * t).sum())


def blur_mean(values, mask):
    """Gaussian mean of `values` over `mask`, and the mask's weight."""
    weight = gaussian_filter(mask.astype(float), SIGMA)
    if values.ndim == 3:
        num = np.stack([gaussian_filter(values[..., c] * mask, SIGMA) for c in range(3)], -1)
        return num / np.maximum(weight, 1e-3)[..., None], weight
    return gaussian_filter(values * mask, SIGMA) / np.maximum(weight, 1e-3), weight


def head_tiles(args, retail):
    """Every head cell of the map: (x, y, level, tile picture path, origin)."""
    base, count, name = bridge_set(open(retail.file(THEATER_INI[args.theater]), encoding='latin1').read())
    raw = open(retail.file(ISO_PALETTE[args.theater]), 'rb').read()[:768]
    pal = (np.frombuffer(raw, np.uint8).reshape(256, 3).astype(np.uint16) << 2).astype(np.uint8)
    dumps = {}
    for path in glob.glob(os.path.join(args.dump, '*.rgba')):
        data = open(path, 'rb').read()
        w, h = struct.unpack_from('<HH', data, 0)
        rgba = np.frombuffer(data, np.uint8, w * h * 4, 4).reshape(h, w, 4)
        dumps[(w, h, (rgba[..., :3] * (rgba[..., 3:4] > 0)).tobytes())] = os.path.basename(path)[:16]
    templates = {}
    cells = []
    near = [int(v) for v in args.near.split(',')] if args.near else None
    for x, y, tile, sub, level in map_cells(args.map):
        if not base <= tile < base + count:
            continue
        # Phase 2: a map with several bridges; take the one around a cell.
        if near and max(abs(x - near[0]), abs(y - near[1])) > near[2]:
            continue
        member = f'{name}{tile - base + 1:02d}.{THEATER_EXT[args.theater]}'
        if member not in templates:
            templates[member] = decode_tmp(open(retail.file(member), 'rb').read())[1]
        ind, covered, (cw, ch), origin = templates[member][sub]
        key = (cw, ch, (pal[ind] * covered[..., None]).astype(np.uint8).tobytes())
        picture = dumps.get(key)
        if picture and os.path.exists(os.path.join(args.pack, 'terrain', picture + '.png')):
            cells.append((x, y, level, picture + '.png', origin))
    return cells


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--shot', required=True)
    ap.add_argument('--map', required=True)
    ap.add_argument('--pack', required=True, help='art pack with a terrain folder')
    ap.add_argument('--keep', required=True, help='folder for the original tiles')
    ap.add_argument('--dump', default=P.work('phase1', 'work', 'terrain-dump'))
    ap.add_argument('--theater', default='TEMPERATE')
    ap.add_argument('--near', help='X,Y,R: only the heads within R cells of cell (X, Y)')
    ap.add_argument('--covered-deck', action='store_true',
                    help='the deck shows no yellow lines (snow): take them from the heads, '
                         'fade the heads\' yellow marks out toward the deck, redraw the white '
                         'dashes, and mend the far railing at a pillar top')
    ap.add_argument('--asset', default=P.asset())
    ap.add_argument('--cache', default=P.work('phase1', 'work', 'retail-cache'))
    args = ap.parse_args()
    retail = Retail(args.asset, args.cache, args.theater)
    cells = head_tiles(args, retail)
    if not cells:
        sys.exit('no HD bridge head on the map')
    os.makedirs(args.keep, exist_ok=True)
    arts = {}
    for *_rest, picture, _origin in cells:
        kept = os.path.join(args.keep, picture)
        if not os.path.exists(kept):
            shutil.copy2(os.path.join(args.pack, 'terrain', picture), kept)
        arts[picture] = np.asarray(Image.open(kept).convert('RGBA')).copy()

    shot = np.asarray(Image.open(args.shot).convert('RGB')).astype(float)
    H, W, _ = shot.shape
    grey = shot.mean(-1)
    # Place the tiles: cell and level give the canvas up to one camera offset.
    placed = [(x, y, level, picture, 2 * ((x - y) * 30 + origin[0]),
               2 * ((x + y) * 15 - level * 15 + origin[1])) for x, y, level, picture, origin in cells]
    big = max(placed, key=lambda p: (arts[p[3]][..., 3] > 128).sum())
    a = arts[big[3]]
    score = masked_ncc(grey, a[..., :3].mean(-1), (a[..., 3] > 128).astype(float))
    iy, ix = np.unravel_index(np.argmax(score), score.shape)
    ox, oy = ix - big[4], iy - big[5]
    placed = [(x, y, level, picture, X + ox, Y + oy) for x, y, level, picture, X, Y in placed]
    fits = []
    for *_c, picture, X, Y in placed:
        a = arts[picture]
        h, w = a.shape[:2]
        if X < 0 or Y < 0 or X + w > W or Y + h > H:
            sys.exit('a bridge head leaves the shot')
        m = a[..., 3] > 128
        region = grey[Y:Y + h, X:X + w][m]
        fits.append(np.corrcoef(region, a[..., :3].mean(-1)[m])[0, 1])
    if np.nanmedian(fits) < 0.9:
        sys.exit(f'the shot does not show the original tiles 1:1 (median match {np.nanmedian(fits):.2f})')

    cover = np.zeros((H, W), bool)
    heads = np.zeros((H, W), int)
    # Two heads: split the cells by the larger spread of their positions.
    xs = np.array([p[4] for p in placed], float)
    ys = np.array([p[5] for p in placed], float)
    split_on = xs if np.ptp(xs) > np.ptp(ys) else ys
    cut = (split_on.min() + split_on.max()) / 2
    centres = []
    for head in (0, 1):
        members = [p for p, s in zip(placed, split_on) if (s > cut) == bool(head)]
        centres.append(np.mean([[p[4], p[5]] for p in members], 0))
        for *_c, picture, X, Y in members:
            a = arts[picture]
            h, w = a.shape[:2]
            m = a[..., 3] > 128
            cover[Y:Y + h, X:X + w] |= m
            heads[Y:Y + h, X:X + w][m] = head + 1
    d = centres[1] - centres[0]
    un = np.array([2 * np.sign(d[0]), np.sign(d[1])]) / 5 ** 0.5
    nn = np.array([-un[1], un[0]]) * np.sign(un[0])
    yy, xx = np.mgrid[0:H, 0:W].astype(float)
    AL, PE = xx * un[0] + yy * un[1], xx * nn[0] + yy * nn[1]
    lum = shot.mean(-1)
    sat = shot.max(-1) - shot.min(-1)
    r, g, b = shot[..., 0], shot[..., 1], shot[..., 2]
    yellow = (r > 120) & (g > 90) & (b < 90) & (r - b > 70)
    if args.covered_deck:
        # Under snow the lines are paler: warmer than the bluish snow and
        # the grey asphalt, not as red as rock.
        yellow = (r > 120) & (g > 100) & (r - b > 35) & (r - g < 40)
        # Only where the heads' art is yellow too: crates and ore on or by
        # the road are yellow as well.
        art = np.zeros((H, W, 3))
        for *_c, picture, X, Y in sorted(placed, key=lambda p: (p[0] + p[1], p[2])):
            t = arts[picture]
            m = t[..., 3] > 128
            art[Y:Y + t.shape[0], X:X + t.shape[1]][m] = t[m][:, :3]
        ar, ag, ab = art[..., 0], art[..., 1], art[..., 2]
        yellow &= (ar - ab > 30) & (ar - ag < 45) & (ar > 110)
        # Where the heads really show: near a joint the deck's end piece
        # lies over some heads, in much their colours, so the texture
        # tells (a local correlation of the capture with the art).
        art_l, shot_l = art.mean(-1), shot.mean(-1)
        m_a, m_s = uniform_filter(art_l, 11), uniform_filter(shot_l, 11)
        v_a = uniform_filter(art_l * art_l, 11) - m_a * m_a
        v_s = uniform_filter(shot_l * shot_l, 11) - m_s * m_s
        shows = cover & ((uniform_filter(art_l * shot_l, 11) - m_a * m_s)
                         / np.sqrt(np.maximum(v_a * v_s, 1e-6)) > 0.5)

    # The deck: along the axis between the heads' inner edges.
    spans = [(AL[heads == k].min(), AL[heads == k].max()) for k in (1, 2)]
    inner = sorted([spans[0][1], spans[1][0]]) if spans[0][0] < spans[1][0] else sorted([spans[1][1], spans[0][0]])
    deck_along = (AL > inner[0] + 40) & (AL < inner[1] - 40) & ~cover
    # Lane lines: positions across the axis where yellow runs the deck's
    # whole length (ore, cliffs and house colours are yellow too, but not
    # in long straight runs).
    deck_yellow = yellow & deck_along
    n_slots = int((inner[1] - inner[0]) // 20)
    if args.covered_deck:
        # Snow covers the deck's lines and the heads' edge lines; the heads
        # keep a pale centre line. It is where both heads have the most
        # yellow at one place across the axis; the edge lines are put at
        # the deck's distances from it (measured on the temperate deck).
        lo_pe = int(np.floor(PE[cover].min()))
        size = int(np.ceil(PE[cover].max())) - lo_pe + 1
        both = None
        for k in (1, 2):
            on = yellow & (heads == k)
            h = np.bincount(np.floor(PE[on]).astype(int) - lo_pe, minlength=size)
            h = np.convolve(h, np.ones(7), 'same')
            both = h if both is None else np.minimum(both, h)
        if both.max() < 20:
            sys.exit('no centre line on the heads')
        centre = np.argmax(both) + lo_pe
        runs = np.arange(centre - 3, centre + 4)
    else:
        slots = ((AL[deck_yellow] - inner[0]) // 20).astype(int)
        across = np.floor(PE[deck_yellow]).astype(int)
        lo_pe = across.min()
        hits = np.zeros((across.max() - lo_pe + 1, n_slots + 1), bool)
        hits[across - lo_pe, slots] = True
        runs = np.nonzero(hits.mean(1) > 0.6)[0] + lo_pe
    if not len(runs):
        sys.exit('no lane lines on the deck')
    groups = [[runs[0]]]
    for v in runs[1:]:
        (groups[-1].append(v) if v - groups[-1][-1] <= 4 else groups.append([v]))
    lines = []
    for gp in groups:
        m = (yellow & cover if args.covered_deck else deck_yellow) & (PE >= gp[0] - 1) & (PE < gp[-1] + 2)
        t = float(PE[m].mean())
        # A lane line runs on into both heads.
        if all((yellow & (heads == k) & (np.abs(PE - t) < 8)).sum() >= (20 if args.covered_deck else 100)
               for k in (1, 2)):
            lines.append((t, m.sum()))
    # The road: the run of lines less than a lane apart with the most yellow.
    clusters = []
    for t, n in lines:
        if clusters and t - clusters[-1][-1][0] < 100:
            clusters[-1].append((t, n))
        else:
            clusters.append([(t, n)])
    targets = [t for t, _n in max(clusters, key=lambda c: sum(n for _t, n in c))] if clusters else []
    if args.covered_deck and len(targets) == 1:
        targets = [targets[0] + EDGES[0], targets[0], targets[0] + EDGES[1]]
    if len(targets) < 2:
        sys.exit('no lane lines on the deck')
    print('deck lane lines', np.round(targets, 1))
    road = (PE > targets[0] - 8) & (PE < targets[-1] + 9)
    walks = ((PE > targets[0] - 52) & (PE <= targets[0] - 8)) | ((PE >= targets[-1] + 9) & (PE < targets[-1] + 48))
    deck = deck_along & (PE > targets[0] - 52) & (PE < targets[-1] + 48)
    classes = {
        'asphalt': (lum < 100) & (sat < 30) & ~yellow & road,
        'sidewalk': (lum >= 110) & (sat < 45) & ~yellow & walks,
    }
    gains = {}
    for name, m in classes.items():
        target = shot[m & deck].mean(0)
        local, weight = blur_mean(shot, m & cover)
        gains[name] = np.clip(np.where(weight[..., None] > 0.05, target / np.maximum(local, 1), 1.0), 0.6, 1.15)
        if args.covered_deck and name == 'sidewalk':
            # Snow on a sidewalk is lighter in one place than another: matched
            # to the deck's mean the band goes flat grey against the snow
            # beside it. Only the joints are matched (below).
            gains[name] = np.ones_like(gains[name])
        print(f'{name}: deck {np.round(target, 1)}')
    asphalt = classes['asphalt'] & cover
    mean, weight = blur_mean(lum, asphalt)
    var = blur_mean(lum * lum, asphalt)[0] - mean * mean
    deck_std = lum[classes['asphalt'] & deck].std()
    contrast = np.where(weight > 0.05, np.clip(deck_std / np.sqrt(np.maximum(var, 1e-3)), 0.55, 1.0), 1.0)

    # Unlit art of the heads in screen space, topmost tile per pixel.
    comp = np.zeros((H, W, 4), np.uint8)
    label = np.full((H, W), -1)
    order = sorted(range(len(placed)), key=lambda i: (placed[i][0] + placed[i][1], placed[i][2]))
    for i in order:
        *_c, picture, X, Y = placed[i]
        a = arts[picture]
        h, w = a.shape[:2]
        m = a[..., 3] > 128
        comp[Y:Y + h, X:X + w][m] = a[m]
        label[Y:Y + h, X:X + w][m] = i
    on_heads = label >= 0
    new = comp[..., :3].astype(float)

    # Colour: asphalt contrast and gain, sidewalk gain, where the heads show.
    art_mean, _ = blur_mean(new, asphalt & on_heads)
    k = np.where(asphalt & on_heads, contrast, 1.0)[..., None]
    new = np.where((asphalt & on_heads)[..., None], art_mean + (new - art_mean) * k, new)
    for name, cm in classes.items():
        hit = cm & on_heads
        new = np.where(hit[..., None], new * gains[name], new)

    # Lane marks: the yellow lines and the white dash lines of the deck.
    white = (lum > 140) & (sat < 40)
    lanes = [(t, yellow, 10) for t in targets]
    deck_white = white & deck_along & (PE > targets[0] + 10) & (PE < targets[-1] - 10)
    if args.covered_deck:
        # Snow is white too, in broad patches: a dash is a thin white line
        # with asphalt on both sides across the axis, about `DASHES` from
        # the centre line.
        for side in (1, -1):
            px = np.rint(xx + side * 5 * nn[0]).astype(int).clip(0, W - 1)
            py = np.rint(yy + side * 5 * nn[1]).astype(int).clip(0, H - 1)
            white &= lum[py, px] < 110
        centre_t = targets[len(targets) // 2]
        deck_white = white & deck_along & (np.min([np.abs(PE - centre_t - d) for d in DASHES], 0) < 8)
    if args.covered_deck:
        # (A ragged snowy dash can show as two thin strokes: each dash line
        # is all the thin white about its place.)
        for d in DASHES:
            m = deck_white & (np.abs(PE - centre_t - d) < 8)
            if m.sum() >= 50:
                lanes.append((float(PE[m].mean()), white, 8))
    elif deck_white.any():
        slots_w = ((AL[deck_white] - inner[0]) // 20).astype(int)
        across_w = np.floor(PE[deck_white]).astype(int)
        lo_w = across_w.min()
        hits_w = np.zeros((across_w.max() - lo_w + 1, n_slots + 1), bool)
        hits_w[across_w - lo_w, slots_w] = True
        runs_w = np.nonzero(hits_w.mean(1) > 0.25)[0] + lo_w
        groups_w = [[runs_w[0]]] if len(runs_w) else []
        for v in runs_w[1:]:
            (groups_w[-1].append(v) if v - groups_w[-1][-1] <= 4 else groups_w.append([v]))
        for gp in groups_w:
            m = deck_white & (PE >= gp[0] - 1) & (PE < gp[-1] + 2)
            lanes.append((float(PE[m].mean()), white, 8))
    print('deck lanes', [round(t, 1) for t, _c, _w in lanes])
    # Each lane is moved as a band (the mark, its soft edge and, for the
    # double line, the gap): the band's half width from the deck's mark.
    bands = []
    for t, colour, reach in lanes:
        on = cover if args.covered_deck and colour is yellow else deck
        spread = np.abs(PE[colour & on & (np.abs(PE - t) < reach)] - t)
        # (An edge line snow covers has no mark to measure; nothing is moved there.)
        bands.append(float(np.percentile(spread, 97)) + 1.0 if spread.size else 4.0)
    # Per tile and lane: the offset (source minus destination across the
    # axis) of the tile's mark, fitted along it.
    shifts = {}
    for j, (t, colour, reach) in enumerate(lanes):
        near = np.abs(PE - t)
        for i in range(len(placed)):
            sel = colour & (label == i) & road & (near < reach)
            if sel.sum() < 12:
                continue
            al, pe = AL[sel], PE[sel] - t
            if np.ptp(al) > 30:
                slope = float(np.clip(np.polyfit(al, pe, 1)[0], -0.1, 0.1))
            else:
                slope = 0.0
            shifts[(i, j)] = (slope, float(np.mean(pe - slope * al)))
    for (i, j), (slope, icpt) in sorted(shifts.items()):
        print(f'tile {i} lane {lanes[j][0]:.1f}: shift {icpt + slope * AL[label == i].mean():+.1f}')
    # Per head and lane: how far along the head's marks of it go (to the
    # land end of the line, not past it).
    extent = {}
    lane_at = {}
    land_at = {}
    mid_deck = (inner[0] + inner[1]) / 2
    for j, (t, colour, reach) in enumerate(lanes):
        for k in (1, 2):
            mark = colour & (heads == k) & road & (np.abs(PE - t) < reach + 8)
            if mark.sum() >= 12:
                extent[(k, j)] = (AL[mark].min() - 3, AL[mark].max() + 3)
                if args.covered_deck and colour is not yellow:
                    # Snow: the dashes run on to the joint (the heads' own
                    # stopped short of it), and there they meet the deck's
                    # end piece, whose dash line sits off the rest of the
                    # deck's: the head's dashes go where the deck's are
                    # just past the head's end of the lane.
                    on_lane = (heads == k) & road & (np.abs(PE - t) < 6) & shows
                    head_al = AL[on_lane]
                    lo, hi = extent[(k, j)]
                    toward = abs(head_al.max() - mid_deck) < abs(head_al.min() - mid_deck)
                    end = head_al.max() if toward else head_al.min()
                    extent[(k, j)] = (lo, end) if toward else (end, hi)
                    past = (AL - end) * (1 if toward else -1)
                    there = colour & ~shows & (np.abs(PE - t) < 7) & (past > 0) & (past < 90)
                    lane_at[(k, j)] = float(PE[there].mean()) if there.sum() >= 8 else t
                    # And the road on the land, just past the head's land
                    # end of its dashes, has them at its own place.
                    land = lo if toward else hi
                    out_ = (AL - land) * (-1 if toward else 1)
                    off = colour & ~cover & ~deck_along & (np.abs(PE - t) < 7) & (out_ > 0) & (out_ < 60)
                    land_at[(k, j)] = float(PE[off].mean()) if off.sum() >= 8 else None
                    print(f'head {k} dashes {t:.1f}: the deck just past the head has them at '
                          f'{lane_at[(k, j)]:.1f} ({there.sum()} px), the land at '
                          f'{land_at[(k, j)] if land_at[(k, j)] is None else round(land_at[(k, j)], 1)}'
                          f' ({off.sum()} px)')
    # Old bands, where the marks are: each tile's fitted band, and about the
    # deck's lane where a tile had too little of the mark to fit.
    old = np.zeros((H, W), bool)
    old_yellow = np.zeros((H, W), bool)
    for (i, j), (slope, icpt) in shifts.items():
        if args.covered_deck and lanes[j][1] is not yellow:
            continue
        band = (label == i) & (np.abs(PE - (lanes[j][0] + icpt + slope * AL)) < bands[j])
        if args.covered_deck:
            # (Snow: a tile's pale edge line fits loosely, and its band
            # would reach onto the snowy sidewalk, where nothing plain is
            # near to fill it from and the fill comes out flat.)
            band &= road
        old |= band
        if lanes[j][1] is yellow:
            old_yellow |= band
    lane_of = np.full((H, W), -1)
    for (k, j), (lo, hi) in extent.items():
        t, colour, _reach = lanes[j]
        if args.covered_deck and colour is not yellow:
            continue
        span = (heads == k) & on_heads & road & (AL >= lo) & (AL <= hi)
        if colour is yellow:
            # An edge line stops at the curb where a head's curb juts in.
            span &= ~((lum >= 105) & ~yellow)
        old |= span & (np.abs(PE - t) < bands[j] + 3)
        if colour is yellow:
            old_yellow |= span & (np.abs(PE - t) < bands[j] + 3)
        lane_of[span & (np.abs(PE - t) < bands[j])] = j
    new_band = lane_of >= 0
    # The heads' light: per channel, shot = gain * art + lift, fitted on the
    # heads' road where the shot shows the art (a first pure gain finds it).
    lit = on_heads & (road | walks) & (lum > 20)
    art_lit = comp[..., :3][lit].astype(float)
    gain0 = (shot[lit] * art_lit).sum(0) / (art_lit * art_lit).sum(0)
    fit_on = np.abs(shot[lit] - art_lit * gain0).mean(-1) < 25
    light_gain, light_lift = np.zeros(3), np.zeros(3)
    for c in range(3):
        light_gain[c], light_lift[c] = np.polyfit(art_lit[fit_on, c], shot[lit][fit_on, c], 1)
    print(f'head light: gain {np.round(light_gain, 3)}, lift {np.round(light_lift, 1)}')

    def shown_as(art):
        return art * light_gain + light_lift

    def art_for(seen_colour):
        return (seen_colour - light_lift) / light_gain

    seen = np.abs(shot - shown_as(comp[..., :3].astype(float))).mean(-1) < 25
    plain = (lum < 100) & (sat < 30) & ~yellow & on_heads & seen
    reach_to = {}
    for side in (1, -1):
        d = np.full((H, W), 99)
        for dist in range(20, 0, -1):
            px = np.rint(xx + side * dist * nn[0]).astype(int).clip(0, W - 1)
            py = np.rint(yy + side * dist * nn[1]).astype(int).clip(0, H - 1)
            d[old & ~old[py, px] & plain[py, px]] = dist
        reach_to[side] = d
    out_rgb = new.copy()
    todo = old.copy()
    for first in (True, False):
        for side in (1, -1):
            d = reach_to[side]
            pick = todo & (d < 99) & ((d <= reach_to[-side]) if first else True)
            px = np.rint(xx + side * 2 * d * nn[0]).astype(int).clip(0, W - 1)
            py = np.rint(yy + side * 2 * d * nn[1]).astype(int).clip(0, H - 1)
            ok = pick & ~old[py, px] & plain[py, px]
            out_rgb[ok] = new[py[ok], px[ok]]
            todo &= ~ok
    out_rgb[todo] = art_mean[todo]
    # Draw the marks over the heads' own asphalt: their coverage from the
    # deck's lane a whole number of cells further along (from the middle of
    # the deck, so the dashes keep the deck's rhythm and shape), their colour
    # the heads' own mark colour.
    cell = np.rint(un * 5 ** 0.5).astype(int) * 30
    mid = (inner[0] + inner[1]) / 2
    # The deck's marks repeat every few cells, not every cell (its pieces
    # are not all alike: the dashes wander a pixel or two across the axis):
    # copy from a whole number of those periods, so the marks run on into
    # the heads without a step.
    marks = deck_white if deck_white.any() else deck_yellow
    scores = []
    for p_ in range(1, 5):
        shift_ = (-p_ * cell[1], -p_ * cell[0])
        both = deck_along & np.roll(deck_along, shift_, (0, 1))
        scores.append((marks & np.roll(marks, shift_, (0, 1)) & both).sum() / max((marks & both).sum(), 1))
    period = 1 + next(n_ for n_, v in enumerate(scores) if v >= 0.9 * max(scores))
    print('deck marks repeat every', period, 'cell(s)', np.round(scores, 2).tolist())
    ys, xs = np.nonzero(new_band)
    steps = period * np.rint((mid - AL[ys, xs]) / (period * 30 * 5 ** 0.5)).astype(int)
    sx = (xs + steps * cell[0]).clip(0, W - 1)
    sy = (ys + steps * cell[1]).clip(0, H - 1)
    for j, (t, colour, reach) in enumerate(lanes):
        here = lane_of[ys, xs] == j
        if args.covered_deck or not here.any():
            continue
        near = deck & (np.abs(PE - t) < bands[j] + 6)
        bare = shot[near & (lum < 100) & (sat < 30) & ~yellow].mean(0)
        mark = shot[near & colour & (np.abs(PE - t) < reach)].mean(0)
        own = np.clip(art_for(mark), 0, 255)
        src = shot[sy[here], sx[here]]
        ok_src = deck_along[sy[here], sx[here]]
        cover_ = np.clip(((src - bare) @ (mark - bare)) / ((mark - bare) @ (mark - bare)), 0, 1)[:, None]
        cover_[~ok_src] = 0
        bg = out_rgb[ys[here], xs[here]]
        out_rgb[ys[here], xs[here]] = bg * (1 - cover_) + own * cover_
        print(f'lane {t:.1f}: mark colour {np.round(own)}, drawn over {here.sum()} pixels')

    if args.covered_deck:
        # Snow covers the deck's lines: the heads' own marks stay at the land
        # end, where the road on the land has them too, and fade out over
        # the head, gone FADE_TO of the way to the joint.
        erased = np.zeros((H, W))
        for k in (1, 2):
            on = yellow & (heads == k) & road
            if not on.any():
                continue
            lo, hi = AL[on].min(), AL[on].max()
            toward_deck = abs(hi - (inner[0] + inner[1]) / 2) < abs(lo - (inner[0] + inner[1]) / 2)
            land, joint = (lo, AL[heads == k].max()) if toward_deck else (hi, AL[heads == k].min())
            s = np.clip((AL - land) / (joint - land) / FADE_TO, 0, 1)
            erased = np.where(heads == k, s * s * (3 - 2 * s), erased)
            print(f'head {k}: marks from {land:.0f}, joint {joint:.0f}')
        # (Elsewhere, the white dashes included, the repaint stands.)
        w = np.where(old_yellow, erased, 1.0)[..., None]
        out_rgb = new * (1 - w) + out_rgb * w
        new_band[:] = False
        # The white dashes: each head's own are moved across the axis (the
        # art bent, so nothing is erased or pasted) onto a line that leaves
        # the road on the land where that road has them and meets the deck
        # where the deck has them just past the joint, eased in between.
        # (Sampled from the heads' art run on past its edges, so a bend
        # by an edge takes no dark edge pixels in.)
        _d, (iy_, ix_) = distance_transform_edt(label < 0, return_indices=True)
        unbent = out_rgb[iy_, ix_]

        # How far the dashes in one stretch sit across the axis from those
        # in another: the brightness across the axis, averaged along it
        # (snow specks and the dashes' ragged shapes average out, and no
        # brightness level is assumed), slid over the other's.
        seen_lum = np.where(shows, lum, shown_as(out_rgb).mean(-1))
        step_pe = 0.5
        across = np.arange(-8, 8 + step_pe, step_pe)

        def profile(where, t, img=lum):
            sel = where & (np.abs(PE - t) <= 8.25)
            if sel.sum() < 60:
                return None
            idx = np.rint((PE[sel] - t + 8) / step_pe).astype(int)
            n_ = np.bincount(idx, minlength=len(across))[:len(across)]
            v_ = np.bincount(idx, img[sel], minlength=len(across))[:len(across)]
            have = n_ >= 2
            if have.sum() < len(across) * 0.8:
                return None
            pr = np.interp(np.arange(len(across)), np.nonzero(have)[0], v_[have] / n_[have])
            return pr - gaussian_filter(pr, 5)

        def lag(head_pr, ref_pr, most=11):
            # (In steps of `step_pe`; the peak refined to a fraction.)
            m_ = len(across)
            c_ = np.array([np.dot(head_pr[max(0, L):m_ + min(0, L)], ref_pr[max(0, -L):m_ - max(0, L)])
                           for L in range(-most, most + 1)])
            i_ = int(np.argmax(c_))
            if i_ in (0, len(c_) - 1) or c_[i_] <= 0:
                return None
            d_ = (c_[i_ - 1] - c_[i_ + 1]) / (2 * (c_[i_ - 1] - 2 * c_[i_] + c_[i_ + 1]))
            return (i_ - most + d_) * step_pe

        todo_ = []
        for (k, j), (lo, hi) in sorted(extent.items()):
            t, colour, _reach = lanes[j]
            if colour is yellow:
                continue
            toward = abs(hi - mid_deck) < abs(lo - mid_deck)
            land, joint = (lo, hi) if toward else (hi, lo)
            sgn = 1 if toward else -1
            ins = (AL - joint) * sgn  # > 0 past the joint, on the deck
            outs = (land - AL) * sgn  # > 0 past the land end, on the land
            deck_pr = profile(~shows & (ins > 0) & (ins < 50), t)
            land_pr = profile(~cover & ~deck_along & (outs > 0) & (outs < 50), t)
            if deck_pr is None:
                continue
            grid = np.arange(min(land, joint), max(land, joint) + 1, 10)
            to_deck, to_land = [], []
            for a_ in grid:
                pr = profile((heads == k) & (label >= 0) & (np.abs(AL - a_) <= 20) & (ins <= 0) & (outs <= 0),
                             t, seen_lum)
                to_deck.append(np.nan if pr is None else (lag(pr, deck_pr) or np.nan))
                to_land.append(np.nan if pr is None or land_pr is None else (lag(pr, land_pr) or np.nan))
            to_deck, to_land = np.array(to_deck, float), np.array(to_land, float)
            if np.isnan(to_deck).all():
                continue
            if land_pr is None or np.isnan(to_land).all():
                to_land = np.zeros(len(grid))

            def smooth(v_):
                have = ~np.isnan(v_)
                w_ = np.exp(-0.5 * ((grid[have][None, :] - grid[:, None]) / 15) ** 2)
                return (w_ * v_[have]).sum(1) / w_.sum(1)
            to_deck, to_land = smooth(to_deck), smooth(to_land)
            u = np.clip((AL - land) / (joint - land), 0, 1)
            s_ = u * u * (3 - 2 * u)
            by = -((1 - s_) * np.interp(AL, grid, to_land) + s_ * np.interp(AL, grid, to_deck))
            at_land = land_at.get((k, j)) or t
            at_joint = lane_at.get((k, j), t)
            line = at_land + (at_joint - at_land) * s_
            # Fully on the dash and its soft edge, less to nothing a few
            # pixels off it (gently enough that the bend never folds), and
            # eased in over the last few pixels past the land end.
            reach_ = bands[j] + 3
            off_line = np.abs(PE - line)
            v = np.clip((reach_ + 8 - off_line) / 8, 0, 1)
            v = v * v * (3 - 2 * v)
            v *= np.clip(1 - outs / 12, 0, 1)
            on = (heads == k) & on_heads & (v > 0) & (np.abs(PE - t) < 22) & (outs < 12) & (ins < 4)
            ends = [np.interp(land, grid, to_land), np.interp(joint, grid, to_deck)]
            todo_.append((k, j, land, joint, ends, by, v, on, line, reach_))
        src_pe = PE.copy()
        for k, j, land, joint, ends, by, v, on, line, reach_ in todo_:
            src_pe[on] = PE[on] - (by * v)[on]
        moved = src_pe != PE
        fx_ = AL[moved] * un[0] + src_pe[moved] * nn[0]
        fy_ = AL[moved] * un[1] + src_pe[moved] * nn[1]
        out_rgb[moved] = np.stack([map_coordinates(unbent[..., c], [fy_, fx_], order=1)
                                   for c in range(3)], -1)
        for k, j, land, joint, ends, by, v, on, line, reach_ in todo_:
            new_band |= on & (np.abs(PE - line) < reach_)
            print(f'head {k} dashes {lanes[j][0]:.1f}: off the land\'s by {ends[0]:+.1f} at the land end,'
                  f' off the deck\'s by {ends[1]:+.1f} at the joint; moved by {-ends[0]:+.1f} to {-ends[1]:+.1f}')

    # Joints: where a head meets the deck, the head's colour at each distance
    # from the joint is moved to the deck's just across it, fully at the
    # joint and less further in, so neither a step nor a band shows there.
    # Per head and class (asphalt, sidewalk); the marks are left as drawn.
    shown = binary_fill_holes(binary_closing(on_heads & seen, iterations=3))
    bridge = road | walks
    parts, _n = ndimage_label(bridge & ~shown)
    keep = np.unique(parts[deck_along & bridge & ~shown])
    on_deck = np.isin(parts, keep[keep > 0])
    into = distance_transform_edt(~on_deck)
    out_of = distance_transform_edt(~shown)
    pred = shown_as(out_rgb)
    p_lum, p_sat = pred.mean(-1), pred.max(-1) - pred.min(-1)
    kinds = {
        'asphalt': ((p_lum < 100) & (p_sat < 30) & road & ~new_band, classes['asphalt']),
        'sidewalk': ((p_lum >= 110) & (p_sat < 45) & walks, classes['sidewalk']),
    }
    fade = np.clip(1 - (np.arange(JOINT + 1) - 3) / (JOINT - 3), 0, 1)
    for k in (1, 2):
        head_al = AL[heads == k]
        nearby = (AL > head_al.min() - 80) & (AL < head_al.max() + 80)
        for name, (on_head, on_deck_kind) in kinds.items():
            here = (heads == k) & shown & on_head & (into <= JOINT)
            there = on_deck & on_deck_kind & nearby & (out_of <= 8)
            if there.sum() < 50:
                continue
            target = shot[there].mean(0)
            step = np.zeros((JOINT + 2, 3))
            for d in range(1, JOINT + 1):
                m = here & seen & (np.rint(into) == d)
                if m.sum() >= 20:
                    step[d] = target - pred[m].mean(0)
            # Three-tap smoothing over the distance (the ends held), then
            # the fade.
            for d in range(2, JOINT + 1):
                if not step[d].any():
                    step[d] = step[d - 1]
            step[0], step[-1] = step[1], step[-2]
            step[1:-1] = (step[:-2] + step[1:-1] + step[2:]) / 3
            d = np.clip(np.rint(into[here]).astype(int), 0, JOINT)
            out_rgb[here] += step[d] * fade[d][:, None] / light_gain
            print(f'head {k} {name} joint: deck {np.round(target)}, step by distance',
                  np.round(step[1:JOINT + 1:2].mean(1)).astype(int).tolist())

    if args.covered_deck:
        # Pillar tops: a narrow column of a tile rising above the rest of
        # it. Over the far railing the HD art draws it, and the tile's far
        # sidewalk under it, as a pale block where retail has the railing
        # and the snow run on; that block takes the railing from the deck
        # and the snow from the head beside it, moved along the axis, so
        # both run on through it.
        step = np.array([2 * np.sign(un[0]), np.sign(un[1])]).astype(int)
        mid = (inner[0] + inner[1]) / 2
        # The far railing: dark across the axis beyond the far sidewalk.
        dark = (lum < 140) & (sat < 45)
        rail_pe = np.arange(int(targets[0]) - 80, int(targets[0]) - 8)

        def rail_profile(region, pes=None):
            pes = rail_pe if pes is None else pes
            prof = np.zeros(len(pes))
            for n_, v in enumerate(pes):
                sel = region & (np.floor(PE) == v)
                prof[n_] = dark[sel].mean() if sel.sum() > 20 else np.nan
            return prof
        deck_rail = rail_profile(deck_along)
        for i, (*_c, picture, X, Y) in enumerate(placed):
            a = arts[picture]
            h, w = a.shape[:2]
            widths = (a[..., 3] > 128).sum(1)
            top = int(np.argmax(widths > 0))
            end = top
            while end < h and 0 < widths[end] <= PILLAR_WIDTH:
                end += 1
            if end - top < PILLAR_ROWS:
                continue
            column = np.zeros((H, W), bool)
            column[Y:Y + end, X:X + w] = a[:end, :, 3] > 128
            column &= label == i
            if not column.any():
                continue
            k = heads[column].max()
            side = 1 if AL[heads == k].mean() > mid else -1
            if PE[column].mean() > targets[-1]:
                # The head's near railing beside it sits off the deck's too:
                # moved across the axis onto it as on the far side.
                # (It stands just past the road's edge; further out are the
                # bridge's side and the water, dark too.)
                near_pe = np.arange(int(targets[-1]) - 6, int(targets[-1]) + 44)
                deck_near = rail_profile(deck_along, near_pe)
                beside = (AL - AL[column].mean()) * side
                head_near = rail_profile((heads == k) & (label >= 0) & ~column & (beside > 0) & (beside < 50),
                                         near_pe)
                if not np.isnan(deck_near).all():
                    peak_n = int(np.nanargmax(deck_near))
                    idx = np.arange(max(peak_n - 10, 8), min(peak_n + 13, len(near_pe) - 8))
                    fit = []
                    for sh in range(-8, 9):
                        a_, b_ = deck_near[idx], head_near[idx + sh]
                        ok_ = ~np.isnan(a_) & ~np.isnan(b_)
                        fit.append(np.corrcoef(a_[ok_], b_[ok_])[0, 1] if ok_.sum() > 15 else -1)
                    sh = int(np.argmax(fit)) - 8
                    rows = int(np.rint(-sh / nn[1]))
                    if max(fit) > 0.4 and rows:
                        peak = near_pe[peak_n]
                        band = ((heads == k) & (label >= 0) & ~column & (PE > peak - 16) & (PE < peak + 14))
                        ys_, xs_ = np.nonzero(band)
                        src_y = ys_ - rows
                        good = (src_y >= 0) & (src_y < H)
                        good[good] &= (heads[src_y[good], xs_[good]] == k) & (label[src_y[good], xs_[good]] >= 0)
                        out_rgb[ys_[good], xs_[good]] = out_rgb[src_y[good], xs_[good]].copy()
                        print(f'head {k} near railing: {-sh:+d} px across onto the deck\'s (fit {max(fit):.2f}), '
                              f'{rows:+d} rows over {good.sum()} pixels')
                # On the near side the column rises from the abutment wall
                # and its top is a pale block over the near railing: only
                # that top (the column itself, the wall below being wider)
                # takes the deck a whole cell further on (railing and the
                # bridge's side); where that is water, the head's own
                # snow and rock from the land side.
                ys, xs = np.nonzero(column)
                for n in range(30, 300, 30):
                    sx, sy = xs - side * n * step[0], ys - side * n * step[1]
                    ok = (sx >= 0) & (sx < W) & (sy >= 0) & (sy < H)
                    ok[ok] &= ~column[sy[ok], sx[ok]]
                    if ok.mean() > 0.98:
                        break
                cx, cy = sx.clip(0, W - 1), sy.clip(0, H - 1)
                own = (label[cy, cx] >= 0)[:, None]
                taken = np.where(own, out_rgb[cy, cx], art_for(shot[cy, cx]))
                seen_src = shot[cy, cx]
                water = (seen_src[:, 2] - seen_src[:, 0] > 40) & (seen_src.mean(-1) < 110)
                for m_ in range(1, 60):
                    lx, ly = xs + side * m_ * step[0], ys + side * m_ * step[1]
                    lok = (lx >= 0) & (lx < W) & (ly >= 0) & (ly < H)
                    lok[lok] &= ~column[ly[lok], lx[lok]]
                    if not water.any() or lok[water].mean() > 0.98:
                        break
                lok[lok] &= (label[ly[lok], lx[lok]] >= 0)
                land = water & lok
                taken[land] = out_rgb[ly[land], lx[land]]
                ok &= ~water | land
                out_rgb[ys[ok], xs[ok]] = taken[ok]
                print(f'head {k} near pillar top in {picture}: {ok.sum()} pixels from {n // 30} cell(s)'
                      f' toward the deck ({land.sum()} from the land side, under water there)')
                continue
            # Only over the far railing (across the axis beyond the road,
            # away from the viewer).
            if PE[column].mean() > targets[0]:
                continue
            # The head's own railing beside it sits off the deck's: move
            # the head's railing band across the axis onto the deck's (in
            # whole screen rows) before the column takes it.
            al_c = AL[column].mean()
            beside = (AL - al_c) * side
            near_c = (heads == k) & (label >= 0) & ~column & (beside > 0) & (beside < 50)
            head_rail = rail_profile(near_c)
            # Compared about the deck's railing only (structures above it
            # on the head would match too).
            peak_at = int(np.nanargmax(deck_rail))
            idx = np.arange(max(peak_at - 10, 8), min(peak_at + 13, len(rail_pe) - 8))
            fit = []
            for sh in range(-8, 9):
                a_, b_ = deck_rail[idx], head_rail[idx + sh]
                ok_ = ~np.isnan(a_) & ~np.isnan(b_)
                fit.append(np.corrcoef(a_[ok_], b_[ok_])[0, 1] if ok_.sum() > 15 else -1)
            sh = int(np.argmax(fit)) - 8
            rows = int(np.rint(-sh / nn[1]))
            if max(fit) > 0.4 and rows:
                peak = rail_pe[peak_at]
                band = ((heads == k) & (label >= 0) & (PE > peak - 16) & (PE < peak + 14))
                ys_, xs_ = np.nonzero(band)
                src_y = ys_ - rows
                good = (src_y >= 0) & (src_y < H)
                good[good] &= (heads[src_y[good], xs_[good]] == k) & (label[src_y[good], xs_[good]] >= 0)
                out_rgb[ys_[good], xs_[good]] = out_rgb[src_y[good], xs_[good]].copy()
                print(f'head {k} railing: {-sh:+d} px across onto the deck\'s (fit {max(fit):.2f}), '
                      f'{rows:+d} rows over {good.sum()} pixels')
            # With the far sidewalk under it, as wide as the column and half
            # as much again on the land side (the block runs on into the
            # tile beside it there).
            ys, xs = np.nonzero(column)
            more = (xs.max() - xs.min()) // 2 + 2
            lo_x, hi_x = (xs.min() - more, xs.max()) if side * step[0] < 0 else (xs.min(), xs.max() + more)
            cols = slice(max(lo_x, 0), min(hi_x + 1, W))
            column[:, cols] |= ((heads[:, cols] == k) & (label[:, cols] >= 0)
                                & (PE[:, cols] < targets[0] - 8) & (PE[:, cols] > targets[0] - 56))
            ys, xs = np.nonzero(column)

            # The source: the same place a whole number of cells toward the
            # deck (so the railing posts keep the deck's rhythm), past the
            # block; the deck as the capture shows it, taken back through
            # the heads' light, or the head's art where it is head.
            for n in range(30, 300, 30):
                sx, sy = xs - side * n * step[0], ys - side * n * step[1]
                ok = (sx >= 0) & (sx < W) & (sy >= 0) & (sy < H)
                ok[ok] &= ~column[sy[ok], sx[ok]]
                if ok.mean() > 0.98:
                    break
            cx, cy = sx.clip(0, W - 1), sy.clip(0, H - 1)
            own = (label[cy, cx] >= 0)[:, None]
            taken = np.where(own, out_rgb[cy, cx], art_for(shot[cy, cx]))
            # Below the railing the snow is the head's own, from the land
            # side (the deck's is smoother).
            below = PE[ys, xs] > rail_pe[peak_at] + 9
            for m_ in range(1, 60):
                lx, ly = xs + side * m_ * step[0], ys + side * m_ * step[1]
                lok = (lx >= 0) & (lx < W) & (ly >= 0) & (ly < H)
                lok[lok] &= ~column[ly[lok], lx[lok]]
                if not below.any() or lok[below].mean() > 0.98:
                    break
            lok[lok] &= (heads[ly[lok], lx[lok]] == k) & (label[ly[lok], lx[lok]] >= 0)
            land = below & lok
            taken[land] = out_rgb[ly[land], lx[land]]
            out_rgb[ys[ok], xs[ok]] = taken[ok]
            print(f'head {k} pillar top in {picture}: {ok.sum()} pixels from {n // 30} cell(s) toward the deck')

        # The near railing: where a head's shows (the deck's end piece hides
        # it on some), the HD art can draw it unlike the deck's (two thin
        # pale bars, posts missing). It takes the deck's a whole number of
        # cells on, from the joint to just short of the head's end post.
        pf = PE - targets[-1]
        pfi = np.floor(pf).astype(int)

        def deck_row(v):
            return lum[deck_along & (pfi == v)]
        peak = min(range(0, 30), key=lambda v: deck_row(v).mean())
        lo = peak
        while deck_row(lo - 1).std() > 22:
            lo -= 1
        hi = peak
        while deck_row(hi + 1).std() >= 12:
            hi += 1
        # The rail's rows (all of them taken) and the posts' below (only the
        # posts and their shadows, the snow between is the head's own).
        rail_bar = (pf >= lo) & (pf < peak + 6)
        rail_posts = (pf >= peak + 6) & (pf < hi + 1)
        seen_l = shown_as(out_rgb).mean(-1)
        # The deck's posts: one a cell, where its post rows are darkest.
        unit = float(np.hypot(*step))
        cell = 30 * unit
        on_posts = deck_along & rail_posts
        phase_bins = np.floor((AL[on_posts] % cell)).astype(int)
        n_bins = int(np.ceil(cell))
        dark_by = (np.bincount(phase_bins, (lum[on_posts] < 170).astype(float), n_bins)
                   / np.maximum(np.bincount(phase_bins, minlength=n_bins), 1))
        dark_by = np.convolve(np.r_[dark_by[-3:], dark_by, dark_by[:3]], np.ones(5) / 5, 'same')[3:-3]
        post_phase = float(np.argmax(dark_by)) + 0.5
        print(f'deck near railing: rows {lo}..{hi} past the road\'s edge line, posts at {post_phase:.1f} '
              f'+ n * {cell:.1f} along')
        for k in (1, 2):
            side = 1 if AL[heads == k].mean() > mid else -1
            mine = (heads == k) & (label >= 0)
            edge = AL[mine].min() if side > 0 else AL[mine].max()
            # Landward from the head's deck end in 4 px steps: how much of
            # the rail shows and how dark its darkest row is.
            bins = []
            for n_ in range(60):
                a_ = edge + side * 4 * n_
                m_ = mine & rail_bar & (np.abs(AL - (a_ + side * 2)) < 2)
                sh_ = m_ & shows
                rows_ = [seen_l[sh_ & (pfi == v)].mean() for v in range(lo, peak + 6)
                         if (sh_ & (pfi == v)).sum() >= 2]
                bins.append((a_, sh_.sum() / max(m_.sum(), 1), min(rows_) if rows_ else None))
            seen_bins = [b_ for b_ in bins if b_[1] > 0.5 and b_[2] is not None]
            if len(seen_bins) < 6:
                print(f'head {k} near railing: under the deck\'s end piece')
                continue
            # The rail's land end: where it stops being darker than snow.
            first = bins.index(seen_bins[0])
            land, gap = None, 0
            for a_, _f, v in bins[first:]:
                if v is not None and v < 175:
                    land, gap = a_, 0
                else:
                    gap += 1
                    if gap >= 2:
                        break
            # The end post: the dark run from there toward the deck.
            keep, run = 6, []
            for a_, _f, v in sorted(bins[first:], key=lambda b_: (land - b_[0]) * side):
                off = (land - a_) * side
                if off < 0:
                    continue
                if v is None or v >= 100:
                    if keep > 6 or off > 12:
                        break
                    continue
                keep = off + 6
                run.append(a_ + side * 2)
            end_post = float(np.mean(run)) if run else land
            seg = mine & (rail_bar | rail_posts) & ((land - AL) * side > keep)
            ys, xs = np.nonzero(seg)
            # Retail spaces a head's posts evenly from the deck's last post
            # to the end post (not a whole cell apart): the deck is taken
            # from as far on as puts one of its posts in the middle.
            last = post_phase + cell * (np.floor((edge - post_phase) / cell) if side > 0
                                        else np.ceil((edge - post_phase) / cell))
            gaps = max(1, int(np.rint(abs(end_post - last) / cell)))
            want = last + (end_post - last) * (gaps // 2) / gaps if gaps > 1 else None
            for q in range(1, 8):
                if want is None:
                    j = 30 * (q + 1)
                else:
                    j = int(np.rint((want - (last - side * cell * q)) * side / unit))
                sx, sy = xs - side * j * step[0], ys - side * j * step[1]
                ok = (sx >= 0) & (sx < W) & (sy >= 0) & (sy < H)
                ok[ok] &= deck_along[sy[ok], sx[ok]]
                if ok.mean() > 0.98:
                    break
            src = shot[sy.clip(0, H - 1), sx.clip(0, W - 1)]
            post = np.zeros((H, W), bool)
            dark_src = src.mean(-1) < 190
            post[ys[dark_src], xs[dark_src]] = True
            post = binary_dilation(post)
            use = ok & (rail_bar[ys, xs] | post[ys, xs])
            sv = use & shows[ys, xs]
            match = np.corrcoef(seen_l[ys[sv], xs[sv]], src[sv].mean(-1))[0, 1] if sv.sum() > 50 else 1.0
            if match >= RAIL_MATCH:
                print(f'head {k} near railing: like the deck\'s already (match {match:.2f})')
                continue
            out_rgb[ys[use], xs[use]] = art_for(src[use])
            print(f'head {k} near railing: {use.sum()} pixels from the deck {j * unit:.0f} px on (match was '
                  f'{match:.2f}); end post at {end_post:.0f}, deck\'s last post at {last:.0f}, '
                  f'a post put at {want if want is None else round(want)}')

    for i, (*_c, picture, X, Y) in enumerate(placed):
        a = arts[picture]
        h, w = a.shape[:2]
        m = (a[..., 3] > 128) & (label[Y:Y + h, X:X + w] == i)
        out = a.copy()
        out[m, :3] = np.clip(np.rint(out_rgb[Y:Y + h, X:X + w][m]), 0, 255).astype(np.uint8)
        assert (out[..., 3] == a[..., 3]).all()
        Image.fromarray(out).save(os.path.join(args.pack, 'terrain', picture))
    print(f'{len(placed)} head tiles repainted in {os.path.join(args.pack, "terrain")}')


if __name__ == '__main__':
    main()
