#!/usr/bin/env python3
"""Phase-3 W2: put the HD campaign loading art in the mod's shell pack.

VERA packs every loading piece from its retail pixels and, with the HD
menus on, takes a picture `hd_art/pack/shell/<frame hash>.png` (a whole
multiple of the piece) instead (fork topic 17). The hashes come from
`VERA20K_HD_DUMP_SHELL` dumps of each mission's start, one folder per
mission (`<dumps>/<MISSION>/<hash>.rgba`). Per mission:

- the 800x520 background (LS800...) -> the composed HD page
  (`compose_loading_pages.py`), 4x where rendered, else 2x;
- the 800x40 title strip and progress bar, and the 456x25 progress fill,
  -> `render_loading_chrome.mjs`'s title, empty bar and the full bar's
  groove (x 164..628 squeezed to the fill's 456: VERA draws the fill at
  the bar's (164, 7); the HD groove runs 172..628).

Usage: pack_loading_pages.py <dumps> <composed root> <chrome dir> <shell pack dir>
Writes a report of what it placed to stdout.
"""
import struct
import sys
from pathlib import Path

from PIL import Image

# The retail pieces seen in every mission's dump, by what they are.
TITLE, BAR = "title", "bar"


def piece(path):
    data = path.read_bytes()
    w, h = struct.unpack("<HH", data[:4])
    return w, h, Image.frombytes("RGBA", (w, h), data[4:])


def classify_strip(image):
    # The bar's ends have red wires; the title strip is grey and black.
    pixels = image.convert("RGB").getdata()
    red = sum(1 for r, g, b in pixels if r > 120 and g < 60 and b < 60)
    return BAR if red > 50 else TITLE


def edition_of(mission):
    return "yr" if mission.endswith("MD") else "ra2"


def main():
    dumps, composed, chrome, shell = (Path(p) for p in sys.argv[1:5])
    shell.mkdir(parents=True, exist_ok=True)
    density = 4
    title = Image.open(chrome / f"title-{density}x.png").convert("RGBA")
    bar = Image.open(chrome / f"bar-empty-{density}x.png").convert("RGBA")
    full = Image.open(chrome / f"bar-full-{density}x.png").convert("RGBA")
    fill = full.crop((164 * density, 7 * density, 628 * density, 32 * density)).resize(
        (456 * density, 25 * density), Image.LANCZOS)
    placed = {}
    for mission_dir in sorted(p for p in dumps.iterdir() if p.is_dir()):
        mission = mission_dir.name
        backgrounds = []
        for path in sorted(mission_dir.glob("*.rgba")):
            w, h, image = piece(path)
            target = shell / f"{path.stem}.png"
            if (w, h) == (800, 520):
                backgrounds.append(path.stem)
            elif (w, h) == (800, 40):
                kind = classify_strip(image)
                if path.stem not in placed:
                    (title if kind == TITLE else bar).save(target, optimize=True)
                    placed[path.stem] = f"loading {kind} strip"
            elif (w, h) == (456, 25):
                if path.stem not in placed:
                    fill.save(target, optimize=True)
                    placed[path.stem] = "loading progress fill"
        if len(backgrounds) != 1:
            print(f"{mission}: {len(backgrounds)} 800x520 pieces, skipped")
            continue
        folder = composed / edition_of(mission) / mission.lower()
        page = folder / "loading-4x.png"
        if not page.exists():
            page = folder / "loading-2x.png"
        if not page.exists():
            print(f"{mission}: no composed page, skipped")
            continue
        stem = backgrounds[0]
        if stem in placed:
            print(f"{mission}: background {stem} shared with {placed[stem]}, kept the first")
            continue
        Image.open(page).convert("RGB").save(shell / f"{stem}.png", optimize=True)
        placed[stem] = f"loading page {mission} ({page.name})"
    for stem, what in sorted(placed.items(), key=lambda item: item[1]):
        print(f"{stem} {what}")


if __name__ == "__main__":
    main()
