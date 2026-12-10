"""Mission browser previews: each composed loading page (800x520 body at 2x)
scaled to 640x416 PNG, named by its map (all01umd.png).

usage: python3 make_mission_thumbs.py <loading-composed root> <out dir>
"""
import pathlib
import sys

from PIL import Image

SIZE = (640, 416)


def main():
    root, out = map(pathlib.Path, sys.argv[1:3])
    out.mkdir(parents=True, exist_ok=True)
    count = 0
    for page in sorted(root.glob("*/*/loading-2x.png")):
        image = Image.open(page).convert("RGB").resize(SIZE, Image.LANCZOS)
        image.save(out / f"{page.parent.name.lower()}.png", optimize=True)
        count += 1
    print(f"{count} previews in {out}")


if __name__ == "__main__":
    main()
