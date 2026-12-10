#!/usr/bin/env python3
"""Phase-0 prototype: convert RA2 HD SHP-member HD packs to a VERA20K HD art pack.

RA2 HD stores each SHP member's HD frames on RGBA atlas pages (density 2/4,
`base` = sRGB colour, `data` R = owner-remap weight) keyed by the member's
file name and SHA-256. VERA20K looks frames up by FNV-1a 64 of
(width u16 LE, height u16 LE, palette indices) of the frame's stored rectangle
and wants `<hash>.png` exactly 2x that rectangle, RGB drawn with the pack's
`reference.pal`, alpha for coverage (docs/hd-art.md).

For every manifest whose source SHP bytes match the retail file, each native
frame's content rectangle is cropped from the highest-density page, resampled
to 2x the stored rectangle, and written under its hash. Optionally checks hit
rate against a VERA20K_HD_DUMP folder of `<hash>.idx` frames.

Usage: convert_shp_hd.py --packs DIR --shp-cache DIR --out PACK [--dump DIR]
       [--asset BIN] [--theater tem] [--palette unittem.pal]
"""
import os as _os, sys as _sys
_sys.path.insert(0, _os.path.join(_os.path.dirname(_os.path.abspath(__file__)), '..'))
import ra2hd_paths as P  # noqa: E402  paths from ra2hd/config.toml
import argparse
import glob
import hashlib
import json
import os
import shutil
import struct
import subprocess
import sys

from PIL import Image


def fnv1a64(width, height, indices):
    h = 0xcbf29ce484222325
    for b in struct.pack('<HH', width, height) + bytes(indices):
        h ^= b
        h = (h * 0x100000001b3) & 0xFFFFFFFFFFFFFFFF
    return h


def decode_shp(data):
    """TS/RA2 SHP: returns [(x, y, w, h, indices or None)] per frame."""
    zero, cw, ch, count = struct.unpack_from('<HHHH', data, 0)
    frames = []
    for i in range(count):
        x, y, w, h, flags, _r, _g, _b, _a, _res, off = struct.unpack_from(
            '<HHHHIBBBBII', data, 8 + i * 24)
        if w == 0 or h == 0 or off == 0:
            frames.append((x, y, w, h, None))
            continue
        if flags & 2:
            out = bytearray()
            p = off
            for _row in range(h):
                length = struct.unpack_from('<H', data, p)[0]
                end = p + length
                p += 2
                row = bytearray()
                while p < end:
                    v = data[p]
                    p += 1
                    if v == 0:
                        row.extend(b'\0' * data[p])
                        p += 1
                    else:
                        row.append(v)
                row = row[:w] + b'\0' * max(0, w - len(row))
                out.extend(row)
                p = end
            frames.append((x, y, w, h, bytes(out)))
        else:
            frames.append((x, y, w, h, bytes(data[off:off + w * h])))
    return (cw, ch), frames


def extract(asset, name, cache, theater):
    path = os.path.join(cache, theater or 'any', name.lower())
    if os.path.exists(path):
        return path
    tmp = os.path.abspath(os.path.join(cache, '_tmp'))
    shutil.rmtree(tmp, ignore_errors=True)
    cmd = [asset, 'extract', name, '--out', tmp]
    if theater:
        cmd += ['--theater', theater]
    repo = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(asset))))
    r = subprocess.run(cmd, capture_output=True, text=True, cwd=repo)
    try:
        got = json.loads(r.stdout)['path']
    except Exception:
        return None
    os.makedirs(os.path.dirname(path), exist_ok=True)
    shutil.move(got, path)
    return path


THEATERS = {'TEMPERATE': 'tem', 'SNOW': 'sno', 'URBAN': 'urb', 'NEWURBAN': 'ubn',
            'DESERT': 'des', 'LUNAR': 'lun'}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--packs', required=True)
    ap.add_argument('--shp-cache', required=True)
    ap.add_argument('--out', required=True)
    ap.add_argument('--dump')
    ap.add_argument('--asset', default=P.asset())
    ap.add_argument('--palette', required=True)
    ap.add_argument('--only-theater', default='TEMPERATE')
    a = ap.parse_args()
    os.makedirs(a.out, exist_ok=True)
    shutil.copy(a.palette, os.path.join(a.out, 'reference.pal'))
    dump = None
    if a.dump:
        dump = {int(os.path.basename(p)[:16], 16) for p in glob.glob(os.path.join(a.dump, '*.idx'))}
    manifests = sorted(glob.glob(os.path.join(a.packs, '*', '*', 'manifest.json')),
                       key=os.path.getmtime)
    stats = dict(manifests=0, matched_shp=0, frames=0, written=0, sha_mismatch=0,
                 missing_shp=0, dump_hits=0)
    written = {}
    for mpath in manifests:
        try:
            m = json.load(open(mpath))
        except Exception:
            continue
        src = m.get('source') or {}
        if src.get('kind') != 'resolved-shp-member' or not m.get('variants'):
            continue
        theater = src.get('theater')
        if a.only_theater and theater not in (a.only_theater, None):
            continue
        stats['manifests'] += 1
        shp = extract(a.asset, src['member'], a.shp_cache, THEATERS.get(theater))
        if not shp:
            stats['missing_shp'] += 1
            continue
        data = open(shp, 'rb').read()
        if hashlib.sha256(data).hexdigest() != src.get('sha256'):
            stats['sha_mismatch'] += 1
            continue
        stats['matched_shp'] += 1
        _canvas, frames = decode_shp(data)
        variant = max(m['variants'], key=lambda v: v['density'])
        d = variant['density']
        pages = {}
        pack_dir = os.path.dirname(mpath)
        for f in variant['frames']:
            n = f['nativeFrame']
            if n >= len(frames) or frames[n][4] is None:
                continue
            x, y, w, h, idx = frames[n]
            stats['frames'] += 1
            key = fnv1a64(w, h, idx)
            if dump is not None and key in dump:
                stats['dump_hits'] += 1
            if f['page'] not in pages:
                page = next(p for p in variant['pages'] if p['id'] == f['page'])
                pages[f['page']] = Image.open(os.path.join(pack_dir, page['base'])).convert('RGBA')
            cx, cy, cw_, ch_ = f.get('contentRect') or f['sampleRect']
            crop = pages[f['page']].crop((cx, cy, cx + cw_, cy + ch_))
            # contentRect covers the trimmed frame at density d; the stored
            # rectangle is the SHP header's (x, y, w, h).
            art = crop.resize((w * 2, h * 2), Image.LANCZOS)
            out = os.path.join(a.out, f'{key:016x}.png')
            art.save(out)
            written[key] = mpath
            stats['written'] += 1
    stats['unique_frames'] = len(written)
    if dump is not None:
        stats['dump_frames'] = len(dump)
        stats['dump_covered'] = len(dump & set(written))
    print(json.dumps(stats))


if __name__ == '__main__':
    sys.exit(main())
