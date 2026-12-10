#!/usr/bin/env python3
"""Phase 2 check map: a multiplayer map turned into a single-player scenario
whose player (Americans) starts with a small Allied base, so the sidebar
fills with cameos for still screenshots (cameo names, HD sidebar), and the
map revealed. Run with a spawn.ini of IsSinglePlayer=yes.
Usage: make_base_map.py IN.map OUT.map RX RY [allied|yuri]"""
import re
import sys

inp, out, rx, ry = sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4])
side = sys.argv[5] if len(sys.argv) > 5 else 'allied'

text = open(inp, 'rb').read().decode('latin-1').replace('\r\n', '\n')

# (type, dx, dy) around the origin cell.
BASES = {
    'allied': ('Americans', [('GACNST', 0, 0), ('GAPOWR', 5, 0), ('GAPOWR', 8, 0), ('GAPILE', 11, 0),
                             ('GAREFN', 0, 5), ('GAWEAP', 5, 5), ('GAAIRC', 11, 4)]),
    'yuri': ('YuriCountry', [('YACNST', 0, 0), ('YAPOWR', 5, 0), ('YAPOWR', 8, 0), ('YABRCK', 11, 0),
                             ('YAREFN', 0, 5), ('YAWEAP', 5, 5), ('YATECH', 11, 4)]),
}
COUNTRY, BASE = BASES[side]


def section_set(text, name, lines):
    """Replace or add [name] with lines."""
    body = '\n'.join(lines) + '\n'
    pat = re.compile(r'^\[' + re.escape(name) + r'\]\n(?:(?!\[).*\n?)*', re.M)
    if pat.search(text):
        return pat.sub('[' + name + ']\n' + body + '\n', text, count=1)
    return text.rstrip('\n') + '\n\n[' + name + ']\n' + body


def section_add(text, name, key, value):
    m = re.search(r'^\[' + re.escape(name) + r'\]\n', text, re.M)
    if not m:
        return text.rstrip('\n') + f'\n\n[{name}]\n{key}={value}\n'
    return text[:m.end()] + f'{key}={value}\n' + text[m.end():]


text = section_add(text, 'Basic', 'Player', 'Americans')
text = section_set(text, 'Houses', ['0=Americans', '1=Neutral', '2=Special'])
for house, color, control in (('Americans', 'DarkBlue', 'yes'), ('Neutral', 'Grey', 'no'),
                              ('Special', 'Grey', 'no')):
    text = section_set(text, house, [
        'IQ=0', 'Edge=North', f'Color={color}', f'Allies={house}',
        f'Country={COUNTRY if house == "Americans" else house}',
        'Credits=100', 'NodeCount=0', 'TechLevel=10', 'PercentBuilt=100',
        f'PlayerControl={control}'])
existing = re.search(r'^\[Structures\]\n((?:(?!\[).*\n?)*)', text, re.M)
lines = [l for l in (existing.group(1).splitlines() if existing else []) if '=' in l]
start = len(lines)
for i, (kind, dx, dy) in enumerate(BASE):
    lines.append(f'{start + i}=Americans,{kind},256,{rx + dx},{ry + dy},64,None,0,0,1,0,0,'
                 'None,None,None,0,0')
text = section_set(text, 'Structures', lines)
# Reveal the map at once (trigger action 16).
text = section_add(text, 'Triggers', 'BASEREV', 'Neutral,<none>,BASEREV,0,1,1,1,0')
text = section_add(text, 'Events', 'BASEREV', '1,13,0,0')
text = section_add(text, 'Actions', 'BASEREV', '1,16,0,0,0,0,0,0,A')
text = section_add(text, 'Tags', 'GBASEREV', '0,GBASEREV,BASEREV')
open(out, 'wb').write(text.replace('\n', '\r\n').encode('latin-1'))
print('ok', len(BASE), 'buildings at', (rx, ry))
