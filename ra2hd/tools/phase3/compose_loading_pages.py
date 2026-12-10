#!/usr/bin/env python3
"""Phase-3 W2: compose each mission's HD loading body (800x520 logical).

Paints the world backdrop the way the Electron app's
`paintCampaignBackdrop` does for an 800x520 viewport (one longitude cycle
registered by the mission's locators, the mission grid on top), then lays
the mission foreground (rendered by render_loading_pages.mjs) over it.
Missions without their own world use the shared legacy world (scale 0.8,
Washington at the retail locator, the sheet's red grid).

Usage: compose_loading_pages.py <campaign root> <pages root> <output root>
  output: <output root>/<edition>/<mission>/loading-<density>x.png (RGB)
       compose_loading_pages.py --wide <campaign root> <output root> [width]
  output: <output root>/<edition>/<mission>/wide-2x.png (RGB): the world
  and grid alone (no foreground) on a <width>x520 logical band (default
  1600) whose middle 800 columns are the page's, as the Electron app
  paints a wide window; VERA draws it beside the page (fork topic 36).
"""
import os as _os, sys as _sys
_sys.path.insert(0, _os.path.join(_os.path.dirname(_os.path.abspath(__file__)), '..'))
import ra2hd_paths as P  # noqa: E402  paths from ra2hd/config.toml
import json
import sys
from pathlib import Path

from PIL import Image, ImageDraw

W, H = 800, 520
ELECTRON = Path(P.get('electron'))
LEGACY_WORLD = ELECTRON / "public/res/presentation/campaign-backdrop-world-r2a.png"
SOURCE_WIDTH = 1760


def registration(world, width=W):
    scale = world.get("scale", 0.8) if world else 0.8
    sx, sy = world.get("sourceLocator", [520, 248]) if world else [520, 248]
    nx, ny = world.get("nativeLocator", [264, 160]) if world else [264, 160]
    return scale, (width - W) / 2 + nx - sx * scale, ny - sy * scale


def line(draw, d, xy, ink):
    draw.line([(v * d) for v in xy], fill=ink, width=max(1, round(1.6 * d)))


def paint(world, image, d, width=W):
    canvas = Image.new("RGB", (width * d, H * d), (0, 0, 0))
    draw = ImageDraw.Draw(canvas)
    scale, mx, my = registration(world, width)
    mh = 821 * scale
    if world is None:
        # Legacy sheet: its uneven grid extended to the edges, then the crop.
        step = 190 * scale

        def extend(positions, origin, limit):
            lines = [origin + at * scale for at in positions]
            first, last = lines[0], lines[-1]
            at = first - step
            while at > 0:
                lines.append(at)
                at -= step
            at = last + step
            while at < limit:
                lines.append(at)
                at += step
            return [v for v in lines if 0 <= v <= limit]

        for x in extend([119.5, 305, 467, 648, 804.5, 957, 1110, 1266.5, 1433.5, 1606.5, 1796], mx, width):
            line(draw, d, (x, 0, x, H), "#450004")
        for y in extend([40, 227, 413.5, 604, 732.5], my, H):
            line(draw, d, (0, y, width, y), "#450004")
        crop = image.crop((0, 0, SOURCE_WIDTH, 821)).resize(
            (round(SOURCE_WIDTH * scale * d), round(mh * d)), Image.LANCZOS)
        canvas.paste(crop, (round(mx * d), round(my * d)))
        return canvas
    # One complete longitude cycle centred on the viewport.
    start = world["width"] - SOURCE_WIDTH
    mw = SOURCE_WIDTH * scale
    left = (width - mw) / 2
    raw = (left - mx) / scale
    source = start + ((raw - start) % SOURCE_WIDTH + SOURCE_WIDTH) % SOURCE_WIDTH
    first = min(SOURCE_WIDTH, world["width"] - source)
    pieces = [(source, first, left)]
    if SOURCE_WIDTH - first > 0:
        pieces.append((start, SOURCE_WIDTH - first, left + first * scale))
    for src, span, at in pieces:
        part = image.crop((round(src), 0, round(src + span), 821)).resize(
            (max(1, round(span * scale * d)), round(mh * d)), Image.LANCZOS)
        canvas.paste(part, (round(at * d), round(my * d)))
    ox, oy = world["gridOrigin"]
    gx, gy = world["gridStep"]
    x = ((width - W) / 2 + ox) % gx
    while x < width:
        line(draw, d, (x, 0, x, H), world["gridInk"])
        x += gx
    y = oy % gy
    while y < H:
        line(draw, d, (0, y, width, y), world["gridInk"])
        y += gy
    return canvas


def main_wide(root, out, width):
    count = 0
    for meta in sorted(root.glob("*/*/interface-hd.json")):
        edition, mission = meta.parent.parent.name, meta.parent.name
        world = json.loads(meta.read_text())["loading"].get("world")
        image = Image.open(meta.parent / world["file"] if world else LEGACY_WORLD).convert("RGB")
        target = out / edition / mission / "wide-2x.png"
        target.parent.mkdir(parents=True, exist_ok=True)
        paint(world, image, 2, width).save(target, optimize=True)
        count += 1
    print(f"composed {count} wide bands")


def main():
    if sys.argv[1] == "--wide":
        width = int(sys.argv[4]) if len(sys.argv) > 4 else 1600
        return main_wide(Path(sys.argv[2]), Path(sys.argv[3]), width)
    root, pages, out = (Path(p) for p in sys.argv[1:4])
    count = 0
    for meta in sorted(root.glob("*/*/interface-hd.json")):
        edition, mission = meta.parent.parent.name, meta.parent.name
        world = json.loads(meta.read_text())["loading"].get("world")
        image = Image.open(meta.parent / world["file"] if world else LEGACY_WORLD).convert("RGB")
        for fg_path in sorted((pages / edition / mission).glob("loading-*x.png")):
            d = int(fg_path.stem.split("-")[1][:-1])
            canvas = paint(world, image, d)
            fg = Image.open(fg_path).convert("RGBA")
            assert fg.size == canvas.size, (fg_path, fg.size, canvas.size)
            canvas = canvas.convert("RGBA")
            canvas.alpha_composite(fg)
            target = out / edition / mission / fg_path.name
            target.parent.mkdir(parents=True, exist_ok=True)
            canvas.convert("RGB").save(target, optimize=True)
            count += 1
    print(f"composed {count} pages")


if __name__ == "__main__":
    main()
