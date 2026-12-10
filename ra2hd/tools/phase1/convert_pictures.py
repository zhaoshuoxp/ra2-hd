#!/usr/bin/env python3
"""Phase 1 converter: RA2 HD SHP-member HD art -> VERA20K `Picture=` mod.

Input: an RA2 HD GameResources folder (the accepted v0.5 selection), whose
`hd-packs/*/*/manifest.json` and `environment-packs/<selected>/members/*/
manifest.json` describe HD frames of retail SHP members (schema v2: member
name + SHA-256, per-frame trim rectangle, 2X/4X atlas pages with a `base`
sRGB RGBA page and a `data` page: R = owner weight, G = remap shade 0-15).

Output: a VERA20K mod folder holding
- `artmd.ini`: the retail art INI with `Picture=` / `PictureSize=` added to
  every section whose SHP has HD art (docs/picture-model-art.md);
- `<NAME>.png`: an APNG, one frame per SHP frame on the SHP canvas at 2x.
  HD frames are baked from the highest-density page with a premultiplied box
  filter; frames without HD art (shadow halves, unauthored frames) are the
  native frame's palette colours, nearest-neighbour 2x;
- `<NAME>.mask.png`: same frames; red = owner weight, green = unlit,
  blue = explicit remap shade step * 16 + 8 (read by the phase-1 engine
  change; ignored by upstream VERA20K).

Simulation facts are kept: frame count = SHP frame count, canvas = SHP canvas.

Usage: convert_pictures.py --resources DIR --retail-art artmd.ini --out MODDIR
       [--retail-rules rulesmd.ini]
       [--theater TEMPERATE] [--asset BIN] [--cache DIR] [--jobs N] [--only NAME,...]
       [--scale 2|4]

Pages stored as `lossless-four-pixel-pool-v1` (RA2 HD's heavy building
members at 4x) are rebuilt to their virtual page first: the `map` page holds,
per 4x4 block, the index of its block in the `base` and `data` pools
(R | G << 8 | B << 16, pools laid out row by row).
"""
import os as _os, sys as _sys
_sys.path.insert(0, _os.path.join(_os.path.dirname(_os.path.abspath(__file__)), '..'))
import ra2hd_paths as P  # noqa: E402  paths from ra2hd/config.toml
import argparse
import concurrent.futures as cf
import glob
import hashlib
import json
import os
import re
import shutil
import struct
import subprocess
import sys

import numpy as np
from PIL import Image

THEATER_LETTER = {'TEMPERATE': 'T', 'SNOW': 'A', 'URBAN': 'U', 'NEWURBAN': 'N', 'DESERT': 'D', 'LUNAR': 'L'}
THEATER_EXT = {'TEMPERATE': 'tem', 'SNOW': 'sno', 'URBAN': 'urb', 'NEWURBAN': 'ubn', 'DESERT': 'des', 'LUNAR': 'lun'}
# Output pixels per game pixel: 2 for the mod folder, 4 for its `4x` folder
# (`--scale`; read from the environment so worker processes see it).
SCALE = int(os.environ.get('CONVERT_PICTURES_SCALE', '2'))


# ---------------------------------------------------------------- INI ------
def parse_ini(text):
    """Ordered sections: name -> (start line, end line, {key: value})."""
    lines = text.split('\n')
    sections, order, cur = {}, [], None
    for i, raw in enumerate(lines):
        line = raw.split(';', 1)[0].strip()
        m = re.match(r'^\[([^\]]+)\]', line)
        if m:
            if cur:
                sections[cur][1] = i
            cur = m.group(1).strip()
            if cur not in sections:
                sections[cur] = [i, len(lines), {}]
                order.append(cur)
            continue
        if cur and '=' in line:
            k, v = line.split('=', 1)
            sections[cur][2].setdefault(k.strip().lower(), v.strip())
    if cur:
        sections[cur][1] = len(lines)
    return lines, sections, order


def yes(v):
    return (v or '').strip().lower()[:1] in ('y', 't', '1')


def takes_letter(upper):
    return len(upper) >= 2 and upper[0] in 'GNCY' and upper[1] in 'AT'


def sub_letter(upper, letter):
    return upper if len(upper) < 2 else upper[0] + letter + upper[2:]


def picture_candidates(entry, image, theater):
    """Mirror of ArtRegistry::picture_candidates for decl.file = IMAGE.png."""
    upper = image.upper()
    theater_flag, new_theater = yes(entry.get('theater')), yes(entry.get('newtheater'))
    if theater_flag and not new_theater:
        return [f'{upper}.{THEATER_EXT[theater]}.png', f'{upper}.png']
    if not new_theater:
        return [f'{upper}.png']
    first = sub_letter(upper, THEATER_LETTER[theater]) if takes_letter(upper) else upper
    out = [f'{first}.png', f'{sub_letter(upper, "G")}.png']
    return list(dict.fromkeys(out))


def member_of(candidate):
    stem = candidate[:-4].lower()  # drop .png
    return stem if re.search(r'\.(tem|sno|urb|ubn|des|lun)$', stem) else stem + '.shp'


# ---------------------------------------------------------------- SHP ------
def decode_shp(data):
    _zero, cw, ch, count = struct.unpack_from('<HHHH', data, 0)
    frames = []
    for i in range(count):
        x, y, w, h, flags, _r, _g, _b, _a, _res, off = struct.unpack_from('<HHHHIBBBBII', data, 8 + i * 24)
        if w == 0 or h == 0 or off == 0:
            frames.append((x, y, w, h, None))
            continue
        if flags & 2:
            out, p = bytearray(), off
            for _ in range(h):
                length = struct.unpack_from('<H', data, p)[0]
                end, p, row = p + length, p + 2, bytearray()
                while p < end:
                    v = data[p]
                    p += 1
                    if v == 0:
                        row.extend(b'\0' * data[p])
                        p += 1
                    else:
                        row.append(v)
                out.extend((row + b'\0' * w)[:w])
                p = end
            frames.append((x, y, w, h, bytes(out)))
        else:
            frames.append((x, y, w, h, bytes(data[off:off + w * h])))
    return (cw, ch), frames


def load_palette(path):
    raw = open(path, 'rb').read()[:768]
    pal = np.frombuffer(raw, dtype=np.uint8).reshape(256, 3).astype(np.uint32) * 255 // 63
    return pal.astype(np.uint8)


class Retail:
    def __init__(self, asset, cache, theater):
        self.asset, self.cache, self.theater = asset, cache, theater
        self.repo = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(asset))))
        os.makedirs(cache, exist_ok=True)

    def _run(self, *args):
        r = subprocess.run([self.asset, *args, '--theater', THEATER_EXT[self.theater]],
                           capture_output=True, text=True, cwd=self.repo)
        try:
            return json.loads(r.stdout)
        except Exception:
            return {'error': r.stdout[-300:] + r.stderr[-300:]}

    def file(self, name):
        path = os.path.join(self.cache, name.lower())
        if not os.path.exists(path):
            tmp = os.path.join(self.cache, '_tmp_' + name.lower())
            shutil.rmtree(tmp, ignore_errors=True)
            got = self._run('extract', name, '--out', tmp)
            if 'path' not in got:
                return None
            shutil.move(got['path'], path)
            shutil.rmtree(tmp, ignore_errors=True)
        return path

    def palette_name(self, member):
        got = self._run('palette-for', member)
        return (got.get('chosen') or {}).get('name')


# ------------------------------------------------------------- frames ------
def premul_box(rgba, factor):
    """Box-filter a straight-RGBA float array by an integer factor, premultiplied."""
    h, w = rgba.shape[:2]
    h2, w2 = h // factor, w // factor
    a = rgba[:h2 * factor, :w2 * factor]
    p = a.copy()
    p[..., :3] *= p[..., 3:4]
    p = p.reshape(h2, factor, w2, factor, 4).mean(axis=(1, 3))
    alpha = p[..., 3:4]
    out = p.copy()
    out[..., :3] = np.where(alpha > 1e-6, p[..., :3] / np.maximum(alpha, 1e-6), 0)
    return out


def page_path(member_dir, page_file, density, page_id=None, role=None):
    cands = [os.path.join(member_dir, page_file), os.path.join(member_dir, str(density), page_file)]
    if page_id and role:
        cands.append(os.path.join(member_dir, str(density), page_id, f'{role}.png'))
    for cand in cands:
        if os.path.exists(cand):
            return cand
    hits = glob.glob(os.path.join(member_dir, '**', os.path.basename(page_file)), recursive=True)
    if hits:
        return hits[0]
    raise FileNotFoundError(f'page {page_file} not under {member_dir}')


def load_page(mdir, page, density, storage):
    """A variant page's base (RGBA floats 0-1) and data (RGBA bytes),
    rebuilt from its block pools when stored as four-pixel pools."""
    def read(role):
        path = page_path(mdir, page[role], density, page['id'], role)
        return np.asarray(Image.open(path).convert('RGBA'))
    base, dat = read('base'), read('data')
    if storage == 'lossless-four-pixel-pool-v1':
        lookup = read('map').astype(np.int64)
        index = lookup[..., 0] | lookup[..., 1] << 8 | lookup[..., 2] << 16
        rows, columns = index.shape
        pool_columns = base.shape[1] // 4

        def unpool(pool):
            blocks = pool.reshape(-1, 4, pool_columns, 4, 4).transpose(0, 2, 1, 3, 4).reshape(-1, 4, 4, 4)
            return blocks[index].transpose(0, 2, 1, 3, 4).reshape(rows * 4, columns * 4, 4)
        base, dat = unpool(base), unpool(dat)
        assert [base.shape[1], base.shape[0]] == page['virtualSize'], page['virtualSize']
    elif storage:
        raise ValueError(f'page storage {storage} unknown')
    return base.astype(np.float64) / 255, dat


def convert_member(job):
    """Convert one SHP member; a failure is reported, not raised."""
    try:
        return _convert_member(job)
    except Exception as error:  # noqa: BLE001 - reported per member
        return {'member': job['member'], 'error': f'{type(error).__name__}: {error}', 'frames': 0,
                'hd_frames': 0, 'files': []}


def _convert_member(job):
    m, mdir, member, shp_path, pal_path, out_dir, names = (
        job['manifest'], job['dir'], job['member'], job['shp'], job['palette'], job['out'], job['names'])
    data = open(shp_path, 'rb').read()
    (cw, ch), frames = decode_shp(data)
    pal = load_palette(pal_path)
    variant = max(m['variants'], key=lambda v: v['density'])
    d = variant['density']
    factor = d // SCALE
    hd = {f['nativeFrame']: f for f in variant['frames']}
    logical = {f['nativeFrame']: f for f in m['logical']['frames']}
    pages = {}
    W, H = cw * SCALE, ch * SCALE
    colour_frames, mask_frames = [], []
    used_hd = 0
    for n, (x, y, w, h, idx) in enumerate(frames):
        colour = np.zeros((H, W, 4), dtype=np.float64)
        mask = np.zeros((H, W, 3), dtype=np.uint8)
        f, lg = hd.get(n), logical.get(n)
        if f and lg and not lg.get('empty') and idx is not None:
            if f['page'] not in pages:
                page = next(p for p in variant['pages'] if p['id'] == f['page'])
                pages[f['page']] = load_page(mdir, page, d, variant.get('storage'))
            base, dat = pages[f['page']]
            rx, ry, rw, rh = f.get('contentRect') or f['sampleRect']
            tw, th = lg['trimSize']
            ox, oy = lg['trimOrigin']
            # The trimmed frame at density d; bake to 2x. A content rectangle
            # smaller than trim * density (or clipped by the page) is padded
            # with transparent texels.
            want_w, want_h = tw * SCALE, th * SCALE
            crop = np.zeros((want_h * factor, want_w * factor, 4))
            dcrop = np.zeros((want_h * factor, want_w * factor, 4))
            src = base[ry:ry + min(rh, want_h * factor), rx:rx + min(rw, want_w * factor)]
            dsrc = dat[ry:ry + src.shape[0], rx:rx + src.shape[1]].astype(np.float64) / 255
            crop[:src.shape[0], :src.shape[1]] = src
            dcrop[:dsrc.shape[0], :dsrc.shape[1]] = dsrc
            baked = premul_box(crop, factor)
            dbaked = dcrop.reshape(want_h, factor, want_w, factor, 4).mean(axis=(1, 3))
            bh, bw = baked.shape[:2]
            X, Y = ox * SCALE, oy * SCALE
            colour[Y:Y + bh, X:X + bw] = baked
            weight = np.clip(dbaked[..., 0], 0, 1)
            shade = np.clip(np.round(dbaked[..., 1] * 255), 0, 15)
            mask[Y:Y + bh, X:X + bw, 0] = np.round(weight * 255).astype(np.uint8)
            mask[Y:Y + bh, X:X + bw, 2] = np.where(weight > 0, shade * 16 + 8, 0).astype(np.uint8)
            used_hd += 1
        elif idx is not None:
            ind = np.frombuffer(idx, dtype=np.uint8).reshape(h, w)
            rgb = pal[ind].astype(np.float64) / 255
            alpha = (ind != 0).astype(np.float64)
            tile = np.dstack([rgb, alpha]).repeat(SCALE, 0).repeat(SCALE, 1)
            X, Y = x * SCALE, y * SCALE
            colour[Y:Y + h * SCALE, X:X + w * SCALE] = tile
            house = ((ind >= 16) & (ind < 32)).repeat(SCALE, 0).repeat(SCALE, 1)
            step = ((ind.astype(np.int32) - 16).clip(0, 15) * 16 + 8).repeat(SCALE, 0).repeat(SCALE, 1)
            mask[Y:Y + h * SCALE, X:X + w * SCALE, 0] = np.where(house, 255, 0)
            mask[Y:Y + h * SCALE, X:X + w * SCALE, 2] = np.where(house, step, 0)
        c8 = (np.clip(colour, 0, 1) * 255 + 0.5).astype(np.uint8)
        colour_frames.append(Image.fromarray(c8, 'RGBA'))
        mask_frames.append(Image.fromarray(mask, 'RGB'))
    # Shadow halves (frames N/2..N-1 pair with bodies 0..N/2-1, when RA2 HD
    # authors only the first half) stay native. Where the HD body is inset
    # from the native silhouette next to the shadow, ground would show
    # between them: such pixels join the shadow (RA2 HD's shadow shader
    # covers them by reconstructing the native contour).
    half = len(frames) // 2
    if len(m['logical']['frames']) * 2 == len(frames):
        for n in range(half):
            s_idx = n + half
            if n not in hd or s_idx in hd or frames[n][4] is None or frames[s_idx][4] is None:
                continue
            body_native = native_cover(frames[n], W, H)
            shadow = native_cover(frames[s_idx], W, H)
            body_hd = np.asarray(colour_frames[n])[..., 3] >= 128
            # Grow the native shadow by one 2x pixel (RA2 HD reconstructs the
            # shadow contour with a B-spline, about half a native pixel), and
            # fill the inset band up to 6 pixels from it.
            gap = body_native & ~body_hd & dilate(shadow, 6)
            grown = dilate(shadow, 1) & ~body_hd
            fill = gap | grown
            if fill.any():
                sh = np.array(colour_frames[s_idx])
                sh[fill] = [0, 0, 0, 255]
                colour_frames[s_idx] = Image.fromarray(sh, 'RGBA')
    written = []
    for name in names:
        path = os.path.join(out_dir, name)
        save_apng(colour_frames, path)
        save_apng(mask_frames, path[:-4] + '.mask.png')
        written.append(name)
    return {'member': member, 'frames': len(frames), 'hd_frames': used_hd, 'canvas': [cw, ch],
            'files': written}


def _chunk(kind, payload):
    import zlib
    body = kind + payload
    return struct.pack('>I', len(payload)) + body + struct.pack('>I', zlib.crc32(body) & 0xFFFFFFFF)


def native_cover(frame, W, H):
    """A native SHP frame's drawn pixels on the 2x canvas."""
    x, y, w, h, idx = frame
    out = np.zeros((H, W), bool)
    if idx is None:
        return out
    ind = (np.frombuffer(idx, dtype=np.uint8).reshape(h, w) != 0).repeat(SCALE, 0).repeat(SCALE, 1)
    out[y * SCALE:y * SCALE + h * SCALE, x * SCALE:x * SCALE + w * SCALE] = ind
    return out


def dilate(mask, radius):
    out = mask.copy()
    for dy in range(-radius, radius + 1):
        for dx in range(-radius, radius + 1):
            if dx * dx + dy * dy > radius * radius:
                continue
            out |= np.roll(np.roll(mask, dy, 0), dx, 1)
    return out


def save_apng(frames, path):
    """Write `frames` as an APNG, every frame its own (see `apng_frames`:
    content-rectangle frames, RGBA pictures and masks)."""
    from apng_frames import save_apng as write
    write(frames, path)


# Anim keys whose first frame RA2 HD shows over a retained-idle completion
# frame, in draw order after the bib and the body.
COMPLETION_ANIMS = ('activeanim', 'activeanimtwo', 'activeanimthree', 'activeanimfour',
                    'idleanim', 'superanim')


def compose_completion(out_dir, mk_name, layers):
    """Fill the last body frame of a buildup picture whose manifest has
    `paintedBuildup.completionPresentation = retained-idle-v1`. RA2 HD leaves
    that frame blank and, while the buildup shows it, draws the building's
    idle art instead (body, bib, first frame of its idle and active anims:
    `BuildingConstructionCompletion.ts`); VERA draws the buildup frame, so
    the frame gets that art baked in. `layers` are picture names in draw
    order; canvases are centred on each other, as SHP frames are drawn.
    Returns the frame filled, or None when it is not blank."""
    from apng_frames import read_apng
    path = os.path.join(out_dir, mk_name)
    colours = read_apng(path)
    masks = read_apng(path[:-4] + '.mask.png')
    last = len(colours) // 2 - 1
    target = colours[last]
    if (target[..., 3] > 0).mean() > 0.001:
        return None
    H, W = target.shape[:2]
    colour = np.zeros((H, W, 4))
    mask = np.zeros((H, W, 4), np.uint8)
    for name in layers:
        src = os.path.join(out_dir, name)
        if not os.path.exists(src):
            continue
        c = read_apng(src)[0].astype(np.float64) / 255
        m = read_apng(src[:-4] + '.mask.png')[0]
        h, w = c.shape[:2]
        # Centre the layer canvas on the buildup canvas, clipped to it.
        dy, dx = (H - h) // 2, (W - w) // 2
        ys, xs = slice(max(0, dy), min(H, dy + h)), slice(max(0, dx), min(W, dx + w))
        cy, cx = slice(ys.start - dy, ys.stop - dy), slice(xs.start - dx, xs.stop - dx)
        a = c[cy, cx, 3:]
        colour[ys, xs, :3] = c[cy, cx, :3] * a + colour[ys, xs, :3] * (1 - a)
        colour[ys, xs, 3:] = a + colour[ys, xs, 3:] * (1 - a)
        on = a[..., 0] >= 0.5
        mask[ys, xs][on] = m[cy, cx][on]
    if not (colour[..., 3] > 0).any():
        return None
    # Pictures are straight alpha: un-premultiply the composed colour.
    alpha = colour[..., 3:]
    colour[..., :3] = np.where(alpha > 0, colour[..., :3] / np.maximum(alpha, 1e-6), 0)
    colours[last] = (np.clip(colour, 0, 1) * 255 + 0.5).astype(np.uint8)
    masks[last] = mask
    save_apng([Image.fromarray(f) for f in colours], path)
    save_apng([Image.fromarray(f) for f in masks], path[:-4] + '.mask.png')
    return last


# --------------------------------------------------------------- main ------
def collect_manifests(resources, theater):
    found = {}
    sel_paths = glob.glob(os.path.join(resources, 'hd-packs', '*', '*', 'manifest.json'))
    env_sel = os.path.join(resources, 'environment-selection.json') if theater == 'TEMPERATE' else \
        os.path.join(resources, f'environment-{theater.lower()}-selection.json')
    if os.path.exists(env_sel):
        rev = json.load(open(env_sel)).get('revision')
        sel_paths += glob.glob(os.path.join(resources, 'environment-packs', rev, 'members', '*', 'manifest.json'))
    for path in sorted(sel_paths):
        try:
            m = json.load(open(path))
        except Exception:
            continue
        s = m.get('source') or {}
        if s.get('kind') != 'resolved-shp-member' or s.get('theater') not in (theater, None) or not m.get('variants'):
            continue
        key = s['member'].lower()
        # Several RA2 HD packs can describe one retail member (owner variants);
        # keep the first in path order and report the others.
        found.setdefault(key, []).append((path, m))
    return found


def match_member(member_sections, manifests, entry, section, image, shp_name, theater):
    """Record which member `section` loads for `shp_name`, and the picture
    file name VERA looks up for it. The picture lookup follows
    `picture_candidates`; a building body or buildup whose section lacks
    NewTheater= still loads its SHP by the building names (theater letter,
    then G: `building_shp_names`), so its picture takes the literal name."""
    cands = picture_candidates(entry, shp_name, theater)
    for cand in cands:
        mem = member_of(cand)
        if mem in manifests:
            member_sections.setdefault(mem, []).append((section, image, cand))
            return
    upper = shp_name.upper()
    building = [sub_letter(upper, THEATER_LETTER[theater]) if takes_letter(upper) else upper,
                sub_letter(upper, 'G')]
    for name in building:
        mem = name.lower() + '.shp'
        if mem in manifests:
            member_sections.setdefault(mem, []).append((section, image, cands[0]))
            return


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--resources', required=True)
    ap.add_argument('--retail-art', required=True)
    ap.add_argument('--retail-rules', help='rules INI, for building roles at a buildup end')
    ap.add_argument('--out', required=True)
    ap.add_argument('--theater', default='TEMPERATE')
    ap.add_argument('--asset', default=P.asset())
    ap.add_argument('--cache', default=P.work('phase1', 'work', 'retail-cache'))
    ap.add_argument('--jobs', type=int, default=os.cpu_count())
    ap.add_argument('--only', default='')
    ap.add_argument('--scale', type=int, choices=(2, 4))
    a = ap.parse_args()
    if a.scale and a.scale != SCALE:
        # Re-run with the scale in the environment, for the worker processes.
        os.environ['CONVERT_PICTURES_SCALE'] = str(a.scale)
        os.execv(sys.executable, [sys.executable, *sys.argv])
    os.makedirs(a.out, exist_ok=True)
    retail = Retail(a.asset, a.cache, a.theater)
    manifests = collect_manifests(a.resources, a.theater)
    text = open(a.retail_art, 'rb').read().decode('latin-1')
    lines, sections, order = parse_ini(text)

    # Which art sections reach which member, by VERA's picture lookup.
    member_sections = {}
    for name in order:
        entry = sections[name][2]
        if not entry:
            continue  # empty retail sections must stay empty (picture-model-art.md)
        image = entry.get('image', name)
        match_member(member_sections, manifests, entry, name, image, image, a.theater)
        for key in ('buildup', 'bibshape', 'deployinganim', 'roofdeployinganim',
                    'underdooranim', 'underroofdooranim'):
            if entry.get(key):
                match_member(member_sections, manifests, entry, name, None, entry[key], a.theater)
    only = {x.strip().lower() for x in a.only.split(',') if x.strip()}
    jobs, skipped, declared = [], [], {}
    palettes = {}
    for mem, pairs in sorted(member_sections.items()):
        if only and mem not in only:
            continue
        shp = retail.file(mem)
        if not shp:
            skipped.append((mem, 'retail file not found'))
            continue
        digest = hashlib.sha256(open(shp, 'rb').read()).hexdigest()
        matching = [(p, mm) for p, mm in manifests[mem] if mm['source']['sha256'] == digest]
        if not matching:
            skipped.append((mem, 'retail SHA-256 differs from every RA2 HD source'))
            continue
        path, m = matching[0]
        pal_name = retail.palette_name(mem) or 'unittem.pal'
        if pal_name not in palettes:
            palettes[pal_name] = retail.file(pal_name)
        if not palettes[pal_name]:
            skipped.append((mem, f'palette {pal_name} not found'))
            continue
        names = sorted({cand for _s, _i, cand in pairs})
        jobs.append({'manifest': m, 'dir': os.path.dirname(path), 'member': mem, 'shp': shp,
                     'palette': palettes[pal_name], 'out': a.out, 'names': names})
        (_cw, _ch) = struct.unpack_from('<HHHH', open(shp, 'rb').read(), 0)[1:3]
        for sec, image, _cand in pairs:
            if image is not None:
                declared[sec] = (image, (_cw, _ch))
    results = []
    with cf.ProcessPoolExecutor(max_workers=a.jobs) as pool:
        for r in pool.map(convert_member, jobs):
            results.append(r)

    # Retained-idle completion frames (see `compose_completion`).
    picture_of = {sec: cand for pairs in member_sections.values() for sec, image, cand in pairs
                  if image is not None}
    # RA2 HD shows only a refinery's first active anim at completion.
    refineries = set()
    if a.retail_rules:
        _l, rules, _o = parse_ini(open(a.retail_rules, 'rb').read().decode('latin-1'))
        refineries = {r[2].get('image', name).upper() for name, r in rules.items()
                      if yes(r[2].get('refinery'))}
    completions = []
    for job in jobs:
        if job['manifest'].get('paintedBuildup', {}).get('completionPresentation') != 'retained-idle-v1':
            continue
        for sec, image, cand in member_sections[job['member']]:
            if image is not None or cand not in job['names']:
                continue
            entry = sections[sec][2]
            # The bib is matched like the buildup (no image): its member is
            # the BibShape= name, up to the theater letter (second letter).
            bib = (entry.get('bibshape') or '').lower()
            bibs = [c for mem, pairs in member_sections.items() if bib and mem[:1] + mem[2:-4] == bib[:1] + bib[2:]
                    for s2, i2, c in pairs if s2 == sec and i2 is None]
            layers = bibs[:1] + [picture_of.get(sec)]
            anims = [k for k in COMPLETION_ANIMS if entry.get(k)]
            if sec.upper() in refineries:
                anims = anims[:1]  # the other active anims are ore levels
            layers += [picture_of.get(entry[k]) for k in anims]
            layers = [x for x in layers if x]
            filled = compose_completion(a.out, cand, layers)
            completions.append({'picture': cand, 'frame': filled, 'layers': layers})

    # artmd.ini: retail plus Picture=/PictureSize= in every matched section.
    inserts = {}
    for sec, (image, (cw, ch)) in declared.items():
        start, _end, entry = sections[sec]
        if 'picture' in entry:
            continue
        inserts[start] = [f'Picture={image.upper()}.png', f'PictureSize={cw},{ch}']
    out_lines = []
    for i, line in enumerate(lines):
        out_lines.append(line)
        if i in inserts:
            out_lines.extend(inserts[i])
    open(os.path.join(a.out, 'artmd.ini'), 'wb').write('\n'.join(out_lines).encode('latin-1'))
    unmatched = sorted(set(manifests) - set(member_sections))
    report = {'theater': a.theater, 'manifests': len(manifests), 'matched_members': len(member_sections),
              'converted': len(results), 'sections_declared': len(declared),
              'hd_frames': sum(r['hd_frames'] for r in results),
              'frames': sum(r['frames'] for r in results),
              'skipped': skipped + [(r['member'], r['error']) for r in results if 'error' in r],
              'unmatched_members': unmatched,
              'duplicate_sources': {k: [p for p, _ in v] for k, v in manifests.items() if len(v) > 1},
              'completions': completions,
              'results': results}
    json.dump(report, open(os.path.join(a.out, 'conversion-report.json'), 'w'), indent=1)
    print(json.dumps({k: (v if not isinstance(v, (list, dict)) else len(v)) for k, v in report.items()}))


if __name__ == '__main__':
    sys.exit(main())
