#!/usr/bin/env python3
"""Phase 3, W5: the art the 40 campaign maps draw against RA2 HD's coverage
and the converted mod.

Reuses phase 2's per-theater inventory (`phase2/tools/inventory_theaters.py`)
on the campaign maps instead of the skirmish maps. For each campaign map
(`mission_checklists.map_path`): its theater, the object types it places
([Structures], [Units], [Infantry], [Aircraft], [Terrain], [Smudge],
OverlayPack) and the types its teams bring ([TaskForces]); the map's own
rules sections override the edition's rules (an `Image=` there changes
the art). For every art section those types reach, the SHP member VERA
loads in the map's theater, its retail SHA-256 and RA2 HD's status (as in
phase 2: hd, hd-retag, sha-differs, retail, missing), whether the
converted mod has the picture (`<MOD>/<NAME>.png` or
`<MOD>/<NAME>.<ext>.png`, 2x, and the same under `4x/`; a voxel family
when the pack's `voxel-report.json` lists it), and whether
phase 2's skirmish inventory already drew it in that theater (so the
rest is campaign-only). Voxels against RA2 HD's voxel families and the
mod's `hd_art/pack/voxels`.

Usage: inventory_campaigns.py --resources GAMERESOURCES --mod MODDIR --out DIR
       [--asset BIN] [--cache DIR] [--skirmish INVENTORY.json] [--jobs N]
Writes DIR/inventory.json and DIR/summary.md.
"""
import os as _os, sys as _sys
_sys.path.insert(0, _os.path.join(_os.path.dirname(_os.path.abspath(__file__)), '..'))
import ra2hd_paths as P  # noqa: E402  paths from ra2hd/config.toml
import argparse
import collections
import concurrent.futures as cf
import glob
import hashlib
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'phase2'))
sys.path.insert(0, HERE)

from inventory_theaters import (EDITIONS, THEATER_EXT, Asset, art_entries, candidates, hd_status,  # noqa: E402
                                ordered_list, overlay_indices, parse_ini, ra2hd_index, read_map, type_lists,
                                yes)
from mission_checklists import map_path  # noqa: E402

CAMPAIGN_DIR = os.path.join(P.get('resources'), 'campaign')


def campaign_maps(game):
    return sorted(d.upper() for d in os.listdir(os.path.join(CAMPAIGN_DIR, game)))


def task_force_types(secs):
    """Type ids the map's task forces name (`N=count,TYPE`)."""
    out = set()
    for name, entry in secs.items():
        body = entry[2]
        if 'group' in body and any(k.isdigit() for k in body):
            for k, v in body.items():
                if k.isdigit() and ',' in v:
                    out.add(v.split(',', 1)[1].strip().upper())
    return out


def campaign_index(resources, shp, voxels):
    """Add the member manifests and voxel families of RA2 HD's campaign
    folders (`campaign/<game>/<map>/*.json`) to the phase-2 index."""
    for path in glob.glob(os.path.join(resources, 'campaign', '*', '*', '*.json')):
        try:
            m = json.load(open(path))
        except (ValueError, OSError):
            continue
        if not isinstance(m, dict):
            continue
        s = m.get('source') or {}
        if s.get('kind') == 'resolved-shp-member' and m.get('variants'):
            shp[s['member'].lower()].append((s.get('theater'), s['sha256'],
                                             'campaign:' + os.path.basename(path)[:-5]))
        ident = m.get('identity') or m.get('unit')
        if ident and (m.get('schema') == 'unit-vxl-family-v1' or (m.get('unit') and m.get('parts'))):
            voxels.setdefault(ident.upper(), 'campaign:' + os.path.basename(path)[:-5])


def mod_has(mod, shape, theater):
    ext = THEATER_EXT[theater]
    names = [f'{shape.upper()}.png', f'{shape.upper()}.{ext}.png']
    return {'2x': any(os.path.exists(os.path.join(mod, n)) for n in names),
            '4x': any(os.path.exists(os.path.join(mod, '4x', n)) for n in names)}


def skirmish_drawn(path):
    """(edition, theater) -> set of (section, shape) phase 2 already drew."""
    if not path or not os.path.exists(path):
        return {}
    rep = json.load(open(path))
    out = {}
    for ed, e in rep['editions'].items():
        for th, t in e['theaters'].items():
            out[(ed, th)] = ({(r['section'], r['shape']) for r in t['members']},
                             {v['type'] for v in t['voxels']})
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--resources', required=True)
    ap.add_argument('--mod', required=True)
    ap.add_argument('--out', required=True)
    ap.add_argument('--asset', default=P.asset())
    ap.add_argument('--cache', default=P.work('phase2', 'work', 'retail-cache'))
    ap.add_argument('--skirmish', default=P.work('phase2', 'work', 'inventory', 'inventory.json'))
    ap.add_argument('--jobs', type=int, default=6)
    a = ap.parse_args()
    os.makedirs(a.out, exist_ok=True)
    asset = Asset(a.asset, a.cache)
    shp_index, voxel_index, _terrain = ra2hd_index(a.resources)
    campaign_index(a.resources, shp_index, voxel_index)
    skirmish = skirmish_drawn(a.skirmish)
    # Voxel pictures are named by the VXL bytes' hash; the pack's report
    # says which families they are.
    voxel_report = os.path.join(a.mod, 'hd_art', 'pack', 'voxel-report.json')
    voxel_files = ({c['identity'].upper() for c in json.load(open(voxel_report))['converted']}
                   if os.path.exists(voxel_report) else set())
    pool = cf.ThreadPoolExecutor(max_workers=a.jobs)
    report = {'editions': {}}

    for edition, names in (('ra2', campaign_maps('ra2')), ('yr', campaign_maps('yr'))):
        cfg = EDITIONS[edition]
        rules_text = asset.file(cfg['rules']).decode('latin-1')
        art_text = asset.file(cfg['art']).decode('latin-1')
        _l, base_rules, _o = parse_ini(rules_text)
        _l, art, _o = parse_ini(art_text)
        lists = type_lists(base_rules)
        kind_of = {t: k for k in ('building', 'infantry', 'vehicle', 'aircraft') for t in lists[k]}
        overlay_order = ordered_list(rules_text, 'OverlayTypes')
        ed = {'maps': {}}
        jobs = {}
        voxel_rows = {}
        for name in names:
            text = open(map_path(name), encoding='latin-1').read()
            theater, placed, overlays, _tiles = read_map(text)
            _l, msecs, _o = parse_ini(text)
            rules = dict(base_rules)
            for sec, entry in msecs.items():
                if sec in base_rules:
                    rules[sec] = [entry[0], entry[1], {**base_rules[sec][2], **entry[2]}]
            for t in task_force_types(msecs):
                if t in kind_of:
                    placed[kind_of[t]][t] += 0
            placed['overlay'] = collections.Counter(
                {overlay_order[i] if i < len(overlay_order) else f'#{i}': n for i, n in overlays.items()})
            ed['maps'][name] = {'theater': theater, 'placed': {k: sorted(v) for k, v in placed.items()}}
            for kind, ids in placed.items():
                if kind in ('overlay', 'smudge', 'terrain'):
                    # Phase 2 covered the theaters' overlays, smudges and
                    # terrain objects through the skirmish maps; listed
                    # below only when phase 2 never drew them.
                    pass
                for t in ids:
                    rule = rules.get(t, [0, 0, {}])[2]
                    image = (rule.get('image') or t).upper()
                    if kind in ('vehicle', 'aircraft') and yes(art.get(image, [0, 0, {}])[2].get('voxel')):
                        row = voxel_rows.setdefault((t, image), {'type': t, 'image': image, 'kind': kind,
                                                                  'hd': voxel_index.get(t) or voxel_index.get(image),
                                                                  'mod': t in voxel_files or image in voxel_files,
                                                                  'maps': set(), 'skirmish': False})
                        row['maps'].add(name)
                        row['skirmish'] |= t in skirmish.get((edition, theater), (set(), set()))[1]
                        continue
                    for section, img, shape in art_entries(art, rules, t):
                        role = 'body' if img == shape and section == image else ('shape' if img is None else 'anim')
                        key = (theater, section, shape)
                        j = jobs.setdefault(key, {'types': set(), 'kind': kind, 'role': role, 'maps': set()})
                        j['types'].add(t)
                        j['maps'].add(name)

        def resolve(key):
            theater, section, shape = key
            j = jobs[key]
            for mem in candidates(art, section, shape, theater,
                                  j['kind'] == 'building' and j['role'] in ('body', 'shape')):
                data = asset.file(mem, theater)
                if data is not None:
                    digest = hashlib.sha256(data).hexdigest()
                    status, pack = hd_status(shp_index, mem, digest, theater)
                    return key, mem, status, pack
            return key, None, 'missing', None
        rows = []
        for key, mem, status, pack in pool.map(resolve, sorted(jobs)):
            theater, section, shape = key
            j = jobs[key]
            drawn = skirmish.get((edition, theater), (set(), set()))[0]
            stem = mem.rsplit('.', 1)[0] if mem else shape
            rows.append({'theater': theater, 'section': section, 'shape': shape, 'member': mem,
                         'status': status, 'pack': pack, 'kind': j['kind'], 'role': j['role'],
                         'types': sorted(j['types']), 'maps': sorted(j['maps']),
                         'skirmish': (section, shape) in drawn, 'mod': mod_has(a.mod, stem, theater)})
        ed['members'] = rows
        ed['voxels'] = [dict(v, maps=sorted(v['maps'])) for v in voxel_rows.values()]
        report['editions'][edition] = ed
        counts = collections.Counter((r['status'], r['skirmish']) for r in rows)
        print(edition, len(names), 'maps', dict(counts), flush=True)

    json.dump(report, open(os.path.join(a.out, 'inventory.json'), 'w'), indent=1,
              default=lambda o: sorted(o) if isinstance(o, set) else str(o))
    write_summary(report, os.path.join(a.out, 'summary.md'))


def write_summary(report, path):
    out = ['# W5 campaign art inventory', '',
           'Generated by `phase3/tools/inventory_campaigns.py`. "Campaign-only" rows are art sections the',
           'campaign maps draw in a theater that phase 2\'s skirmish inventory did not.', '']
    for edition, ed in report['editions'].items():
        rows = [r for r in ed['members'] if r['status'] != 'missing']
        camp = [r for r in rows if not r['skirmish']]
        out += [f'## {edition.upper()}', '',
                '| | Members | HD | HD, retag | Retail | Other | HD but not in the mod |',
                '|---|---|---|---|---|---|---|']
        for label, sel in (('All drawn', rows), ('Campaign-only', camp)):
            c = collections.Counter(r['status'] for r in sel)
            gap = [r for r in sel if r['status'] in ('hd', 'hd-retag') and not r['mod']['2x']]
            out.append(f"| {label} | {len(sel)} | {c['hd']} | {c['hd-retag']} | {c['retail']} | "
                       f"{len(sel) - c['hd'] - c['hd-retag'] - c['retail']} | {len(gap)} |")
        out += ['', '### Campaign-only, HD in RA2 HD but not converted', '']
        gap = [r for r in camp if r['status'] in ('hd', 'hd-retag') and not r['mod']['2x']]
        out += [f"- {r['theater']} `{r['member']}` ({', '.join(r['types'])}; {r['status']} {r['pack']}; "
                f"{', '.join(r['maps'])})" for r in gap] or ['- none']
        out += ['', '### Campaign-only, retail (RA2 HD has no art)', '']
        ret = [r for r in camp if r['status'] in ('retail', 'sha-differs')]
        out += [f"- {r['theater']} `{r['member']}` ({', '.join(r['types'])}; {r['kind']} {r['role']}; "
                f"{r['status']}; {', '.join(r['maps'])})" for r in ret] or ['- none']
        vox = [v for v in ed['voxels'] if not v['skirmish']]
        out += ['', '### Campaign voxels not in skirmish', '']
        out += [f"- `{v['type']}` ({v['image']}): RA2 HD {v['hd'] or 'none'}, mod {'yes' if v['mod'] else 'no'}; "
                f"{', '.join(v['maps'])}" for v in vox] or ['- none']
        out.append('')
    open(path, 'w').write('\n'.join(out) + '\n')


if __name__ == '__main__':
    sys.exit(main())
