#!/usr/bin/env python3
"""Phase 2, W2.1: per-theater inventory of the art skirmish draws against
RA2 HD's coverage.

For each edition (YR: missionsmd.pkt + rulesmd/artmd, RA2: missions.pkt +
rules/art) and each theater it reads:

- the shipped skirmish maps (the PKT's [MultiMaps] list) and, per map, its
  theater and the object types it places ([Structures], [Units],
  [Infantry], [Aircraft], [Terrain], [Smudge], OverlayPack);
- the object types skirmish can build (rules types with an Owner= and a
  TechLevel from 1 to 10);
- for every art section those types reach (image, buildup, bib, building
  anims), the SHP member VERA loads in that theater (the phase-1
  converter's lookup), its retail SHA-256 and RA2 HD's status:
    hd           a manifest for this theater (or theater-free) matches;
    hd-retag     a manifest of another theater describes the same bytes
                 (the converter's theater filter must accept it);
    sha-differs  RA2 HD has the member, but for other bytes;
    retail       RA2 HD never authored it;
    missing      VERA finds no file (not drawn in this theater);
- voxel vehicles against RA2 HD's voxel families;
- terrain: the theater INI's tile members against RA2 HD's registered
  terrain-pack members.

Effects (rules [Animations] not reached from a building) are reported
separately (owner decision: HD where RA2 HD has them).

Usage: inventory_theaters.py --resources GAMERESOURCES --out DIR
       [--asset BIN] [--cache DIR] [--jobs N]
Writes DIR/inventory.json and DIR/summary.md. Reads retail data only
through VERA20K's `asset` tool; writes nothing else.
"""
import os as _os, sys as _sys
_sys.path.insert(0, _os.path.join(_os.path.dirname(_os.path.abspath(__file__)), '..'))
import ra2hd_paths as P  # noqa: E402  paths from ra2hd/config.toml
import argparse
import base64
import collections
import concurrent.futures as cf
import glob
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'phase1'))
from convert_pictures import (THEATER_EXT, THEATER_LETTER, parse_ini, picture_candidates,  # noqa: E402
                              member_of, sub_letter, takes_letter, yes)

THEATERS = ['TEMPERATE', 'SNOW', 'URBAN', 'NEWURBAN', 'DESERT', 'LUNAR']
EDITIONS = {
    'yr': {'pkt': 'missionsmd.pkt', 'rules': 'rulesmd.ini', 'art': 'artmd.ini',
           'theater_ini': {'TEMPERATE': 'temperatmd.ini', 'SNOW': 'snowmd.ini', 'URBAN': 'urbanmd.ini',
                           'NEWURBAN': 'urbannmd.ini', 'DESERT': 'desertmd.ini', 'LUNAR': 'lunarmd.ini'}},
    'ra2': {'pkt': 'missions.pkt', 'rules': 'rules.ini', 'art': 'art.ini',
            'theater_ini': {'TEMPERATE': 'temperat.ini', 'SNOW': 'snow.ini', 'URBAN': 'urban.ini'}},
}
TYPE_LISTS = {'BuildingTypes': 'building', 'InfantryTypes': 'infantry', 'VehicleTypes': 'vehicle',
              'AircraftTypes': 'aircraft', 'OverlayTypes': 'overlay', 'TerrainTypes': 'terrain',
              'SmudgeTypes': 'smudge', 'Animations': 'anim'}
MAP_SECTIONS = {'Structures': ('building', 1), 'Units': ('vehicle', 1), 'Infantry': ('infantry', 1),
                'Aircraft': ('aircraft', 1), 'Smudge': ('smudge', 0)}
# Building art keys whose value is another art section VERA draws.
BUILDING_ANIM_KEYS = re.compile(r'^(active|idle|production|super|special|deploying|underdoor|roof|'
                                r'underroof|outofpower|turret)[a-z]*anim[a-z]*$')
SHAPE_KEYS = ('buildup', 'bibshape', 'deployinganim', 'roofdeployinganim', 'underdooranim', 'underroofdooranim')


# ------------------------------------------------------------ retail -------
class Asset:
    def __init__(self, binary, cache):
        self.binary, self.cache = binary, cache
        self.repo = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(binary))))

    def run(self, *args):
        r = subprocess.run([self.binary, *args], capture_output=True, text=True, cwd=self.repo)
        try:
            return json.loads(r.stdout)
        except Exception:
            return {'error': (r.stdout + r.stderr)[-300:]}

    def file(self, name, theater='TEMPERATE', all_mixes=False):
        """Retail bytes of `name` as VERA resolves it in `theater`, or None.
        `all_mixes` also mounts archives YR's startup skips (RA2's MULTI.MIX)."""
        folder = os.path.join(self.cache, theater.lower() + ('-all' if all_mixes else ''))
        path = os.path.join(folder, name.lower())
        miss = path + '.missing'
        if os.path.exists(path):
            return open(path, 'rb').read()
        if os.path.exists(miss):
            return None
        os.makedirs(folder, exist_ok=True)
        # A private folder per call: two sections can share a member.
        tmp = tempfile.mkdtemp(prefix='_tmp_', dir=folder)
        got = self.run('extract', name, '--theater', THEATER_EXT[theater], '--out', tmp,
                       *(['--all-mixes'] if all_mixes else []))
        if 'path' not in got:
            shutil.rmtree(tmp, ignore_errors=True)
            open(miss, 'w').close()
            return None
        data = open(got['path'], 'rb').read()
        os.replace(got['path'], path)
        shutil.rmtree(tmp, ignore_errors=True)
        return data


# --------------------------------------------------------------- maps ------
def lcw_decode(src, size):
    """Westwood format80 (LCW), as used by OverlayPack chunks."""
    out, i = bytearray(), 0
    while i < len(src) and len(out) < size:
        cmd = src[i]
        i += 1
        if cmd & 0x80 == 0:
            count = ((cmd & 0x70) >> 4) + 3
            rel = ((cmd & 0x0F) << 8) | src[i]
            i += 1
            for _ in range(count):
                out.append(out[len(out) - rel])
        elif cmd & 0x40 == 0:
            count = cmd & 0x3F
            if count == 0:
                break
            out += src[i:i + count]
            i += count
        else:
            if cmd == 0xFE:
                count = src[i] | src[i + 1] << 8
                out += bytes([src[i + 2]]) * count
                i += 3
                continue
            if cmd == 0xFF:
                count = src[i] | src[i + 1] << 8
                i += 2
            else:
                count = (cmd & 0x3F) + 3
            pos = src[i] | src[i + 1] << 8
            i += 2
            for k in range(count):
                out.append(out[pos + k])
    return bytes(out)


def lzo1x_decode(src):
    """LZO1X decompression (the format of IsoMapPack5 chunks), per LZO.TXT."""
    dst, ip, state = bytearray(), 0, 0
    if src[0] > 17:
        t = src[0] - 17
        dst += src[1:1 + t]
        ip, state = 1 + t, (4 if t >= 4 else t)
    while ip < len(src):
        t = src[ip]
        ip += 1
        if t < 16:
            if state == 0:
                if t == 0:
                    while src[ip] == 0:
                        t += 255
                        ip += 1
                    t += 15 + src[ip]
                    ip += 1
                t += 3
                dst += src[ip:ip + t]
                ip += t
                state = 4
                continue
            if state < 4:
                pos, length = len(dst) - 1 - (t >> 2) - (src[ip] << 2), 2
            else:
                pos, length = len(dst) - 2049 - (t >> 2) - (src[ip] << 2) + 0, 3
            ip += 1
        elif t >= 64:
            pos, length = len(dst) - 1 - ((t >> 2) & 7) - (src[ip] << 3), (t >> 5) + 1
            ip += 1
        elif t >= 32:
            length = t & 31
            if length == 0:
                while src[ip] == 0:
                    length += 255
                    ip += 1
                length += 31 + src[ip]
                ip += 1
            length += 2
            d = src[ip] | src[ip + 1] << 8
            ip += 2
            pos = len(dst) - 1 - (d >> 2)
        else:
            length = t & 7
            if length == 0:
                while src[ip] == 0:
                    length += 255
                    ip += 1
                length += 7 + src[ip]
                ip += 1
            length += 2
            d = src[ip] | src[ip + 1] << 8
            ip += 2
            pos = len(dst) - ((t & 8) << 11) - (d >> 2)
            if pos == len(dst):
                break
            pos -= 0x4000
        for k in range(length):
            dst.append(dst[pos + k])
        state = src[ip - 2] & 3
        dst += src[ip:ip + state]
        ip += state
    return bytes(dst)


def iso_tiles(pack_lines):
    """Tile index -> cell count of a map's IsoMapPack5 (11-byte cells)."""
    raw = base64.b64decode(''.join(pack_lines))
    data, i = bytearray(), 0
    while i + 4 <= len(raw):
        csize = raw[i] | raw[i + 1] << 8
        data += lzo1x_decode(raw[i + 4:i + 4 + csize])
        i += 4 + csize
    tiles = collections.Counter()
    for off in range(0, len(data) - 10, 11):
        tile = int.from_bytes(data[off + 4:off + 8], 'little', signed=True)
        tiles[0 if tile in (-1, 0xFFFF) else tile] += 1
    return tiles


def overlay_indices(pack_lines):
    raw = base64.b64decode(''.join(pack_lines))
    out, i = bytearray(), 0
    while i + 4 <= len(raw):
        csize, usize = raw[i] | raw[i + 1] << 8, raw[i + 2] | raw[i + 3] << 8
        out += lcw_decode(raw[i + 4:i + 4 + csize], usize)
        i += 4 + csize
    return collections.Counter(b for b in out if b != 0xFF)


def read_map(text):
    """Theater and placed object ids of a map."""
    sections, cur = collections.defaultdict(list), None
    for raw in text.split('\n'):
        line = raw.split(';', 1)[0].strip()
        m = re.match(r'^\[([^\]]+)\]', line)
        if m:
            cur = m.group(1).strip()
            continue
        if cur and '=' in line:
            k, v = line.split('=', 1)
            sections[cur].append((k.strip(), v.strip()))
    theater = next((v.upper() for k, v in sections.get('Map', []) if k.lower() == 'theater'), None)
    placed = collections.defaultdict(collections.Counter)
    for sec, (kind, col) in MAP_SECTIONS.items():
        for _k, v in sections.get(sec, []):
            parts = v.split(',')
            if len(parts) > col:
                placed[kind][parts[col].strip().upper()] += 1
    for _k, v in sections.get('Terrain', []):
        placed['terrain'][v.strip().upper()] += 1
    pack = [v for _k, v in sorted(sections.get('OverlayPack', []), key=lambda kv: int(kv[0]) if kv[0].isdigit() else 0)]
    overlays = overlay_indices(pack) if pack else collections.Counter()
    iso = [v for _k, v in sorted(sections.get('IsoMapPack5', []), key=lambda kv: int(kv[0]) if kv[0].isdigit() else 0)]
    return theater, placed, overlays, (iso_tiles(iso) if iso else collections.Counter())


def map_list(pkt_text):
    _l, secs, _o = parse_ini(pkt_text)
    return [v for _k, v in secs.get('MultiMaps', [0, 0, {}])[2].items()]


# -------------------------------------------------------------- rules ------
def type_lists(rules):
    lists = {}
    for sec, kind in TYPE_LISTS.items():
        entry = rules.get(sec)
        lists[kind] = [v.upper() for v in entry[2].values()] if entry else []
    return lists


def ordered_list(text, section):
    """A rules list in file order (parse_ini keeps the first key only)."""
    out, cur = [], None
    for raw in text.split('\n'):
        line = raw.split(';', 1)[0].strip()
        m = re.match(r'^\[([^\]]+)\]', line)
        if m:
            cur = m.group(1).strip()
            continue
        if cur == section and '=' in line:
            out.append(line.split('=', 1)[1].strip().upper())
    return out


def buildable(rules, ids):
    out = []
    for t in ids:
        e = rules.get(t, [0, 0, {}])[2]
        try:
            tech = int(e.get('techlevel', '-1'))
        except ValueError:
            tech = -1
        if e.get('owner') and 1 <= tech <= 10:
            out.append(t)
    return out


REACH_KEYS = ('deploysinto', 'undeploysinto', 'freeunit', 'spawns', 'unloadingclass')
GENERAL_LIST_KEYS = ('baseunit', 'harvesterunit', 'padaircraft', 'allyparadropinf', 'sovparadropinf',
                     'yuriparadropinf', 'amerparadropinf', 'animtoinfantry', 'secretinfantry',
                     'secretunits', 'secretbuildings', 'repairbay', 'shipyard', 'wallTower'.lower())


def add_reached(rules, lists, built):
    """Types skirmish shows without building them: MCV deploys, free units,
    spawned aircraft, harvester unload art, paradrops, crate secrets."""
    kind_of = {t: k for k in ('building', 'infantry', 'vehicle', 'aircraft') for t in lists[k]}
    general = rules.get('General', [0, 0, {}])[2]
    todo = [v.strip().upper() for key in GENERAL_LIST_KEYS for v in general.get(key, '').split(',') if v.strip()]
    todo += [t for ids in built.values() for t in ids]
    seen = set()
    while todo:
        t = todo.pop()
        if t in seen:
            continue
        seen.add(t)
        k = kind_of.get(t)
        if k and t not in built[k]:
            built[k].append(t)
        e = rules.get(t, [0, 0, {}])[2]
        for key in REACH_KEYS:
            todo += [v.strip().upper() for v in e.get(key, '').split(',') if v.strip()]


# ------------------------------------------------------------ RA2 HD -------
def ra2hd_index(resources):
    """member -> [(theater, sha256, pack)] over hd-packs and every theater's
    environment pack; voxel identities; terrain members per theater."""
    shp = collections.defaultdict(list)
    for path in glob.glob(os.path.join(resources, 'hd-packs', '*', '*', 'manifest.json')):
        m = json.load(open(path))
        s = m.get('source') or {}
        if s.get('kind') == 'resolved-shp-member' and m.get('variants'):
            shp[s['member'].lower()].append((s.get('theater'), s['sha256'], path.split(os.sep)[-3]))
    for sel in glob.glob(os.path.join(resources, 'environment*-selection.json')):
        rev = json.load(open(sel))['revision']
        for path in glob.glob(os.path.join(resources, 'environment-packs', rev, 'members', '*', 'manifest.json')):
            m = json.load(open(path))
            s = m.get('source') or {}
            if s.get('kind') == 'resolved-shp-member' and m.get('variants'):
                shp[s['member'].lower()].append((s.get('theater'), s['sha256'], 'env:' + rev))
    voxels = {}
    for path in glob.glob(os.path.join(resources, 'hd-packs', '*', '*', 'manifest.json')):
        m = json.load(open(path))
        ident = m.get('identity') or m.get('unit')
        if m.get('schema') == 'unit-vxl-family-v1' or (m.get('unit') and m.get('parts')):
            voxels[ident.upper()] = path.split(os.sep)[-3]
    terrain = collections.defaultdict(dict)
    for path in glob.glob(os.path.join(resources, 'terrain-packs', '*', 'manifest.json')):
        m = json.load(open(path))
        for g in m.get('groups', []):
            for mem in g.get('members', []):
                terrain[m['theater']][mem['member'].lower()] = mem.get('sourceHashes', {})
    return shp, voxels, terrain


def hd_status(index, member, digest, theater):
    entries = index.get(member, [])
    if not entries:
        return 'retail', None
    for th, sha, pack in entries:
        if sha == digest and th in (theater, None):
            return 'hd', pack
    for th, sha, pack in entries:
        if sha == digest:
            return 'hd-retag', f'{pack} ({th})'
    return 'sha-differs', ', '.join(sorted({p for _t, _s, p in entries}))


# ----------------------------------------------------------- art walk ------
def art_entries(art, rules, type_id):
    """(art section, image, shape name) triples a type draws."""
    rule = rules.get(type_id, [0, 0, {}])[2]
    image = (rule.get('image') or type_id).upper()
    entry = art.get(image, [0, 0, {}])[2]
    out = [(image, image, image)]
    for key in SHAPE_KEYS:
        if entry.get(key):
            out.append((image, None, entry[key].upper()))
    for key, value in entry.items():
        if BUILDING_ANIM_KEYS.match(key) and value and value.upper() in art:
            anim = value.upper()
            sub = art[anim][2]
            out.append((anim, (sub.get('image') or anim).upper(), (sub.get('image') or anim).upper()))
    return out


def candidates(art, section, shape, theater, building_shape=False):
    """Members VERA tries, in order. A building body or shape loads by the
    building names first (theater letter, then G: `building_shp_names`),
    whatever its NewTheater= says; everything else by its picture lookup."""
    entry = art.get(section, [0, 0, {}])[2]
    upper = shape.upper()
    building = [(sub_letter(upper, THEATER_LETTER[theater]) if takes_letter(upper) else upper).lower() + '.shp',
                sub_letter(upper, 'G').lower() + '.shp']
    picture = [member_of(c) for c in picture_candidates(entry, shape, theater)]
    order = building + picture if building_shape else picture + building
    return list(dict.fromkeys(order))


# --------------------------------------------------------------- main ------
def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--resources', required=True)
    ap.add_argument('--out', required=True)
    ap.add_argument('--asset', default=P.asset())
    ap.add_argument('--cache', default=P.work('phase2', 'work', 'retail-cache'))
    ap.add_argument('--jobs', type=int, default=6)
    a = ap.parse_args()
    os.makedirs(a.out, exist_ok=True)
    asset = Asset(a.asset, a.cache)
    shp_index, voxel_index, terrain_index = ra2hd_index(a.resources)
    pool = cf.ThreadPoolExecutor(max_workers=a.jobs)
    report = {'editions': {}}

    for edition, cfg in EDITIONS.items():
        rules_text = asset.file(cfg['rules']).decode('latin-1')
        art_text = asset.file(cfg['art']).decode('latin-1')
        _l, rules, _o = parse_ini(rules_text)
        _l, art, _o = parse_ini(art_text)
        lists = type_lists(rules)
        overlay_order = ordered_list(rules_text, 'OverlayTypes')
        # Maps.
        names = map_list(asset.file(cfg['pkt']).decode('latin-1'))

        def load_map(name):
            data = asset.file(name.lower() + '.map', all_mixes=edition == 'ra2')
            if data is None:
                return name, None
            return name, read_map(data.decode('latin-1'))
        maps = {}
        for name, got in pool.map(load_map, names):
            if got is None:
                maps[name] = {'error': 'not found'}
                continue
            theater, placed, overlays, tiles = got
            placed['overlay'] = collections.Counter(
                {overlay_order[i] if i < len(overlay_order) else f'#{i}': n for i, n in overlays.items()})
            maps[name] = {'theater': theater, 'placed': {k: dict(v) for k, v in placed.items()},
                          'tiles': dict(tiles)}
        built = {kind: buildable(rules, lists[kind]) for kind in ('building', 'infantry', 'vehicle', 'aircraft')}
        add_reached(rules, lists, built)
        ed = {'maps': maps, 'buildable': built, 'theaters': {}}

        for theater in THEATERS:
            tmaps = [n for n, m in maps.items() if m.get('theater') == theater]
            if not tmaps and theater not in cfg['theater_ini']:
                continue
            # Types drawn: buildable everywhere + placed on this theater's maps.
            drawn = collections.defaultdict(set)
            for kind, ids in built.items():
                drawn[kind].update(ids)
            for n in tmaps:
                for kind, ids in maps[n]['placed'].items():
                    drawn[kind].update(ids)
            # Art members.
            jobs = {}
            voxel_rows = []
            for kind, ids in drawn.items():
                for t in sorted(ids):
                    rule = rules.get(t, [0, 0, {}])[2]
                    image = (rule.get('image') or t).upper()
                    if kind in ('vehicle', 'aircraft') and yes(art.get(image, [0, 0, {}])[2].get('voxel')):
                        voxel_rows.append({'type': t, 'image': image, 'kind': kind,
                                           'hd': voxel_index.get(t) or voxel_index.get(image)})
                        continue
                    for section, img, shape in art_entries(art, rules, t):
                        role = 'body' if img == shape and section == image else ('shape' if img is None else 'anim')
                        jobs.setdefault((section, shape), {'types': set(), 'kind': kind, 'role': role})
                        jobs[(section, shape)]['types'].add(t)

            def resolve(key):
                section, shape = key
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
                j = jobs[key]
                rows.append({'section': key[0], 'shape': key[1], 'member': mem, 'status': status, 'pack': pack,
                             'kind': j['kind'], 'role': j['role'], 'types': sorted(j['types'])})
            # Effects: animations not reached from a building.
            reached = {r['section'] for r in rows}
            effect_rows = []
            for anim in lists['anim']:
                if anim in reached:
                    continue
                entry = art.get(anim, [0, 0, {}])[2]
                shape = (entry.get('image') or anim).upper()
                hits = [m for m in (member_of(c) for c in picture_candidates(entry, shape, theater)) if m in shp_index]
                effect_rows.append({'anim': anim, 'hd_members': hits})
            # Terrain.
            terrain = {}
            tini_name = cfg['theater_ini'].get(theater)
            tini = asset.file(tini_name, theater) if tini_name else None
            if tini:
                _l, tsecs, torder = parse_ini(tini.decode('latin-1'))
                ext = THEATER_EXT[theater]
                registered = terrain_index.get(theater, {})
                sets, index_member, first = [], {}, 0
                for sec in torder:
                    if not re.match(r'^TileSet\d+$', sec, re.I):
                        continue
                    e = tsecs[sec][2]
                    digits = re.match(r'\d+', e.get('tilesinset', ''))
                    n = int(digits.group()) if digits else 0
                    for i in range(n):
                        index_member[first + i] = f"{e.get('filename', '').lower()}{i + 1:02d}.{ext}"
                    first += n
                    fname = e.get('filename', '')
                    digits = re.match(r'\d+', e.get('tilesinset', ''))
                    count = int(digits.group()) if digits else 0
                    if not fname or count <= 0:
                        continue
                    mems = [f'{fname.lower()}{i:02d}.{ext}' for i in range(1, count + 1)]
                    have = [m for m in mems if m in registered]
                    sets.append({'set': sec, 'name': e.get('setname', ''), 'file': fname, 'tiles': count,
                                 'registered': len(have)})
                used, used_cells = collections.Counter(), collections.Counter()
                for n in tmaps:
                    for idx, cells in maps[n]['tiles'].items():
                        mem = index_member.get(int(idx), f'#{idx}')
                        used[mem] += 1
                        used_cells[mem] += cells
                unreg = {m: c for m, c in used_cells.items() if m not in registered}
                terrain = {'ini': tini_name, 'sets': sets,
                           'map_members': len(used), 'map_members_registered': sum(1 for m in used if m in registered),
                           'map_cells': sum(used_cells.values()),
                           'map_cells_registered': sum(c for m, c in used_cells.items() if m in registered),
                           'unregistered_by_cells': sorted(unreg.items(), key=lambda kv: -kv[1])[:60],
                           'tiles': sum(s['tiles'] for s in sets),
                           'registered': sum(s['registered'] for s in sets),
                           'registered_total_in_pack': len(registered)}
            ed['theaters'][theater] = {'maps': tmaps, 'members': rows, 'voxels': voxel_rows,
                                       'effects': effect_rows, 'terrain': terrain}
            counts = collections.Counter(r['status'] for r in rows)
            print(edition, theater, len(tmaps), 'maps', dict(counts),
                  'voxels hd', sum(1 for v in voxel_rows if v['hd']), '/', len(voxel_rows),
                  'terrain', terrain.get('registered'), '/', terrain.get('tiles'),
                  'map tiles', terrain.get('map_members_registered'), '/', terrain.get('map_members'),
                  'cells %.1f%%' % (100 * terrain.get('map_cells_registered', 0) / max(1, terrain.get('map_cells', 0))),
                  flush=True)
        report['editions'][edition] = ed

    def default(o):
        return sorted(o) if isinstance(o, set) else str(o)
    json.dump(report, open(os.path.join(a.out, 'inventory.json'), 'w'), indent=1, default=default)


if __name__ == '__main__':
    sys.exit(main())
