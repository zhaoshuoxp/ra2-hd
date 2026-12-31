#!/usr/bin/env python3
"""Make the RA2 HD trainer's command-bar icons (fork topic 29).

Each icon is a retail-size bar button (52x32, like Button00.SHP) with two
frames side by side: up, and held or on. The button face is the retail
button of the side with its glyph cleared; the glyph is drawn from vector
shapes at 1x and at 4x, so the retail-size and HD pictures match.

Writes, under the mod folder given:
  hd_art/ui/trainer/<allied|soviet|yuri>/<name>.png   104x32, two frames
  hd_art/pack/sidebar/<hash>.png                       208x128 per frame
where <hash> is the FNV-1a 64 of the 1x frame (u16le width, u16le height,
RGBA bytes), the key the sidebar's HD art looks pictures up by.

The retail frames come from a run without the mod with
VERA20K_HD_DUMP_SIDEBAR=<folder> (one run a side, SKIRMISH_SIDE=0 and 8 of
run_trainer.sh with NOMOD=1), by default the work tree's
phase2/work/runs.noindex/w13/sidebar-dump-*. Their HD faces come from the
configured mod, loose or packed (hd_art/pack/sidebar.mix).

For a packed mod, give an empty folder as <mod dir> and add its pictures to
the archives with ../phase1/pack_mix.py <folder> <archive> --base <archive>.

Usage: make_trainer_icons.py <mod dir> [<mod dir> ...] [--preview out.png]
"""

import os as _os, sys as _sys
_sys.path.insert(0, _os.path.join(_os.path.dirname(_os.path.abspath(__file__)), '..'))
import ra2hd_paths as P  # noqa: E402  paths from ra2hd/config.toml
import glob
import io
import math
import os
import struct
import sys

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

_sys.path.insert(0, _os.path.join(_os.path.dirname(_os.path.abspath(__file__)), '..', 'phase1'))
from pack_mix import mix_id, read_mix  # noqa: E402

W, H = 52, 32
SS = 8  # supersampling of the vector drawing
DUMPS = P.work('phase2', 'work', 'runs.noindex', 'w13', 'sidebar-dump-*')
RETAIL = {  # the retail Button00 frames: (up, held)
    "allied": ("2a7bb9afa5f7c627", "16a94a3f91c1785c"),
    "soviet": ("abc0e9df07b25177", "05a9848f3aab4c5f"),
}
RETAIL_HD = os.path.join(P.get('mod'), 'hd_art', 'pack', 'sidebar')
FONT = "/System/Library/Fonts/Supplemental/Arial Black.ttf"

# Glyph area in 1x pixels (cleared, then drawn into).
CLEAR = {"allied": (12, 5, 41, 27), "soviet": (13, 10, 39, 27)}
GLYPH_TOP, GLYPH_BOTTOM = 8.5, 24.5
CX = 26.0

# Glyph colours: (top, bottom, outline, glow) for up and lit frames.
COLOURS = {
    "allied": {
        0: ((120, 205, 255), (50, 128, 255), (6, 14, 60), None),
        1: ((225, 255, 255), (150, 228, 255), (20, 30, 60), (120, 135, 165)),
    },
    "soviet": {
        0: ((236, 186, 72), (186, 120, 34), (24, 16, 6), None),
        1: ((255, 255, 190), (246, 172, 18), (40, 26, 6), (140, 104, 36)),
    },
    "yuri": {
        0: ((214, 140, 255), (138, 56, 214), (22, 6, 34), None),
        1: ((255, 226, 255), (214, 126, 255), (34, 10, 48), (128, 84, 160)),
    },
}
BACKGROUND = {"allied": "allied", "soviet": "soviet", "yuri": "soviet"}


def fnv(width, height, data):
    value = 0xCBF29CE484222325
    for byte in struct.pack("<HH", width, height) + data:
        value ^= byte
        value = (value * 0x100000001B3) & 0xFFFFFFFFFFFFFFFF
    return value


def retail_frame(hash_hex):
    path = sorted(glob.glob(os.path.join(DUMPS, hash_hex + ".rgba")))[0]
    raw = open(path, "rb").read()
    width, height = struct.unpack("<HH", raw[:4])
    assert fnv(width, height, raw[4:]) == int(hash_hex, 16), path
    return Image.frombytes("RGBA", (width, height), raw[4:])


def retail_hd(hash_hex):
    """The retail frame's 4x picture in the mod, loose or packed."""
    path = os.path.join(RETAIL_HD, hash_hex + ".png")
    if not os.path.exists(path):
        path = io.BytesIO(read_mix(RETAIL_HD + ".mix")[mix_id(hash_hex + ".png")])
    return Image.open(path).convert("RGBA")


def cleared(face, box, scale):
    """The button face with its glyph area filled by each row's median."""
    a = np.array(face).astype(np.float32)
    x0, y0, x1, y1 = (v * scale for v in box)
    side = np.r_[x0 - 7 * scale : x0 - scale, x1 + scale : x1 + 7 * scale]
    for y in range(y0, y1):
        a[y, x0:x1, :3] = np.median(a[y, side, :3], axis=0)
    return a


# ---- vector glyphs, in 1x pixel coordinates ---------------------------------


class Pen:
    def __init__(self, scale):
        self.k = scale * SS
        self.img = Image.new("L", (W * self.k, H * self.k), 0)
        self.d = ImageDraw.Draw(self.img)

    def p(self, pts):
        return [(x * self.k, y * self.k) for x, y in pts]

    def poly(self, pts, ink=255):
        self.d.polygon(self.p(pts), fill=ink)

    def line(self, pts, w=2.2, ink=255):
        k = self.k
        self.d.line(self.p(pts), fill=ink, width=max(1, round(w * k)), joint="curve")
        for x, y in pts:  # round caps
            r = w * k / 2
            self.d.ellipse((x * k - r, y * k - r, x * k + r, y * k + r), fill=ink)

    def rect(self, x0, y0, x1, y1, ink=255):
        self.d.rectangle(self.p([(x0, y0), (x1, y1)]), fill=ink)

    def disc(self, cx, cy, r, ink=255, ry=None):
        ry = r if ry is None else ry
        self.d.ellipse(self.p([(cx - r, cy - ry), (cx + r, cy + ry)]), fill=ink)

    def ring(self, cx, cy, r, w=2.2, ry=None):
        ry = r if ry is None else ry
        self.disc(cx, cy, r + w / 2, ry=ry + w / 2)
        self.disc(cx, cy, r - w / 2, 0, ry=ry - w / 2)

    def arc(self, cx, cy, r, a0, a1, w=2.2):
        pts = [
            (cx + r * math.cos(math.radians(a)), cy + r * math.sin(math.radians(a)))
            for a in np.linspace(a0, a1, 48)
        ]
        self.line(pts, w)
        return pts

    def text(self, s, cx, cy, size, ink=255):
        font = ImageFont.truetype(FONT, round(size * self.k))
        l, t, r, b = self.d.textbbox((0, 0), s, font=font)
        x = cx * self.k - (l + r) / 2
        y = cy * self.k - (t + b) / 2
        self.d.text((x, y), s, font=font, fill=ink)

    def mask(self, scale):
        small = self.img.resize((W * scale, H * scale), Image.BOX)
        return np.array(small).astype(np.float32) / 255.0


def arrow_head(pen, tip, angle, size=3.6):
    a = math.radians(angle)
    back = (tip[0] - size * math.cos(a), tip[1] - size * math.sin(a))
    n = (-math.sin(a) * size * 0.7, math.cos(a) * size * 0.7)
    pen.poly([tip, (back[0] + n[0], back[1] + n[1]), (back[0] - n[0], back[1] - n[1])])


def shield(pen, ink=255, inset=0.0):
    i = inset
    pen.poly(
        [
            (19.5 + i, 9.5 + i),
            (26, 8.5 + i),
            (32.5 - i, 9.5 + i),
            (32.5 - i, 15.5),
            (30.0 - i * 0.8, 20.5 - i * 0.6),
            (26, 24.5 - i * 1.3),
            (22.0 + i * 0.8, 20.5 - i * 0.6),
            (19.5 + i, 15.5),
        ],
        ink,
    )


def shield_outline(pen):
    shield(pen)
    shield(pen, 0, 2.2)


def corners(pen, x0=15.5, y0=8.5, x1=36.5, y1=24.5, n=3.2, w=1.6):
    for x, y, dx, dy in ((x0, y0, 1, 1), (x1, y0, -1, 1), (x0, y1, 1, -1), (x1, y1, -1, -1)):
        pen.line([(x + dx * n, y), (x, y), (x, y + dy * n)], w)


def cross(pen, cx, cy, arm, thick):
    pen.rect(cx - thick / 2, cy - arm, cx + thick / 2, cy + arm)
    pen.rect(cx - arm, cy - thick / 2, cx + arm, cy + thick / 2)


def star(pen, cx, cy, r0, r1, n, rot=-90):
    pts = []
    for i in range(n * 2):
        r = r0 if i % 2 == 0 else r1
        a = math.radians(rot + i * 180 / n)
        pts.append((cx + r * math.cos(a), cy + r * math.sin(a)))
    pen.poly(pts)


def bolt(pen, dx=0.0, s=1.0):
    pts = [(29.5, 8.5), (20, 18), (25.5, 18), (22, 24.5), (32.5, 14.2), (27, 14.2), (31, 8.5)]
    pen.poly([(CX + (x - CX) * s + dx, 16.5 + (y - 16.5) * s) for x, y in pts])


def g_group_economy(p):
    p.text("$", CX, 16.5, 17)


def g_group_units(p):
    p.poly([(16.5, 17), (35.5, 17), (33.5, 21.5), (18.5, 21.5)])
    p.disc(25, 15.2, 4.6, ry=3.2)
    p.line([(28, 14.6), (37, 12.8)], 2.0)
    for x in (19.5, 23.5, 27.5, 31.5):
        p.disc(x, 23.0, 1.5)


def g_group_build(p):
    p.line([(16.5, 15.5), (26, 8.8), (35.5, 15.5)], 2.2)
    p.rect(18.6, 15, 20.8, 24.5)
    p.rect(31.2, 15, 33.4, 24.5)
    p.rect(18.6, 22.6, 33.4, 24.5)
    p.rect(24, 17.5, 28, 24.5)


def g_group_powers(p):
    cx, cy = CX, 16.5
    for a in (-90, 30, 150):
        p.d.pieslice(p.p([(cx - 8, cy - 8), (cx + 8, cy + 8)]), a - 30, a + 30, fill=255)
    p.disc(cx, cy, 3.2, 0)
    p.disc(cx, cy, 1.7)


def g_group_game(p):
    p.line([(20, 8.8), (20, 24.5)], 2.0)
    p.poly([(21, 9), (28, 10.5), (34, 9.2), (34, 16.2), (28, 17.5), (21, 16)])


def g_add_credits(p):
    p.text("$", 21.5, 16.5, 15)
    cross(p, 32, 16.5, 4.2, 2.2)


def g_set_credits(p):
    p.text("$", 21.5, 16.5, 15)
    p.rect(28, 13.2, 36, 15.2)
    p.rect(28, 17.8, 36, 19.8)


def g_keep_minimum(p):
    p.text("$", CX, 14.6, 12.5)
    p.line([(17.5, 21), (17.5, 23.6), (34.5, 23.6), (34.5, 21)], 1.9)


def g_full_power(p):
    bolt(p)


def g_heal_selected(p):
    cross(p, CX, 16.5, 5.2, 3.4)
    corners(p)


def g_heal_all(p):
    p.ring(CX, 16.5, 7.2, 1.8)
    cross(p, CX, 16.5, 4.4, 3.0)


def g_protect(p):
    shield_outline(p)
    corners(p)


def g_unprotect(p):
    shield_outline(p)
    p.line([(19, 23.5), (33, 9.5)], 2.0)


def g_clear_protection(p):
    shield_outline(p)
    p.line([(22.5, 12.5), (29.5, 19.5)], 2.0)
    p.line([(29.5, 12.5), (22.5, 19.5)], 2.0)


def g_invincible(p):
    shield(p)
    star(p, CX, 15.5, 3.8, 1.6, 5)
    p.img = Image.composite(Image.new("L", p.img.size, 0), p.img, _star_mask(p))
    p.d = ImageDraw.Draw(p.img)


def _star_mask(p):
    m = Pen(p.k // SS)
    star(m, CX, 15.3, 4.0, 1.7, 5)
    return m.img


def g_damage_boost(p):
    star(p, CX, 16.5, 8.4, 3.4, 8, rot=-90)
    p.disc(CX, 16.5, 2.0, 0)


def g_veteran_all(p):
    for y in (9.3, 14.3, 19.3):
        p.line([(19.5, y), (26, y + 4), (32.5, y)], 2.3)


def g_capture(p):
    p.ring(CX, 16.5, 5.6, 1.8)
    p.disc(CX, 16.5, 1.4)
    for dx, dy in ((0, -1), (0, 1), (-1, 0), (1, 0)):
        p.line([(CX + dx * 3.6, 16.5 + dy * 3.6), (CX + dx * 8.6, 16.5 + dy * 8.6)], 1.7)


def g_instant_build(p):
    p.line([(20, 9.2), (32, 9.2)], 1.9)
    p.line([(20, 23.8), (32, 23.8)], 1.9)
    p.poly([(21.2, 10.2), (30.8, 10.2), (26.9, 16.5), (30.8, 22.8), (21.2, 22.8), (25.1, 16.5)])
    p.poly([(23.2, 11.6), (28.8, 11.6), (26, 15.2)], 0)
    p.poly([(26, 18.0), (22.6, 21.6), (29.4, 21.6)], 0)
    p.poly([(26, 18.4), (23.6, 21.3), (28.4, 21.3)])


def g_fast_units(p):
    p.poly([(16.5, 10), (26, 16.5), (16.5, 23)])
    p.poly([(26, 10), (35.5, 16.5), (26, 23)])


def g_all_tech(p):
    p.rect(19, 16, 33, 24.5)
    p.disc(26, 19.4, 1.5, 0)
    p.rect(25.3, 19.4, 26.7, 22.4, 0)
    p.arc(23.0, 13.6, 4.0, 180, 360, 2.1)
    p.line([(19.0, 13.6), (19.0, 15.0)], 2.1)


def g_tech_boost(p):
    p.poly([(26, 8.5), (33.5, 15.8), (29.2, 15.8), (29.2, 24.5), (22.8, 24.5), (22.8, 15.8), (18.5, 15.8)])


def g_build_anywhere(p):
    x0, y0, x1, y1 = 18.5, 9.0, 33.5, 24.0
    for t in (0, 1 / 3, 2 / 3, 1):
        w = 1.9 if t in (0, 1) else 1.2
        x = x0 + (x1 - x0) * t
        y = y0 + (y1 - y0) * t
        p.line([(x, y0), (x, y1)], w)
        p.line([(x0, y), (x1, y)], w)
    p.rect(23.5, 14, 28.5, 19)


def g_reveal(p):
    pts_top = [(CX + 10 * math.cos(math.radians(a)), 16.5 - 6.2 * math.sin(math.radians(a))) for a in np.linspace(0, 180, 40)]
    pts_bot = [(CX - 10 * math.cos(math.radians(a)), 16.5 + 6.2 * math.sin(math.radians(a))) for a in np.linspace(0, 180, 40)]
    p.poly(pts_top + pts_bot)
    inner_t = [(CX + 8.0 * math.cos(math.radians(a)), 16.5 - 4.4 * math.sin(math.radians(a))) for a in np.linspace(0, 180, 40)]
    inner_b = [(CX - 8.0 * math.cos(math.radians(a)), 16.5 + 4.4 * math.sin(math.radians(a))) for a in np.linspace(0, 180, 40)]
    p.poly(inner_t + inner_b, 0)
    p.disc(CX, 16.5, 3.4)
    p.disc(CX, 16.5, 1.3, 0)


def g_superweapons_ready(p):
    p.poly([(26, 8.5), (28.2, 12.5), (23.8, 12.5)])
    p.rect(23.8, 12.3, 28.2, 20.8)
    p.poly([(23.8, 16.5), (20, 22.5), (23.8, 21.5)])
    p.poly([(28.2, 16.5), (32, 22.5), (28.2, 21.5)])
    p.poly([(24.6, 21.2), (27.4, 21.2), (26, 24.8)])


def g_fast_recharge(p):
    pts = p.arc(CX, 16.5, 6.4, -40, 250, 2.2)
    arrow_head(p, (CX + 6.4 * math.cos(math.radians(-40)) + 1.2, 16.5 + 6.4 * math.sin(math.radians(-40)) + 1.6), 70, 4.0)
    bolt(p, 0.0, 0.42)


def g_win(p):
    p.poly([(19.5, 9.0), (32.5, 9.0), (31.5, 13.5), (28.5, 17.2), (23.5, 17.2), (20.5, 13.5)])
    p.arc(19.6, 12.2, 2.6, 90, 270, 1.5)
    p.arc(32.4, 12.2, 2.6, -90, 90, 1.5)
    p.rect(25, 17, 27, 21)
    p.rect(21.5, 21.2, 30.5, 24.5)


def g_reset(p):
    p.arc(CX, 17.2, 6.6, -50, 230, 2.3)
    p.line([(CX, 8.6), (CX, 16.6)], 2.3)


def g_panel(p):
    # The Cheat Panel: a window with a title bar and two columns of switches.
    p.rect(17.5, 8.5, 34.5, 24.5)
    p.rect(19.0, 13.0, 33.0, 23.0, 0)
    for y in (15.0, 19.0):
        p.rect(20.5, y, 25.0, y + 2.4)
        p.rect(27.0, y, 31.5, y + 2.4)


ICONS = [
    "group_economy", "group_units", "group_build", "group_powers", "group_game",
    "add_credits", "set_credits", "keep_minimum", "full_power", "heal_selected",
    "heal_all", "protect", "unprotect", "clear_protection", "invincible",
    "damage_boost", "veteran_all", "capture", "instant_build", "fast_units",
    "all_tech", "tech_boost", "build_anywhere", "reveal", "superweapons_ready",
    "fast_recharge", "win", "reset", "panel",
]


def glyph_mask(name, scale):
    pen = Pen(scale)
    globals()["g_" + name](pen)
    return pen.mask(scale)


def dilate(mask, px):
    img = Image.fromarray((mask * 255).astype(np.uint8))
    size = max(3, 2 * round(px) + 1)
    return np.array(img.filter(ImageFilter.MaxFilter(size))).astype(np.float32) / 255.0


def blur(mask, r):
    img = Image.fromarray((np.clip(mask, 0, 1) * 255).astype(np.uint8))
    return np.array(img.filter(ImageFilter.GaussianBlur(r))).astype(np.float32) / 255.0


def compose(face, mask, colours, scale):
    top, bottom, outline, glow = (np.array(c, np.float32) if c else None for c in colours)
    out = face.copy()
    rgb = out[..., :3]
    if glow is not None:
        halo = np.clip(blur(dilate(mask, 1.2 * scale), 2.4 * scale) * 1.35, 0, 0.85)
        rgb[:] = rgb * (1 - halo[..., None]) + glow * halo[..., None]
    ring = np.clip(dilate(mask, 0.9 * scale) - mask, 0, 1) * 0.8
    rgb[:] = rgb * (1 - ring[..., None]) + outline * ring[..., None]
    rows = (np.arange(H * scale, dtype=np.float32) + 0.5) / scale
    t = np.clip((rows - GLYPH_TOP) / (GLYPH_BOTTOM - GLYPH_TOP), 0, 1)[:, None, None]
    colour = top * (1 - t) + bottom * t
    rgb[:] = rgb * (1 - mask[..., None]) + colour * mask[..., None]
    return np.clip(np.round(out), 0, 255).astype(np.uint8)


def build(mods, preview=None):
    faces = {}
    for side, hashes in RETAIL.items():
        for frame, hash_hex in enumerate(hashes):
            small = retail_frame(hash_hex)
            big = retail_hd(hash_hex)
            assert big.size == (W * 4, H * 4)
            faces[side, frame, 1] = cleared(small, CLEAR[side], 1)
            faces[side, frame, 4] = cleared(big, CLEAR[side], 4)
    masks = {(name, s): glyph_mask(name, s) for name in ICONS for s in (1, 4)}
    sheets = []
    for side in ("allied", "soviet", "yuri"):
        bg = BACKGROUND[side]
        row = []
        for name in ICONS:
            sheet = Image.new("RGBA", (W * 2, H))
            hd = []
            for frame in (0, 1):
                small = compose(faces[bg, frame, 1], masks[name, 1], COLOURS[side][frame], 1)
                big = compose(faces[bg, frame, 4], masks[name, 4], COLOURS[side][frame], 4)
                sheet.paste(Image.fromarray(small, "RGBA"), (frame * W, 0))
                hd.append((fnv(W, H, small.tobytes()), Image.fromarray(big, "RGBA")))
            for mod in mods:
                out = os.path.join(mod, "hd_art/ui/trainer", side)
                os.makedirs(out, exist_ok=True)
                sheet.save(os.path.join(out, name + ".png"))
                pack = os.path.join(mod, "hd_art/pack/sidebar")
                os.makedirs(pack, exist_ok=True)
                for key, big in hd:
                    big.save(os.path.join(pack, f"{key:016x}.png"))
            row.append((sheet, hd))
        sheets.append(row)
    if preview:
        cols = 7
        cell_w, cell_h = W * 4 * 2 + 12, H * 4 + 12
        rows = math.ceil(len(ICONS) / cols)
        img = Image.new("RGBA", (cols * cell_w, len(sheets) * rows * cell_h * 2), (48, 48, 48, 255))
        for s, row in enumerate(sheets):
            for i, (sheet, hd) in enumerate(row):
                x = (i % cols) * cell_w
                y = (s * rows + i // cols) * cell_h * 2
                img.paste(sheet.resize((W * 8, H * 4), Image.NEAREST), (x, y))
                img.paste(hd[0][1], (x, y + cell_h))
                img.paste(hd[1][1], (x + W * 4, y + cell_h))
        img.save(preview)


if __name__ == "__main__":
    args = sys.argv[1:]
    preview = None
    if "--preview" in args:
        i = args.index("--preview")
        preview = args[i + 1]
        del args[i : i + 2]
    if not args:
        sys.exit(__doc__)
    build(args, preview)
