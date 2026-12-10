#!/usr/bin/env python3
"""Phase 2: RA2 HD's object art for the Red Alert 2 edition.

The RA2 edition (VERA's RA2 Mode) reads `art.ini`, not `artmd.ini`
(`vera20k/src/util/ini_roots.rs`, `IniRoots::ra2()`), so the HD mod's
`Picture=` declarations, which live in `artmd.ini`, never reach it. This
writes the mod's `art.ini`: RA2's retail `art.ini` plus the same
`Picture=`/`PictureSize=` lines `artmd.ini` has (`convert_theaters.py`), in
every section where the RA2 edition draws the same bytes as YR:

- the section exists in RA2's `art.ini` with the same shapes (`Image=`,
  `Buildup=`, `BibShape=`, factory door anims) as in YR's `artmd.ini`;
- none of the members it reaches in RA2's theaters (temperate, snow, urban;
  the W2.1 inventory, `phase2/work/inventory/inventory.json`) differs
  between RA2's and YR's archives. RA2 Mode mounts the RA2 archives first
  and the md ones only as a fallback (`AssetManager::mount_deferred_md_archives`),
  so where both hold a member with different bytes it draws RA2's, which
  RA2 HD's art (made from YR's) does not show. Archives the game never
  mounts (CnCNet's `cncnet.mix`, `ra2mode.mix`) are left out of the
  comparison. Those sections (the cloning vat, psychic sensor and a few
  urban civilian buildings) stay retail.

Usage: convert_ra2_art.py --mod MODDIR [--inventory JSON] [--asset BIN]
       [--report JSON]
The pictures themselves are the ones the mod already has; nothing is baked.
"""
import os as _os, sys as _sys
_sys.path.insert(0, _os.path.join(_os.path.dirname(_os.path.abspath(__file__)), '..'))
import ra2hd_paths as P  # noqa: E402  paths from ra2hd/config.toml
import argparse
import concurrent.futures as cf
import json
import os
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'phase1'))
from convert_pictures import parse_ini  # noqa: E402

RA2_THEATERS = {'TEMPERATE': 'tem', 'SNOW': 'sno', 'URBAN': 'urb'}
SHAPE_KEYS = ('image', 'buildup', 'bibshape', 'deployinganim', 'roofdeployinganim',
              'underdooranim', 'underroofdooranim')
UNMOUNTED = ('cncnet.mix', 'ra2mode.mix')
HD_STATUSES = ('hd', 'hd-retag')


def run(asset, *args):
    r = subprocess.run([asset, *args], capture_output=True, text=True,
                       cwd=os.path.dirname(os.path.dirname(os.path.dirname(asset))))
    try:
        return json.loads(r.stdout)
    except ValueError:
        return {'error': (r.stdout + r.stderr)[-300:]}


def retail_ini(asset, name):
    with tempfile.TemporaryDirectory() as tmp:
        got = run(asset, 'extract', name, '--out', tmp)
        if 'path' not in got:
            sys.exit(f'cannot extract {name}: {got}')
        return open(got['path'], 'rb').read().decode('latin-1')


def differs(asset, theater, member):
    """Whether RA2 Mode draws other bytes than YR for `member` in `theater`."""
    got = run(asset, 'compare', member, '--theater', RA2_THEATERS[theater], '--all-mixes')
    if 'error' in got or not got.get('differ'):
        return False
    variants = [(v['archive'], v['fields'].get('checksum')) for v in got['variants']
                if v['archive'] not in UNMOUNTED]
    md = [c for a, c in variants if a.startswith('ra2md.mix') or a.split(' -> ')[-1].endswith('md.mix')]
    base = [c for a, c in variants if not (a.startswith('ra2md.mix') or a.split(' -> ')[-1].endswith('md.mix'))]
    return bool(md and base and md[0] != base[0])


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--mod', required=True)
    ap.add_argument('--inventory', default=P.work('phase2', 'work', 'inventory', 'inventory.json'))
    ap.add_argument('--asset', default=P.asset())
    ap.add_argument('--report')
    ap.add_argument('--jobs', type=int, default=8)
    a = ap.parse_args()

    yr_lines, yr, _ = parse_ini(retail_ini(a.asset, 'artmd.ini'))
    _l, mod, _o = parse_ini(open(os.path.join(a.mod, 'artmd.ini'), 'rb').read().decode('latin-1'))
    ra2_text = retail_ini(a.asset, 'art.ini')
    lines, ra2, _ = parse_ini(ra2_text)

    # The mod's declarations: Picture=/PictureSize= the retail section lacks.
    declared = {name: (entry[2]['picture'], entry[2]['picturesize']) for name, entry in mod.items()
                if 'picture' in entry[2] and 'picture' not in yr.get(name, [0, 0, {}])[2]}

    # Members each section reaches in RA2's theaters, and which differ.
    inventory = json.load(open(a.inventory))['editions']['ra2']['theaters']
    reaches = {}
    for theater in RA2_THEATERS:
        for x in inventory[theater]['members']:
            if x['status'] in HD_STATUSES:
                reaches.setdefault(x['section'].upper(), set()).add((theater, x['member']))
    pairs = sorted({p for name in declared for p in reaches.get(name.upper(), ())})
    with cf.ThreadPoolExecutor(a.jobs) as pool:
        bad = {p for p, d in zip(pairs, pool.map(lambda p: differs(a.asset, *p), pairs)) if d}

    inserts, skipped = {}, {}
    for name, (picture, size) in sorted(declared.items()):
        if name not in ra2:
            skipped[name] = 'not in RA2 art.ini'
            continue
        start, _end, entry = ra2[name]
        yr_entry = yr[name][2]
        changed = [k for k in SHAPE_KEYS if entry.get(k, '').lower() != yr_entry.get(k, '').lower()]
        if changed:
            skipped[name] = 'shapes differ: ' + ', '.join(changed)
            continue
        own = sorted(m for t, m in reaches.get(name.upper(), ()) if (t, m) in bad)
        if own:
            skipped[name] = 'RA2 bytes differ: ' + ', '.join(own)
            continue
        if 'picture' in entry:
            continue
        inserts[start] = [f'Picture={picture}', f'PictureSize={size}']

    out = []
    for i, line in enumerate(lines):
        out.append(line)
        out.extend(inserts.get(i, ()))
    open(os.path.join(a.mod, 'art.ini'), 'wb').write('\n'.join(out).encode('latin-1'))
    report = {'declared_in_artmd': len(declared), 'declared_in_art': len(inserts),
              'differing_members': sorted(f'{t}:{m}' for t, m in bad),
              'skipped': {k: v for k, v in skipped.items() if not v.startswith('not in')},
              'not_in_ra2': sorted(k for k, v in skipped.items() if v.startswith('not in'))}
    if a.report:
        json.dump(report, open(a.report, 'w'), indent=1)
    print(json.dumps({k: (v if not isinstance(v, (list, dict)) else len(v)) for k, v in report.items()}))
    for k, v in report['skipped'].items():
        print(' skip', k, '-', v)


if __name__ == '__main__':
    main()
