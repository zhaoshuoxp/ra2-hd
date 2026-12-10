"""Chinese HD-text face comparison at the game's 2560x1600 pixel sizes.

Mirrors the fork's text rules (render/text_engine, ra2hd_cameo_names,
ra2hd_result_banner): CJK at 15 native px, Latin in Noto Sans VF wght 700
wdth 82 at 12.6 native px, each CJK face's ideographs centred 4.5 native px
above the baseline; menus scale 1600/600, the match 1600/900; cameo names
lettered at 10 px in a 2x copy then shown at 178%; the banner lettered at
46 px in its 2x picture then shown at 178%. Rasteriser is FreeType (Pillow),
not swash, so edges differ slightly; weights and shapes are the point.
"""
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
import ra2hd_paths as P  # noqa: E402  paths from ra2hd/config.toml
from PIL import Image, ImageDraw, ImageFilter, ImageFont

FONTS = os.environ.get("RA2HD_SHEET_FONTS", P.work("phase4", "work", "fonts"))  # the downloaded Noto CJK OTFs
VERA = os.path.join(P.REPO, "src", "render", "fonts")
PACK = os.path.join(P.get("mod"), "hd_art", "pack")
OFFICE = "/Applications/Microsoft Word.app/Contents/Resources/DFonts"

FACES = [
    ("Hiragino Sans GB W6 (reference, macOS)", "/System/Library/Fonts/Hiragino Sans GB.ttc", 2),
    ("Microsoft YaHei Bold (Windows system)", f"{OFFICE}/msyhbd.ttc", 0),
    ("Noto Sans CJK SC Medium", f"{FONTS}/NotoSansCJKsc-Medium.otf", 0),
    ("Noto Sans CJK SC Bold", f"{FONTS}/NotoSansCJKsc-Bold.otf", 0),
    ("Noto Sans CJK SC Regular (before)", f"{VERA}/NotoSansCJKsc-Regular.otf", 0),
]
LABEL_FONT = ("/System/Library/Fonts/STHeiti Light.ttc", 0)

MENU = 1600 / 600
MATCH = 1600 / 900
W = 2060
LABEL_W = 450
BG = (24, 26, 30)


def is_cjk(c):
    o = ord(c)
    return (0x2E80 <= o <= 0x9FFF or 0xF900 <= o <= 0xFAFF or 0xFF00 <= o <= 0xFFEF
            or 0x3000 <= o <= 0x303F)


def centre_em(path, index):
    f = ImageFont.truetype(path, 1000, index=index)
    cs = []
    for ch in "国一中田口":
        l, t, r, b = f.getbbox(ch, anchor="ls")
        cs.append(-(t + b) / 2 / 1000)
    return sum(cs) / len(cs)


class Face:
    def __init__(self, label, path, index):
        self.label, self.path, self.index = label, path, index
        self.centre = centre_em(path, index)
        self.cache = {}

    def font(self, size):
        key = round(size, 2)
        if key not in self.cache:
            self.cache[key] = ImageFont.truetype(self.path, size, index=self.index)
        return self.cache[key]

    def shift(self):
        """Baseline shift in native px (fonts::BundledFont::baseline_shift)."""
        return self.centre * 15.0 - 4.5


_latin = {}


def latin(size):
    key = round(size, 2)
    if key not in _latin:
        f = ImageFont.truetype(f"{VERA}/NotoSans-VF.ttf", size)
        f.set_variation_by_axes([700, 82])
        _latin[key] = f
    return _latin[key]


def runs(text):
    out = []
    for c in text:
        k = is_cjk(c)
        if out and out[-1][0] == k:
            out[-1][1] += c
        else:
            out.append([k, c])
    return out


def line_width(face, text, scale):
    w = 0.0
    for k, s in runs(text):
        f = face.font(15 * scale) if k else latin(12.6 * scale)
        w += f.getlength(s)
    return w


def draw_line(draw, face, text, x, baseline, scale, fill, stroke=0, stroke_fill=None):
    """Draw mixed text with its left edge at x and baseline at `baseline`."""
    for k, s in runs(text):
        if k:
            f = face.font(15 * scale)
            y = baseline + face.shift() * scale
        else:
            f = latin(12.6 * scale)
            y = baseline
        draw.text((x, y), s, font=f, fill=fill, anchor="ls",
                  stroke_width=stroke, stroke_fill=stroke_fill)
        x += f.getlength(s)
    return x


def label_font(size):
    return ImageFont.truetype(LABEL_FONT[0], size, index=LABEL_FONT[1])


def section_title(canvas, y, title, note):
    d = ImageDraw.Draw(canvas)
    d.rectangle([0, y, W, y + 64], fill=(40, 44, 52))
    d.text((24, y + 32), title, font=label_font(30), fill=(255, 255, 255), anchor="lm")
    tw = d.textlength(title, font=label_font(30))
    d.text((24 + tw + 24, y + 34), note, font=label_font(20), fill=(170, 176, 186), anchor="lm")
    return y + 64


def row_label(canvas, y, h, face, odd):
    d = ImageDraw.Draw(canvas)
    if odd:
        d.rectangle([0, y, W, y + h], fill=(30, 32, 37))
    d.text((24, y + h / 2), face.label, font=label_font(21), fill=(210, 214, 220), anchor="lm")


# ---------------------------------------------------------------- cameos
CAMEOS = [
    ("b0b45c0e41ef3295", "犀牛坦克"),
    ("4d9f74381041cc0d", "灰熊坦克"),
    ("f3f0abfc52935b75", "光棱坦克"),
    ("8c6e4c3b8fe85e6d", "美国大兵"),
    ("244bc70d0e3b5b3d", "工程师"),
    ("a342232d5bdd2465", "铁幕装置"),
]


def cameo(face, pic, name):
    """A cameo lettered as ra2hd_cameo_names does, shown at 178%."""
    factor = 2
    src = Image.open(f"{PACK}/sidebar/{pic}.png").convert("RGBA")
    tex = src.resize((60 * factor, 48 * factor), Image.LANCZOS)
    # Retail-name rows are covered by the picture rows above them (approx.).
    size = 10.0
    f = face.font(size * factor)
    room = (60 - 3.0) * factor
    wide = f.getlength(name)
    if wide > room:
        size = size * room / wide
        f = face.font(size * factor)
    middle = (36 + 48) / 2
    baseline = (middle + size * 0.36) * factor
    cx = 30 * factor
    w = f.getlength(name)
    y = baseline + face.centre * 0 * factor  # banner/cameo helpers use no shift
    outline = Image.new("L", tex.size, 0)
    fill = Image.new("L", tex.size, 0)
    stroke = max(1, round(0.75 * factor / 2 + 0.25))
    ImageDraw.Draw(outline).text((cx - w / 2, y), name, font=f, fill=255, anchor="ls",
                                 stroke_width=stroke, stroke_fill=255)
    ImageDraw.Draw(fill).text((cx - w / 2, y), name, font=f, fill=255, anchor="ls")
    black = Image.new("RGBA", tex.size, (0, 0, 0, 255))
    white = Image.new("RGBA", tex.size, (255, 255, 255, 255))
    tex = Image.composite(black, tex, outline)
    tex = Image.composite(white, tex, fill)
    shown = (round(60 * MATCH), round(48 * MATCH))
    return tex.resize(shown, Image.BILINEAR)


# ---------------------------------------------------------------- banner
GOLD = [(0xfc, 0xec, 0x44), (0xfc, 0xd8, 0x24), (0xfc, 0xb4, 0x20), (0xfc, 0x98, 0x10),
        (0xfc, 0x78, 0x00)]


def gold(t):
    t = min(max(t, 0.0), 1.0) * 4
    i = min(int(t), 3)
    f = t - i
    return tuple(round(GOLD[i][c] * (1 - f) + GOLD[i + 1][c] * f) for c in range(3))


def banner(face, text, victory):
    pic = Image.open(f"{PACK}/result/{'victory' if victory else 'defeat'}.png").convert("RGBA")
    w, h = pic.size
    d2 = 2.0
    f = face.font(46 * d2)
    baseline = (48 if victory else 94) * d2
    width = f.getlength(text)
    x = 218 * d2 - width / 2
    asc, desc = f.getmetrics()
    top, bottom = baseline - asc, baseline + desc

    def mask(embolden):
        m = Image.new("L", (w, h), 0)
        sw = round(embolden / 2)
        ImageDraw.Draw(m).text((x, baseline), text, font=f, fill=255, anchor="ls",
                               stroke_width=sw, stroke_fill=255)
        return m

    fill, stroke = mask(0), mask(0.65 * d2)
    shadow = mask((0.65 + 2.4) * d2).filter(ImageFilter.GaussianBlur(1.4 * d2))
    shift = round(1.5 * d2)
    sh = Image.new("L", (w, h), 0)
    sh.paste(shadow, (shift, shift))
    grad = Image.new("RGBA", (w, h))
    gd = ImageDraw.Draw(grad)
    for y in range(h):
        gd.line([(0, y), (w, y)], fill=gold((y + 0.5 - top) / max(bottom - top, 1)) + (255,))
    out = Image.composite(Image.new("RGBA", (w, h), (0x48, 0x44, 0x38, 255)), pic, sh)
    out = Image.composite(Image.new("RGBA", (w, h), (0x30, 0x30, 0x24, 255)), out, stroke)
    out = Image.composite(grad, out, fill)
    return out.resize((round(436 * MATCH), round(112 * MATCH)), Image.BILINEAR)


# ---------------------------------------------------------------- sheet
def build(out_path):
    faces = [Face(*f) for f in FACES]
    parts = []

    def add(height, painter):
        parts.append((height, painter))

    # Header
    def header(c, y):
        d = ImageDraw.Draw(c)
        d.text((24, y + 40), "RA2 HD Chinese faces at the game's pixel sizes, 2560x1600",
               font=label_font(40), fill=(255, 255, 255), anchor="lm")
        d.text((24, y + 92),
               "Menus and score page at 1600/600 = 2.67 (hanzi 40 px), the match at 1600/900 = 1.78"
               " (tooltips 26.7 px, sidebar names 17.8 px, banner 82 px). Latin and digits in Noto Sans Bold.",
               font=label_font(20), fill=(170, 176, 186), anchor="lm")
        d.text((24, y + 122),
               "Rendered by FreeType (the game uses swash), so edges differ slightly; compare weights and shapes."
               " Hiragino exists only on macOS; YaHei would be read from Windows; Noto (OFL) can be bundled.",
               font=label_font(20), fill=(170, 176, 186), anchor="lm")
    add(150, header)

    # 1. Sidebar names
    tile_w, tile_h = round(60 * MATCH), round(48 * MATCH)
    row_h = tile_h + 24
    add(64, lambda c, y: section_title(c, y, "1. Sidebar cameo names", "10 px on the 2x cameo, about 17.8 px on screen; white with a black outline"))
    for i, face in enumerate(faces):
        def paint(c, y, face=face, i=i):
            row_label(c, y, row_h, face, i % 2)
            x = LABEL_W
            for pic, name in CAMEOS:
                c.paste(cameo(face, pic, name), (x, y + 12))
                x += tile_w + 10
            # 2x zoom of the first two for a closer look
            z = Image.new("RGBA", (tile_w * 2 + 10, tile_h), BG)
            z.paste(cameo(face, *CAMEOS[0]), (0, 0))
            z.paste(cameo(face, *CAMEOS[2]), (tile_w + 10, 0))
            z = z.resize((z.width * 2, z.height * 2), Image.NEAREST)
            z = z.crop((0, tile_h * 2 - 60, z.width, tile_h * 2))
            c.paste(z, (x + 20, y + 12 + tile_h - 60))
        add(row_h, paint)

    # 2. In-match tooltips
    row_h2 = 70
    add(64, lambda c, y: section_title(c, y, "2. Battlefield tooltips", "match scale 1.78: hanzi 26.7 px"))
    tips = ["犀牛坦克  $900", "光棱坦克  $1200", "铁幕装置  $2500", "需要：作战实验室"]
    for i, face in enumerate(faces):
        def paint(c, y, face=face, i=i):
            row_label(c, y, row_h2, face, i % 2)
            d = ImageDraw.Draw(c)
            x = LABEL_W
            for t in tips:
                w = line_width(face, t, MATCH)
                d.rectangle([x, y + 12, x + w + 20, y + row_h2 - 12], fill=(0, 0, 0),
                            outline=(120, 200, 120))
                draw_line(d, face, t, x + 10, y + 12 + 13 * MATCH + 4, MATCH, (235, 235, 210))
                x += w + 44
        add(row_h2, paint)

    # 3. Dialogs and briefing
    row_h3 = 70
    add(64, lambda c, y: section_title(c, y, "3. Dialogs and briefings", "menu scale 2.67: hanzi 40 px"))
    lines = ["确定要退出尤里的复仇？", "任务目标一：摧毁苏联无畏级舰队。"]
    for i, face in enumerate(faces):
        def paint(c, y, face=face, i=i):
            row_label(c, y, row_h3, face, i % 2)
            d = ImageDraw.Draw(c)
            x = LABEL_W
            for t in lines:
                x = draw_line(d, face, t, x, y + 50, MENU, (236, 232, 196)) + 60
        add(row_h3, paint)

    # 4. Score page
    row_h4 = 70
    add(64, lambda c, y: section_title(c, y, "4. Score page", "menu scale 2.67: hanzi 40 px, digits in Noto Sans"))
    score = ["分数 12800", "时间：00:42:17", "建筑物 23", "摧毁数 128"]
    for i, face in enumerate(faces):
        def paint(c, y, face=face, i=i):
            row_label(c, y, row_h4, face, i % 2)
            d = ImageDraw.Draw(c)
            x = LABEL_W
            for t in score:
                x = draw_line(d, face, t, x, y + 50, MENU, (250, 214, 90)) + 56
        add(row_h4, paint)

    # 5. Result banner
    bw, bh = round(436 * MATCH), round(112 * MATCH)
    row_h5 = bh + 20
    add(64, lambda c, y: section_title(c, y, "5. Victory and defeat banner", "46 px on the 2x banner, about 82 px on screen; gold gradient, outline, shadow"))
    for i, face in enumerate(faces):
        def paint(c, y, face=face, i=i):
            row_label(c, y, row_h5, face, i % 2)
            c.paste(banner(face, "任务完成", True), (LABEL_W, y + 10))
            c.paste(banner(face, "游戏结束", False), (LABEL_W + bw + 20, y + 10))
        add(row_h5, paint)

    total = sum(h for h, _ in parts) + 20
    canvas = Image.new("RGBA", (W, total), BG + (255,))
    y = 0
    for h, painter in parts:
        painter(canvas, y)
        y += h
    canvas.convert("RGB").save(out_path, optimize=True)
    for face in faces:
        print(f"{face.label}: ideograph centre {face.centre:.3f} em, "
              f"baseline shift {face.shift():.2f} native px")


if __name__ == "__main__":
    build(sys.argv[1])
