#!/usr/bin/env python3
"""Phase 4, P6 (topic 43): the HD mod's art INIs as additions to retail.

The mod's `art.ini` / `artmd.ini` are the retail INIs with `Picture=` /
`PictureSize=` lines inserted right after section headers, nothing else
changed. The public edition ships no retail bytes, so this writes the
inserted lines alone, `<out>/hd_art/ini/<name>` (a section header per
block, then its lines, CRLF, latin-1), which the fork puts back after the
same headers of the player's retail INI when the game reads it
(`vera20k/src/rules/ra2hd_art_additions.rs`). It checks that putting them
back gives the mod's file byte for byte, and fails otherwise.

Usage: make_art_additions.py --retail DIR --mod MOD [--out OUT]
  DIR holds the retail art.ini and artmd.ini (`asset extract art.ini`,
  `asset extract artmd.ini`); OUT defaults to MOD.
"""

import os as _os, sys as _sys
_sys.path.insert(0, _os.path.join(_os.path.dirname(_os.path.abspath(__file__)), '..'))
import ra2hd_paths as P  # noqa: E402  paths from ra2hd/config.toml
import argparse
import difflib
import os
import sys

NAMES = ('art.ini', 'artmd.ini')


def header(line):
    """The section name of a header line, else None."""
    text = line.strip()
    if text.startswith('[') and ']' in text:
        return text[1:text.index(']')]
    return None


def apply(retail, additions):
    """Retail lines with each block's lines after the first header of its
    section that has not taken a block yet (mirrors the Rust reader)."""
    blocks = {}
    order = []
    name = None
    for line in additions:
        section = header(line)
        if section is not None:
            name = section
            blocks.setdefault(name, [])
            order.append(name)
            continue
        if name is None:
            raise ValueError(f'line before any section: {line!r}')
        blocks[name].append(line)
    out = []
    for line in retail:
        out.append(line)
        section = header(line)
        if section is not None and section in blocks:
            out.extend(blocks.pop(section))
    if blocks:
        raise ValueError(f'sections not in retail: {sorted(blocks)[:5]}')
    return out


def additions_for(retail, mod):
    sm = difflib.SequenceMatcher(None, retail, mod, autojunk=False)
    out = []
    seen = set()
    for tag, i1, i2, j1, j2 in sm.get_opcodes():
        if tag == 'equal':
            continue
        if tag != 'insert':
            raise ValueError(f'{tag} at retail line {i1 + 1}: only insertions are additions')
        section = header(retail[i1 - 1]) if i1 > 0 else None
        if section is None:
            raise ValueError(f'insertion at retail line {i1 + 1} not right after a header')
        if section in seen:
            raise ValueError(f'two insertions for [{section}]')
        seen.add(section)
        out.append(f'[{section}]\r\n')
        out.extend(mod[j1:j2])
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--retail', required=True)
    ap.add_argument('--mod', default=P.get('mod'))
    ap.add_argument('--out')
    a = ap.parse_args()
    out_dir = os.path.join(a.out or a.mod, 'hd_art', 'ini')
    os.makedirs(out_dir, exist_ok=True)
    for name in NAMES:
        read = lambda path: open(path, 'rb').read().decode('latin-1').splitlines(True)
        retail = read(os.path.join(a.retail, name))
        mod = read(os.path.join(a.mod, name))
        additions = additions_for(retail, mod)
        if apply(retail, additions) != mod:
            sys.exit(f'{name}: the additions do not give the mod file back')
        open(os.path.join(out_dir, name), 'wb').write(''.join(additions).encode('latin-1'))
        sections = sum(1 for line in additions if header(line) is not None)
        print(f'{name}: {sections} sections, {len(additions) - sections} lines')


if __name__ == '__main__':
    main()
