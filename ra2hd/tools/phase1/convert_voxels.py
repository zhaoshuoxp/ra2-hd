#!/usr/bin/env python3
"""Phase 1 converter: RA2 HD 8-heading voxel art -> VERA20K voxel pictures.

RA2 HD draws a voxel unit's body, turret and barrel from pre-rendered
sprites at 8 headings (`unit-vxl-family-v1`, 4X base/data pages) and rotates
the nearest heading's sprite by the remaining yaw (`componentPose`).
VERA20K's voxel pictures (docs/hd-art.md, "Voxel pictures") want 32 frames
at 4 pixels per game pixel, frame 0 pointing up the screen and each next
frame 11.25 degrees clockwise, centred on the model's draw point: one
picture for the body, one for the turret with its barrel.

The 24 headings between authored ones are made here by the same correction
RA2 HD applies at run time, baked: the nearest authored sprite is rotated by
the remaining yaw in the ground plane, projected isometrically (an affine
map about the draw point). Owner colour comes from the data page (red =
weight, blue = shade step, as the Picture= converter writes).

Building guns (the Patriot's SAM, FLAKTUR, GTGCANTUR with GTGCANBARL, ...)
come from RA2 HD's building turret packs (`hd-packs/<family>/<rev>/turret/`
or `turrets/<density>/`, 8 headings with a 1-byte mask each) and are baked
the same way, keyed by the VXL images the building draw loads. A gun whose
VXL is already a unit's picture (YAREFN's smintur.vxl) is skipped.

Files: `<pack>/voxels/<hash>.png` and `.mask.png`, hash = FNV-1a 64 of the
body VXL bytes, or of the turret's followed by the barrel's.

A type with `TurretCount=` picks between numbered turrets (`<stem>tur.vxl`,
`<stem>tur1.vxl`, ...): the Prism Tank `SREF` while it recharges after a shot,
the IFV `FV` by its passenger. Each is a picture of its own; the engine draws
the whole unit from its voxels while the current turret has none.

Usage: convert_voxels.py --resources DIR --pack DIR [--theater TEMPERATE]
       [--only ID,...] [--append]

`--append` (phase 3, W5) adds the families converted to the pack's
`voxel-report.json` instead of rewriting it, and leaves the Rhino and the
building guns: for the families RA2 HD tagged with another theater
(urban, new urban and snow civilian and campaign vehicles), run once per
theater with `--only`.
"""
import os as _os, sys as _sys
_sys.path.insert(0, _os.path.join(_os.path.dirname(_os.path.abspath(__file__)), '..'))
import ra2hd_paths as P  # noqa: E402  paths from ra2hd/config.toml
import argparse
import glob
import hashlib
import json
import math
import os
import re
import sys

import numpy as np
from PIL import Image

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from convert_pictures import Retail, save_apng  # noqa: E402

FRAMES = 32
SCALE = 4
STEP = 360.0 / FRAMES
GUN_PART = re.compile(r'(?:tur|barl)\d*\.vxl$')


def fnv1a64(chunks):
    h = 0xcbf29ce484222325
    for data in chunks:
        for b in data:
            h ^= b
            h = (h * 0x100000001b3) & 0xFFFFFFFFFFFFFFFF
    return h


def vera_frame_of_heading(heading):
    """RA2 HD heading 0 points up-right (VERA frame 4); +45 turns counter-
    clockwise on screen, VERA frames turn clockwise."""
    return int(round(4 - heading / STEP)) % FRAMES


def ground_rotation(delta_deg, sign):
    """Screen-space affine (image x right, y down) of the authored sprite,
    taken as a camera-facing plane through the draw point, turned by delta
    about the world's vertical axis and projected again, as RA2 HD's
    `componentPose` turns its sprite plane. The camera looks down at 30
    degrees (Coords.ISO_CAMERA_ALPHA)."""
    a = math.radians(delta_deg) * sign
    s_alpha, c_alpha = math.sin(math.pi / 6), math.cos(math.pi / 6)
    return np.array([[math.cos(a), s_alpha * math.sin(a)],
                     [-s_alpha * math.sin(a), c_alpha ** 2 + s_alpha ** 2 * math.cos(a)]])


def warp(img, matrix, center):
    """Apply `matrix` about `center` to an RGBA float image (premultiplied)."""
    inv = np.linalg.inv(matrix)
    cx, cy = center
    # PIL affine maps output -> input: in = inv @ (out - c) + c
    a, b = inv[0]
    d, e = inv[1]
    c = cx - a * cx - b * cy
    f = cy - d * cx - e * cy
    out = []
    for ch in range(img.shape[2]):
        band = Image.fromarray(img[..., ch].astype(np.float32), 'F')
        band = band.transform(band.size, Image.AFFINE, (a, b, c, d, e, f), resample=Image.BILINEAR)
        out.append(np.asarray(band))
    return np.stack(out, axis=-1)


def part_layers(family_dir, part):
    """Per authored heading: (premultiplied RGBA, data RGBA) at 4x and the
    sprite's top-left in game pixels relative to the origin."""
    base = np.asarray(Image.open(os.path.join(family_dir, part['files']['base']['file'])).convert('RGBA')).astype(np.float64) / 255
    data = np.asarray(Image.open(os.path.join(family_dir, part['files']['data']['file'])).convert('RGBA')).astype(np.float64) / 255
    layers = {}
    for f in part['frames']:
        x, y, w, h = (int(round(v)) for v in f['rect'])
        lw, lh = f['logicalSize']
        tw, th = max(1, round(lw * SCALE)), max(1, round(lh * SCALE))
        rgba = Image.fromarray((base[y:y + h, x:x + w] * 255).astype(np.uint8), 'RGBA').resize((tw, th), Image.LANCZOS)
        dat = Image.fromarray((data[y:y + h, x:x + w] * 255).astype(np.uint8), 'RGBA').resize((tw, th), Image.BILINEAR)
        p = np.asarray(rgba).astype(np.float64) / 255
        p[..., :3] *= p[..., 3:4]
        layers[int(round(f['heading'])) % 360] = (p, np.asarray(dat).astype(np.float64) / 255, f['offset'])
    return layers


def compose(parts_layers, heading, side):
    """All layers of `parts_layers` at authored `heading` on a side x side
    canvas (4x), origin at the centre. Returns premultiplied colour, weight
    and shade planes."""
    colour = np.zeros((side, side, 4))
    weight = np.zeros((side, side))
    shade = np.zeros((side, side))
    c = side / 2
    for layers in parts_layers:
        p, d, off = layers[heading]
        x0, y0 = int(round(c + off[0] * SCALE)), int(round(c + off[1] * SCALE))
        h, w = p.shape[:2]
        xs, ys = max(0, x0), max(0, y0)
        xe, ye = min(side, x0 + w), min(side, y0 + h)
        if xe <= xs or ye <= ys:
            continue
        src = p[ys - y0:ye - y0, xs - x0:xe - x0]
        dsrc = d[ys - y0:ye - y0, xs - x0:xe - x0]
        a = src[..., 3:4]
        colour[ys:ye, xs:xe] = src + colour[ys:ye, xs:xe] * (1 - a)
        cover = a[..., 0]
        weight[ys:ye, xs:xe] = dsrc[..., 0] * cover + weight[ys:ye, xs:xe] * (1 - cover)
        shade[ys:ye, xs:xe] = np.round(dsrc[..., 1] * 255) * cover + shade[ys:ye, xs:xe] * (1 - cover)
    return colour, weight, shade


def ra2hd_heading(direction):
    """RA2 HD's authored heading for a facing in degrees (rhino/contract.ts
    `heading`): the nearest multiple of 45, switching at +-22.5."""
    return int(((direction % 360) + 22.5) // 45) % 8 * 45


def frames_for(parts_layers, side, sign):
    """The 32 VERA frames, each RA2 HD's own authored heading for that facing
    (owner decision 2026-12-03: keep RA2 HD's 8-heading look, no synthesized
    rotation). `sign` is unused."""
    base = {h: compose(parts_layers, h, side) for h in sorted(parts_layers[0])}
    out = []
    for f in range(FRAMES):
        direction = ((4 - f) * STEP) % 360
        out.append(base[ra2hd_heading(direction)])
    return out


def to_images(frames):
    colour_imgs, mask_imgs = [], []
    for colour, weight, shade in frames:
        a = np.clip(colour[..., 3:4], 0, 1)
        straight = np.where(a > 1e-6, colour[..., :3] / np.maximum(a, 1e-6), 0)
        rgba = np.dstack([np.clip(straight, 0, 1), a])
        colour_imgs.append(Image.fromarray((rgba * 255 + 0.5).astype(np.uint8), 'RGBA'))
        cover = np.maximum(a[..., 0], 1e-6)
        w = np.clip(weight / cover, 0, 1) * (a[..., 0] > 0)
        s = np.clip(np.round(shade / cover), 0, 15)
        mask = np.zeros(weight.shape + (3,), np.uint8)
        mask[..., 0] = (w * 255 + 0.5).astype(np.uint8)
        mask[..., 2] = np.where(w > 0, s * 16 + 8, 0).astype(np.uint8)
        mask_imgs.append(Image.fromarray(mask, 'RGB'))
    return colour_imgs, mask_imgs


def calibrate(parts_layers, side):
    """Pick the rotation sign whose 4-step (45 degree) synthesis of one
    authored heading best matches the next authored heading."""
    hs = sorted(parts_layers[0])
    if len(hs) < 2:
        return 1, None
    scores = {}
    for sign in (1, -1):
        err = 0.0
        for h in hs[:4]:
            nxt = (h + 45) % 360
            if nxt not in parts_layers[0]:
                continue
            colour, _w, _s = compose(parts_layers, h, side)
            target, _tw, _ts = compose(parts_layers, nxt, side)
            steps = (vera_frame_of_heading(nxt) - vera_frame_of_heading(h) + 16) % 32 - 16
            warped = warp(colour, ground_rotation(steps * STEP, sign), (side / 2, side / 2))
            err += float(((warped[..., 3] - target[..., 3]) ** 2).mean())
        scores[sign] = err
    return min(scores, key=scores.get), scores


def rhino_layers(pack_dir, manifest, part):
    """RA2 HD's dedicated Rhino pack (`rhino-authored`): per heading a
    `size` RGBA picture at 4x and a raw one-byte-per-pixel owner mask,
    registered as [w, h, left, top] in game pixels from the draw point."""
    w, h = manifest['size']
    _gw, _gh, left, top = manifest['registration']
    layers = {}
    for heading in range(0, 360, 45):
        rgba = np.asarray(Image.open(os.path.join(pack_dir, f'{part}-{heading}.png')).convert('RGBA')).astype(np.float64) / 255
        rgba[..., :3] *= rgba[..., 3:4]
        raw = np.fromfile(os.path.join(pack_dir, f'{part}-{heading}.mask'), np.uint8).reshape(h, w)
        data = np.zeros((h, w, 4))
        data[..., 0] = raw / 255.0
        layers[heading] = (rgba, data, [left, top])
    return layers


def convert_rhino(path, retail, out_dir, report):
    m = json.load(open(path))
    pack_dir = os.path.dirname(path)
    stem = m['unit'].lower()
    for members, part in (([f'{stem}.vxl'], 'body'), ([f'{stem}tur.vxl', f'{stem}barl.vxl'], 'turret')):
        blobs = []
        for mem in members:
            data = open(retail.file(mem), 'rb').read()
            if m['sources'].get(mem) and hashlib.sha256(data).hexdigest() != m['sources'][mem]:
                raise ValueError(f'{mem}: retail SHA-256 differs')
            blobs.append(data)
        layers = [rhino_layers(pack_dir, m, part)]
        w, h = m['size']
        _gw, _gh, left, top = m['registration']
        extent = max(abs(left), abs(top), left + w / SCALE, top + h / SCALE) * SCALE
        side = int(math.ceil(extent * 2 / SCALE)) * SCALE + 8
        colours, masks = to_images(frames_for(layers, side, 1))
        key = f'{fnv1a64(blobs):016x}'
        save_apng(colours, os.path.join(out_dir, key + '.png'))
        save_apng(masks, os.path.join(out_dir, key + '.mask.png'))
        report['converted'].append({'identity': m['unit'], 'members': members, 'hash': key, 'side': side,
                                    'source': 'rhino-authored'})


def turret_family_layers(pack_dir, manifest):
    """A building gun's pack (`<family>/<revision>/turret/` or `turrets/<density>/`):
    per heading an RGBA picture at the pack's density and a raw one-byte-per-pixel
    owner mask, the canvas `canvas` game pixels with its top-left at `offset`
    from the draw point (as the Rhino pack's), scaled to 4x. The pack has no
    shade plane: an owner pixel's ramp step comes from its own brightness
    (the largest channel, 255 the lightest step and one step down every 17
    levels, as `render/picture_atlas.rs` reads a mask without one). With
    step 0 for all, every owner pixel took the ramp's lightest colour: a
    flat, oversaturated patch without its edges (phase 2)."""
    density = manifest.get('density', 4)
    left, top = manifest['offset']
    layers = {}
    for h in manifest['headings']:
        image = Image.open(os.path.join(pack_dir, h['base'])).convert('RGBA')
        w, hh = image.size
        raw = np.fromfile(os.path.join(pack_dir, h['mask']), np.uint8).reshape(hh, w)
        mask = Image.fromarray(raw)
        if density != SCALE:
            size = (w * SCALE // density, hh * SCALE // density)
            image, mask = image.resize(size, Image.LANCZOS), mask.resize(size, Image.BILINEAR)
        rgba = np.asarray(image).astype(np.float64) / 255
        brightness = np.asarray(image)[..., :3].max(axis=2).astype(np.int32)
        step = np.clip((255 - brightness) // 17, 0, 15)
        rgba[..., :3] *= rgba[..., 3:4]
        data = np.zeros(rgba.shape)
        data[..., 0] = np.asarray(mask).astype(np.float64) / 255
        data[..., 1] = step / 255.0
        layers[int(h['heading']) % 360] = (rgba, data, [left, top])
    return layers


def convert_building_guns(resources, retail, out_dir, report, theater):
    """RA2 HD's building guns (Patriot `sam.vxl`, flak `flaktur.vxl`, Grand
    Cannon `gtgcantur`+`gtgcanbarl`, ...): 8 authored headings each, drawn as a
    voxel unit's turret picture is (`frames_for`), keyed by the gun's VXL files,
    turret before barrel, as VERA20K's building draw names them."""
    packs = {}
    for path in sorted(glob.glob(os.path.join(resources, 'hd-packs', '*', '*', 'turret', 'manifest.json'))
                       + glob.glob(os.path.join(resources, 'hd-packs', '*', '*', 'turrets', '*', 'manifest.json'))):
        m = json.load(open(path))
        if m.get('theater') not in (theater, None) or 'headings' not in m:
            continue
        snow = '-snow' in path
        rank = (m.get('density', 4), not snow)
        if m['family'] not in packs or rank > packs[m['family']][0]:
            packs[m['family']] = (rank, path, m)
    for _rank, path, m in packs.values():
        try:
            members = sorted((k for k in m['sources'] if k.endswith('.vxl')), key=lambda k: k.endswith('barl.vxl'))
            blobs = []
            for mem in members:
                f = retail.file(mem)
                if not f:
                    raise FileNotFoundError(mem)
                data = open(f, 'rb').read()
                if hashlib.sha256(data).hexdigest() != m['sources'][mem]:
                    raise ValueError(f'{mem}: retail SHA-256 differs')
                blobs.append(data)
            layers = [turret_family_layers(os.path.dirname(path), m)]
            if len(layers[0]) != 8:
                raise ValueError(f'{members}: not 8 headings')
            w, h = m['canvas']
            left, top = m['offset']
            extent = max(abs(left), abs(top), left + w, top + h) * SCALE
            side = int(math.ceil(extent * 2 / SCALE)) * SCALE + 8
            key = f'{fnv1a64(blobs):016x}'
            # The deployed slave miner (YAREFN) turns the SMIN unit's own
            # turret (smintur.vxl): its unit picture stands.
            if any(c['hash'] == key for c in report['converted']):
                report['skipped'].append({'identity': m['family'], 'path': path,
                                          'error': f'{key} is a unit picture already'})
                continue
            colours, masks = to_images(frames_for(layers, side, 1))
            save_apng(colours, os.path.join(out_dir, key + '.png'))
            save_apng(masks, os.path.join(out_dir, key + '.mask.png'))
            report['converted'].append({'identity': m['family'], 'members': members, 'hash': key, 'side': side,
                                        'source': os.path.relpath(path, resources)})
        except Exception as error:  # noqa: BLE001 - reported per family
            report['skipped'].append({'identity': m['family'], 'path': path, 'error': str(error)})


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--resources', required=True)
    ap.add_argument('--pack', required=True)
    ap.add_argument('--theater', default='TEMPERATE')
    ap.add_argument('--asset', default=P.asset())
    ap.add_argument('--cache', default=P.work('phase1', 'work', 'retail-cache'))
    ap.add_argument('--only', default='')
    ap.add_argument('--guns-only', action='store_true',
                    help='convert only the building guns (report in voxel-guns-report.json)')
    ap.add_argument('--append', action='store_true',
                    help="add to the pack's voxel-report.json; no Rhino, no building guns")
    a = ap.parse_args()
    retail = Retail(a.asset, a.cache, a.theater)
    out_dir = os.path.join(a.pack, 'voxels')
    os.makedirs(out_dir, exist_ok=True)
    only = {x.strip().upper() for x in a.only.split(',') if x.strip()}
    report = {'converted': [], 'skipped': []}
    if a.guns_only:
        # The unit pictures already converted, so a gun that is one is skipped.
        units = json.load(open(os.path.join(a.pack, 'voxel-report.json')))
        report['converted'] = [c for c in units['converted'] if 'source' not in c
                               or c['source'] == 'rhino-authored']
        known = len(report['converted'])
        convert_building_guns(a.resources, retail, out_dir, report, a.theater)
        report['converted'] = report['converted'][known:]
        json.dump(report, open(os.path.join(a.pack, 'voxel-guns-report.json'), 'w'), indent=1)
        print(json.dumps({'converted': len(report['converted']), 'skipped': len(report['skipped'])}))
        return 0
    # A family ships as one revision at 2x and 4x (`<revision>-2x`, `-4x`).
    # Both would write the same hash; convert only the densest copy.
    manifests = {}
    for path in sorted(glob.glob(os.path.join(a.resources, 'hd-packs', '*', '*', 'manifest.json'))):
        m = json.load(open(path))
        if m.get('schema') != 'unit-vxl-family-v1' or m.get('theater') not in (a.theater, None):
            continue
        family, revision = os.path.split(os.path.dirname(path))
        key = (family, revision.removesuffix('-2x').removesuffix('-4x'))
        if key not in manifests or m.get('density', 4) > manifests[key][1].get('density', 4):
            manifests[key] = (path, m)
    for path, m in manifests.values():
        if only and m['identity'].upper() not in only:
            continue
        fam_dir = os.path.dirname(path)
        parts = {p['member'].lower(): p for p in m['parts']}
        bodies = [k for k in parts if not GUN_PART.search(k)]
        try:
            for body in bodies:
                stem = body[:-4]
                groups = [([body], [parts[body]])]
                # The base gun, then the numbered ones (VERA20K's
                # `voxel_gun_basename`: index 0 has no number).
                turret = re.compile(re.escape(stem) + r'tur(\d*)\.vxl')
                numbers = sorted((m.group(1) for m in map(turret.fullmatch, parts) if m),
                                 key=lambda n: int(n or 0))
                for number in numbers:
                    tur, barl = f'{stem}tur{number}.vxl', f'{stem}barl{number}.vxl'
                    members = [tur] + ([barl] if barl in parts else [])
                    groups.append((members, [parts[x] for x in members]))
                for members, plist in groups:
                    blobs = []
                    for mem in members:
                        f = retail.file(mem)
                        if not f:
                            raise FileNotFoundError(mem)
                        data = open(f, 'rb').read()
                        if m['sources'].get(mem) and hashlib.sha256(data).hexdigest() != m['sources'][mem]:
                            raise ValueError(f'{mem}: retail SHA-256 differs')
                        blobs.append(data)
                    layers = [part_layers(fam_dir, p) for p in plist]
                    if any(len(l) != 8 for l in layers):
                        raise ValueError(f'{members}: not 8 headings')
                    extent = 0
                    for l in layers:
                        for p, _d, off in l.values():
                            h, w = p.shape[:2]
                            extent = max(extent, abs(off[0]) * SCALE, abs(off[0] * SCALE + w),
                                         abs(off[1]) * SCALE, abs(off[1] * SCALE + h))
                    side = int(math.ceil(extent * 1.25 * 2 / SCALE)) * SCALE
                    side = min(max(side, 16), 1024)
                    # The alpha-based calibration does not separate the two signs
                    # reliably; +1 was verified visually (clockwise frame order).
                    _best, scores = calibrate(layers, side)
                    sign = 1
                    frames = frames_for(layers, side, sign)
                    colours, masks = to_images(frames)
                    key = f'{fnv1a64(blobs):016x}'
                    save_apng(colours, os.path.join(out_dir, key + '.png'))
                    save_apng(masks, os.path.join(out_dir, key + '.mask.png'))
                    report['converted'].append({'identity': m['identity'], 'members': members, 'hash': key,
                                                'side': side, 'sign': sign, 'scores': scores})
        except Exception as error:  # noqa: BLE001 - reported per family
            report['skipped'].append({'identity': m['identity'], 'path': path, 'error': str(error)})
    if a.append:
        earlier = json.load(open(os.path.join(a.pack, 'voxel-report.json')))
        known = {c['hash'] for c in earlier['converted']}
        earlier['converted'] += [c for c in report['converted'] if c['hash'] not in known]
        earlier['skipped'] += report['skipped']
        json.dump(earlier, open(os.path.join(a.pack, 'voxel-report.json'), 'w'), indent=1)
        print(json.dumps({'converted': len(report['converted']), 'skipped': len(report['skipped']),
                          'report_converted': len(earlier['converted'])}))
        return 0
    for path in sorted(glob.glob(os.path.join(a.resources, 'hd-packs', 'rhino-authored', '*', 'manifest.json'))):
        try:
            if json.load(open(path)).get('theater') in (a.theater, None):
                convert_rhino(path, retail, out_dir, report)
        except Exception as error:  # noqa: BLE001 - reported
            report['skipped'].append({'identity': 'HTNK', 'path': path, 'error': str(error)})
    convert_building_guns(a.resources, retail, out_dir, report, a.theater)
    json.dump(report, open(os.path.join(a.pack, 'voxel-report.json'), 'w'), indent=1)
    print(json.dumps({'converted': len(report['converted']), 'skipped': len(report['skipped'])}))


if __name__ == '__main__':
    sys.exit(main())
