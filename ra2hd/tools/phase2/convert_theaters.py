#!/usr/bin/env python3
"""Phase 2, W2.2: RA2 HD's object art for every theater in one HD mod.

Phase 1 converted temperate (`phase1/tools/convert_pictures.py`). This runs
the same per-member bake for each theater and adds the pictures the other
theaters need beside temperate's, in the same mod folder:

- for every art section, shape (image, `Buildup=`, `BibShape=`, factory
  doors) and theater, the SHP the engine loads there (the lookup the W2.1
  inventory mirrors: building names first for a building's body and shapes,
  the picture lookup otherwise), its retail bytes, and the picture name the
  engine looks it up by (`picture_candidates`);
- a member takes RA2 HD's art when a manifest of any theater describes
  those exact bytes (`hd-packs`, every theater's environment pack): the
  theater-free infantry, vehicles and generic buildings RA2 HD tagged
  `TEMPERATE` or `SNOW` apply unchanged elsewhere;
- a section declares `Picture=` when its body is HD in some theater. In a
  theater where its body is HD, the building's shapes RA2 HD never drew
  (the urban, new urban, desert and lunar buildups) take temperate's RA2
  HD shape where the retail SHPs have the same canvas and frame count
  (`BORROW_TEMPERATE`), else are baked from the retail SHP in the
  theater's unit palette, so the building keeps its buildup. Where the body is not HD nothing is written: the engine then
  drops the declaration for that theater and draws the SHP (fork topic 20,
  `vera20k/src/rules/ra2hd_theater_pictures.rs`);
- files the mod already has are kept (temperate's, with the phase-1 art
  fixes); two theaters wanting one file name for different bytes is
  reported, the first kept;
- `artmd.ini` is the retail art plus `Picture=`/`PictureSize=` for every
  declared section (phase 1's and the new ones).
- `--campaign` (phase 3, W5) also takes the member manifests of RA2 HD's
  campaign folders (`campaign/<game>/<map>/*.json`: the mission buildings,
  landmarks and scenery it drew for the campaigns); a member of those
  bytes applies wherever the engine loads it, as the other packs' do.
  Only those files are written then; the run's other new files (phase 2's
  re-bakes) are left as they are.

Usage: convert_theaters.py --resources DIR --out MOD [--theaters SNOW,...]
       [--scale 2|4] [--jobs N] [--dry-run] [--campaign]
At --scale 4 (the mod's `4x` folder) only RA2 HD's art is written: a
retail bake has nothing to add over the 2x file, which the 4x setting
falls back to.
"""
import os as _os, sys as _sys
_sys.path.insert(0, _os.path.join(_os.path.dirname(_os.path.abspath(__file__)), '..'))
import ra2hd_paths as P  # noqa: E402  paths from ra2hd/config.toml
import argparse
import concurrent.futures as cf
import hashlib
import json
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, '..', 'phase1'))

THEATERS = ['TEMPERATE', 'SNOW', 'URBAN', 'NEWURBAN', 'DESERT', 'LUNAR']
UNIT_PALETTE = {'TEMPERATE': 'unittem.pal', 'SNOW': 'unitsno.pal', 'URBAN': 'uniturb.pal',
                'NEWURBAN': 'unitubn.pal', 'DESERT': 'unitdes.pal', 'LUNAR': 'unitlun.pal'}
ISO_PALETTE = {'TEMPERATE': 'isotem.pal', 'SNOW': 'isosno.pal', 'URBAN': 'isourb.pal',
               'NEWURBAN': 'isoubn.pal', 'DESERT': 'isodes.pal', 'LUNAR': 'isolun.pal'}
# Theaters whose buildings take temperate's RA2 HD buildups (and other
# shapes) where RA2 HD drew none of their own and the retail SHPs have the
# same canvas and frame count (owner, 2026-12-05).
BORROW_TEMPERATE = ('URBAN', 'NEWURBAN', 'DESERT', 'LUNAR')
SHAPE_KEYS = ('buildup', 'bibshape', 'deployinganim', 'roofdeployinganim', 'underdooranim',
              'underroofdooranim')


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--resources', default=P.get('resources'))
    ap.add_argument('--out', default=P.get('mod'))
    ap.add_argument('--theaters', default=','.join(THEATERS))
    ap.add_argument('--scale', type=int, choices=(2, 4), default=2)
    ap.add_argument('--asset', default=P.asset())
    ap.add_argument('--cache', default=P.work('phase2', 'work', 'retail-cache'))
    ap.add_argument('--jobs', type=int, default=os.cpu_count())
    ap.add_argument('--dry-run', action='store_true')
    ap.add_argument('--campaign', action='store_true')
    a = ap.parse_args()
    # convert_pictures reads its scale at import, also in the workers.
    os.environ['CONVERT_PICTURES_SCALE'] = str(a.scale)
    import convert_pictures as cp
    from inventory_theaters import Asset, candidates

    asset = Asset(a.asset, a.cache)
    reach = Reach(asset, P.work('phase2', 'work', 'reach.json'))
    theaters = [t.strip().upper() for t in a.theaters.split(',') if t.strip()]
    art_text = asset.file('artmd.ini').decode('latin-1')
    lines, art, order = cp.parse_ini(art_text)
    _l, rules, _o = cp.parse_ini(asset.file('rulesmd.ini').decode('latin-1'))
    buildings = {(r[2].get('image') or name).upper()
                 for name in rules.get('BuildingTypes', [0, 0, {}])[2].values()
                 for r in [rules.get(name.upper(), rules.get(name, [0, 0, {}]))]}
    refineries = {(r[2].get('image') or name).upper() for name, r in rules.items()
                  if cp.yes(r[2].get('refinery'))}

    manifests = index_manifests(a.resources, a.campaign)
    print(f'{len(manifests)} RA2 HD members', flush=True)

    # Sections worth resolving: some shape's name, in some theater, is a
    # member RA2 HD describes.
    def shapes_of(name, entry):
        out = [(entry.get('image', name), True)]
        out += [(entry[k], False) for k in SHAPE_KEYS if entry.get(k)]
        return out

    relevant = []
    for name in order:
        entry = art[name][2]
        if not entry:
            continue
        building = name.upper() in buildings
        hit = False
        for shape, is_image in shapes_of(name, entry):
            for t in THEATERS:
                if any(m in manifests for m in candidates(art, name, shape, t, building)):
                    hit = True
        if hit:
            relevant.append(name)
    print(f'{len(relevant)} art sections to resolve', flush=True)

    # Resolve each (theater, section, shape): the member loaded and the
    # picture name looked up.
    def resolve(job):
        t, name = job
        entry = art[name][2]
        building = name.upper() in buildings
        rows = []
        for shape, is_image in shapes_of(name, entry):
            member, data = None, None
            for m in candidates(art, name, shape, t, building):
                if not reach.reachable(m, t):
                    continue
                data = asset.file(m, t)
                if data is not None:
                    member = m
                    break
            if member is None:
                rows.append((t, name, shape, is_image, None, None, None))
                continue
            names = cp.picture_candidates(entry, shape, t)
            picture = next((p for p in names if cp.member_of(p) == member), names[0])
            # A building without theater rules: its picture and buildup
            # follow the SHP the theater loads (fork topic 20).
            plain = not cp.yes(entry.get('theater')) and not cp.yes(entry.get('newtheater'))
            is_shape = not is_image and shape.upper() in (entry.get('buildup', '').upper(),
                                                          entry.get('bibshape', '').upper())
            if plain and (is_image or is_shape) and member.endswith('.shp'):
                picture = member[:-4].upper() + '.png'
            rows.append((t, name, shape, is_image, member, picture, hashlib.sha256(data).hexdigest()))
        return rows

    with cf.ThreadPoolExecutor(max_workers=8) as pool:
        resolved = [row for rows in pool.map(resolve, [(t, n) for t in theaters for n in relevant])
                    for row in rows]
    reach.save()

    def hd_manifest(member, digest, theater):
        found = [(p, m) for p, m, th in manifests.get(member, []) if m['source']['sha256'] == digest]
        # The packs before the campaign folders (`--campaign`), then the
        # theater's own manifest first.
        found.sort(key=lambda pm: (os.sep + 'campaign' + os.sep in pm[0],
                                   pm[1]['source'].get('theater') not in (theater, None), pm[0]))
        return found[0] if found else None

    # Declared sections: the body HD in some theater (this run's or the
    # existing artmd.ini's declarations).
    body_hd = {}
    for t, name, shape, is_image, member, picture, digest in resolved:
        if is_image and member and hd_manifest(member, digest, t):
            body_hd.setdefault(name, set()).add(t)
    existing_art = os.path.join(a.out if a.scale == 2 else os.path.dirname(a.out.rstrip('/')), 'artmd.ini')
    previously = set()
    if os.path.exists(existing_art):
        _l2, old, _o2 = cp.parse_ini(open(existing_art, 'rb').read().decode('latin-1'))
        previously = {n for n, s in old.items() if 'picture' in s[2]}
    declared = set(body_hd) | previously

    # Files to write. A file phase 1 baked from another member than this
    # run wants (`GAYARD.png` was the generic yard) is replaced.
    earlier = {}
    phase1 = os.path.join(a.out if a.scale == 2 else os.path.dirname(a.out.rstrip('/')), 'conversion-report.json')
    if os.path.exists(phase1):
        for r in json.load(open(phase1)).get('results', []):
            for f in r.get('files', []):
                earlier[f.lower()] = r['member']
    files, conflicts, kept = {}, [], 0
    canvas = {}
    # The temperate row of each (section, shape), for the buildups and other
    # shapes RA2 HD drew only for temperate (owner, 2026-12-05).
    temperate_row = {(name, shape.upper(), is_image): (member, digest)
                     for t, name, shape, is_image, member, picture, digest in resolved
                     if t == 'TEMPERATE' and member}

    def shp_shape(member, theater):
        """An SHP's canvas and frame count."""
        _zero, w, h, count = struct.unpack_from('<HHHH', asset.file(member, theater), 0)
        return w, h, count

    borrowed = 0
    for t, name, shape, is_image, member, picture, digest in resolved:
        if name not in declared or member is None or t not in body_hd.get(name, ()):
            continue
        hd = hd_manifest(member, digest, t)
        lent = None
        if hd is None and not is_image and t in BORROW_TEMPERATE:
            tem = temperate_row.get((name, shape.upper(), False))
            tem_hd = tem and hd_manifest(tem[0], tem[1], 'TEMPERATE')
            if tem_hd and shp_shape(tem[0], 'TEMPERATE') == shp_shape(member, t):
                hd, lent = tem_hd, tem[0]
        if hd is None and (is_image or a.scale == 4):
            continue
        if is_image and name not in canvas:
            canvas[name] = struct.unpack_from('<HHHH', asset.file(member, t), 0)[1:3]
        want = {'member': member, 'theater': t, 'digest': digest, 'section': name,
                'hd': hd[0] if hd else None, 'borrowed': lent,
                'palette': palette_for(t, name, entry_of(art, name), buildings, is_image, asset, member)}
        have = files.get(picture)
        if have:
            if have['digest'] != digest:
                conflicts.append({'picture': picture, 'kept': f"{have['member']} ({have['theater']})",
                                  'dropped': f'{member} ({t})'})
            continue
        if lent:
            borrowed += 1
        elif os.path.exists(os.path.join(a.out, picture)) and earlier.get(picture.lower(), member) == member:
            kept += 1
            files[picture] = dict(want, exists=True)
            continue
        files[picture] = want
    new = {p: f for p, f in files.items() if not f.get('exists')}
    if a.campaign:
        # Only the campaign folders' art: the other new files are phase 2's
        # own re-bakes, which later art fixes may have changed since.
        new = {p: f for p, f in new.items() if f['hd'] and os.sep + 'campaign' + os.sep in f['hd']}
    summary = {'theaters': theaters, 'scale': a.scale, 'declared': len(declared),
               'declared_new': len(declared - previously), 'files_new': len(new),
               'files_new_hd': sum(1 for f in new.values() if f['hd']),
               'files_new_retail': sum(1 for f in new.values() if not f['hd']),
               'files_kept': kept, 'conflicts': len(conflicts), 'borrowed_temperate': borrowed}
    print(json.dumps(summary), flush=True)
    report = {'summary': summary, 'conflicts': conflicts,
              'new': {p: {k: v for k, v in f.items() if k != 'digest'} for p, f in sorted(new.items())},
              'body_hd': {n: sorted(v) for n, v in sorted(body_hd.items())}}
    report_name = f'theaters-report-{a.scale}x.json'
    if a.dry_run:
        json.dump(report, open(P.work('phase2', 'work', report_name), 'w'), indent=1)
        return 0

    # Bake.
    palettes = {}
    jobs = []
    for picture, f in sorted(new.items()):
        pal = f['palette']
        if (f['theater'], pal) not in palettes:
            asset.file(pal, f['theater'])
            palettes[(f['theater'], pal)] = os.path.join(a.cache, f['theater'].lower(), pal.lower())
        shp = os.path.join(a.cache, f['theater'].lower(), f['member'].lower())
        if f['hd']:
            m = json.load(open(f['hd']))
            mdir = page_dir(a.resources, f['hd'], m)
        else:
            m = {'variants': [{'density': a.scale, 'frames': []}], 'logical': {'frames': []}}
            mdir = ''
        jobs.append({'manifest': m, 'dir': mdir, 'member': f['member'], 'shp': shp,
                     'palette': palettes[(f['theater'], pal)], 'out': a.out, 'names': [picture]})
    results = []
    with cf.ProcessPoolExecutor(max_workers=a.jobs) as pool:
        for i, r in enumerate(pool.map(cp.convert_member, jobs), 1):
            results.append(r)
            if i % 50 == 0:
                print(f'{i}/{len(jobs)}', flush=True)
    errors = [(r['member'], r['error']) for r in results if 'error' in r]

    # Retained-idle buildup ends (convert_pictures.compose_completion), per
    # theater with that theater's picture names.
    completions = []
    if a.scale == 2:
        picture_of = {}
        for t, name, shape, is_image, member, picture, digest in resolved:
            if member and picture in files:
                picture_of.setdefault(t, {})[(name, shape.upper(), is_image)] = picture
        for picture, f in sorted(new.items()):
            if not f['hd']:
                continue
            m = json.load(open(f['hd']))
            if m.get('paintedBuildup', {}).get('completionPresentation') != 'retained-idle-v1':
                continue
            t, sec = f['theater'], f['section']
            entry = art[sec][2]
            own = picture_of.get(t, {})
            body = next((p for (s, _sh, im), p in own.items() if s == sec and im), None)
            bib = own.get((sec, (entry.get('bibshape') or '').upper(), False))
            anims = [k for k in cp.COMPLETION_ANIMS if entry.get(k)]
            if sec.upper() in refineries:
                anims = anims[:1]
            layers = [bib, body] + [next((p for (s, _sh, im), p in own.items() if s == entry[k] and im), None)
                                    for k in anims]
            layers = [x for x in layers if x]
            filled = cp.compose_completion(a.out, picture, layers)
            completions.append({'picture': picture, 'frame': filled, 'layers': layers})

    # artmd.ini, at 2x only.
    if a.scale == 2:
        inserts = {}
        for name in sorted(declared):
            start, _end, entry = art[name]
            if 'picture' in entry:
                continue
            size = canvas.get(name)
            if size is None and os.path.exists(existing_art):
                size = tuple(int(v) for v in old[name][2].get('picturesize', '0,0').split(',')) \
                    if name in old and 'picturesize' in old[name][2] else None
            if size is None:
                continue
            image = entry.get('image', name)
            inserts[start] = [f'Picture={image.upper()}.png', f'PictureSize={size[0]},{size[1]}']
        out_lines = []
        for i, line in enumerate(lines):
            out_lines.append(line)
            out_lines.extend(inserts.get(i, []))
        open(os.path.join(a.out, 'artmd.ini'), 'wb').write('\n'.join(out_lines).encode('latin-1'))
        summary['artmd_declared'] = len(inserts)

    report.update({'errors': errors, 'completions': completions,
                   'hd_frames': sum(r.get('hd_frames', 0) for r in results)})
    report['summary'] = summary
    json.dump(report, open(os.path.join(a.out if a.scale == 2 else os.path.dirname(a.out.rstrip('/')),
                                        'hd_art', 'pack', report_name), 'w'), indent=1)
    print(json.dumps(dict(summary, errors=len(errors), completions=len(completions))))
    return 0


# The archives each theater mounts (`vera20k/src/rules/theater.rs`).
THEATER_MIXES = {
    'TEMPERATE': ('temperat.mix', 'tem.mix', 'isotemmd.mix', 'isotemp.mix'),
    'SNOW': ('snowmd.mix', 'snow.mix', 'sno.mix', 'isosnomd.mix', 'isosnow.mix'),
    'URBAN': ('urban.mix', 'urb.mix', 'isourbmd.mix', 'isourb.mix'),
    'NEWURBAN': ('urbann.mix', 'ubn.mix', 'isoubnmd.mix', 'isoubn.mix'),
    'DESERT': ('desert.mix', 'des.mix', 'isodesmd.mix', 'isodes.mix'),
    'LUNAR': ('lunar.mix', 'lun.mix', 'isolunmd.mix', 'isolun.mix'),
}
ALL_THEATER_MIXES = {m for mixes in THEATER_MIXES.values() for m in mixes}


class Reach:
    """Whether the engine reaches a file by name in a theater: one of the
    archives holding it (`asset find`) is mounted there, a theater's own or
    one every theater mounts. `asset extract` also finds files only another
    theater mounts (snow's `GAPOWR_A.SHP` in temperate)."""

    def __init__(self, asset, path):
        self.asset, self.path = asset, path
        self.known = json.load(open(path)) if os.path.exists(path) else {}
        import threading
        self.lock = threading.Lock()

    def archives(self, name):
        key = name.lower()
        with self.lock:
            if key in self.known:
                return self.known[key]
        got = self.asset.run('find', key)
        out = []
        if got.get('loose_override'):
            out.append('<loose>')
        for hit in ([got['winner']] if got.get('winner') else []) + list(got.get('catalog_only') or []) + \
                list(got.get('shadowed_by') or []):
            if isinstance(hit, dict) and hit.get('archive'):
                out.append(hit['archive'].split('->')[-1].strip().lower())
        with self.lock:
            self.known[key] = out
        return out

    def reachable(self, name, theater):
        return any(a == '<loose>' or a not in ALL_THEATER_MIXES or a in THEATER_MIXES[theater]
                   for a in self.archives(name))

    def save(self):
        json.dump(self.known, open(self.path, 'w'))


def entry_of(art, name):
    return art.get(name, [0, 0, {}])[2]


def palette_for(theater, name, entry, buildings, is_image, asset, member):
    """The palette the engine draws a member's retail frames with: a
    building's (body, shapes, anims named like it) the theater's unit
    palette, or its iso palette with `TerrainPalette=yes`; otherwise the
    phase-1 converter's guess."""
    upper = name.upper()
    if upper in buildings or not is_image:
        return ISO_PALETTE[theater] if entry.get('terrainpalette', '').lower()[:1] in 'yt1' and \
            entry.get('terrainpalette') else UNIT_PALETTE[theater]
    got = asset.run('palette-for', member, '--theater', __import__('convert_pictures').THEATER_EXT[theater])
    chosen = ((got or {}).get('chosen') or {}).get('name')
    return chosen or UNIT_PALETTE[theater]


_PAGE_DIRS = {}


def page_dir(resources, path, manifest):
    """The folder holding a manifest's page files. A campaign folder's
    `reuse` manifest (`campaign-source-reuse`) can carry no pages of its
    own, or name pages kept in another mission's folder: they are another
    family's, byte for byte, found here by the SHA-256 of the first page
    over every hd-pack, environment-pack and campaign manifest whose
    folder holds that page file."""
    import glob
    from convert_pictures import page_path

    def found_page(folder, pg, density):
        try:
            page_path(folder, pg['base'], density, pg.get('id'), 'base')
            return True
        except (FileNotFoundError, KeyError, TypeError):
            return False

    def has_pages(folder, m):
        pages = [(pg, v.get('density')) for v in m.get('variants', []) for pg in v.get('pages', [])]
        return pages and all(found_page(folder, pg, density) for pg, density in pages)
    own = os.path.dirname(path)
    if has_pages(own, manifest):
        return own
    if not _PAGE_DIRS:
        for other in (glob.glob(os.path.join(resources, 'hd-packs', '*', '*', 'manifest.json'))
                      + glob.glob(os.path.join(resources, 'environment-packs', '*', 'members', '*',
                                               'manifest.json'))
                      + glob.glob(os.path.join(resources, 'campaign', '*', '*', '*.json'))):
            try:
                om = json.load(open(other))
            except Exception:
                continue
            if not isinstance(om, dict):
                continue
            for v in om.get('variants') or []:
                if not isinstance(v, dict):
                    continue
                for pg in v.get('pages') or []:
                    if not isinstance(pg, dict):
                        continue
                    if pg.get('baseSha256') and pg.get('base') and pg['baseSha256'] not in _PAGE_DIRS and \
                            found_page(os.path.dirname(other), pg, v.get('density')):
                        _PAGE_DIRS[pg['baseSha256']] = os.path.dirname(other)
    for v in manifest.get('variants', []):
        for pg in v.get('pages', []):
            found = _PAGE_DIRS.get(pg.get('baseSha256'))
            if found and has_pages(found, manifest):
                return found
    return own


def index_manifests(resources, campaign=False):
    """member -> [(manifest path, manifest, theater)] over every hd-pack and
    every theater's environment pack (and, with `campaign`, the campaign
    folders' member manifests, after them)."""
    import glob
    paths = glob.glob(os.path.join(resources, 'hd-packs', '*', '*', 'manifest.json'))
    for sel in glob.glob(os.path.join(resources, 'environment*-selection.json')):
        rev = json.load(open(sel))['revision']
        paths += glob.glob(os.path.join(resources, 'environment-packs', rev, 'members', '*', 'manifest.json'))
    paths = sorted(set(paths))
    if campaign:
        paths += sorted(glob.glob(os.path.join(resources, 'campaign', '*', '*', '*.json')))
    out = {}
    for path in paths:
        try:
            m = json.load(open(path))
        except Exception:
            continue
        if not isinstance(m, dict):
            continue
        s = m.get('source') or {}
        if s.get('kind') != 'resolved-shp-member' or not m.get('variants'):
            continue
        out.setdefault(s['member'].lower(), []).append((path, m, s.get('theater')))
    return out


if __name__ == '__main__':
    sys.exit(main())
