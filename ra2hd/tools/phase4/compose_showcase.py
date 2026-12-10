"""Phase 4, P5: the README showcase, 2 x 3 panels in the Electron README's style.

The HD art panel is the Electron README's own (electron/docs/images/
ra2-hd-showcase.jpg, top left). The other panels are captures of
2026-12-10 at 2560x1600 under <work>/phase4/work/runs.noindex: shell
captures by capture_cjk.sh with EXTRA_ARGS=--wide-main-menu (main menu,
mission browser with VERA20K_RA2HD_BROWSER=1, loading screen), a dense
three-base bench match (battle) and a base skirmish (sidebar). The titles
were drawn with Noto Sans CJK SC Bold (RA2HD_SHOWCASE_FONT).

Usage: compose_showcase.py OUT.jpg [QUALITY]   (the README's: quality 76)
"""
import os as _os, sys as _sys
_sys.path.insert(0, _os.path.join(_os.path.dirname(_os.path.abspath(__file__)), '..'))
import ra2hd_paths as P  # noqa: E402  paths from ra2hd/config.toml
import sys
from PIL import Image, ImageDraw, ImageFont

R = P.work('phase4', 'work', 'runs.noindex') + '/'
OUT = sys.argv[1]
QUALITY = int(sys.argv[2]) if len(sys.argv) > 2 else 85
BG, DIV, TITLE = (17, 57, 46), (6, 31, 25), (214, 214, 178)
FONT = _os.environ.get('RA2HD_SHOWCASE_FONT', _os.path.join(P.REPO, 'src/render/fonts/ra2hd/NotoSansCJKsc-Medium.otf'))
CW, CH, TB, M = 1200, 750, 92, 26

def electron_art():
    im = Image.open(_os.path.join(P.REPO, 'electron/docs/images/ra2-hd-showcase.jpg')).convert('RGB')
    return im.crop((40, 190, 2140, 2140))

def fit(im, pad_bg=False):
    if pad_bg:
        s = min(CW / im.width, CH / im.height)
        im = im.resize((round(im.width * s), round(im.height * s)), Image.LANCZOS)
        cell = Image.new('RGB', (CW, CH), BG)
        cell.paste(im, ((CW - im.width) // 2, (CH - im.height) // 2))
        return cell
    s = max(CW / im.width, CH / im.height)
    im = im.resize((round(im.width * s), round(im.height * s)), Image.LANCZOS)
    x, y = (im.width - CW) // 2, (im.height - CH) // 2
    return im.crop((x, y, x + CW, y + CH))

def shot(name, box=None):
    im = Image.open(R + name).convert('RGB')
    return im.crop(box) if box else im

panels = [
    ('HD ART · 高清美术', fit(electron_art(), pad_bg=True)),
    ('BATTLE · 实机对战', fit(shot('sc-battle/z178-176x170-20261210-150847/SCRN0002.pcx', (0, 250, 1600, 1250)))),
    ('WIDESCREEN MAIN MENU · 宽屏主菜单', fit(shot('sc-menu-en-20261210-150339.png'))),
    ('CAMPAIGN MISSIONS · 战役选关', fit(shot('sc-browser-sov-ra2-zh-20261210-150539.png'))),
    ('LOADING SCREEN · 载入画面', fit(shot('sc-loading-all1-20261210-150407.png'))),
    ('HD SIDEBAR · 高清侧边栏', fit(shot('p5m-pan-20261210-140947-SCRN0001.png'))),
]
W = M + 2 * (CW + M)
rows = (len(panels) + 1) // 2
H = M + rows * (TB + CH + M)
canvas = Image.new('RGB', (W, H), DIV)
draw = ImageDraw.Draw(canvas)
font = ImageFont.truetype(FONT, 44)
for i, (title, cell) in enumerate(panels):
    col, row = i % 2, i // 2
    x0 = M + col * (CW + M)
    y0 = M + row * (TB + CH + M)
    draw.rectangle((x0, y0, x0 + CW - 1, y0 + TB + CH - 1), fill=BG)
    w = draw.textlength(title, font=font)
    draw.text((x0 + (CW - w) / 2, y0 + 8), title, font=font, fill=TITLE)
    draw.line((x0 + (CW - 160) / 2, y0 + TB - 8, x0 + (CW + 160) / 2, y0 + TB - 8), fill=TITLE, width=2)
    canvas.paste(cell, (x0, y0 + TB))
canvas.save(OUT, quality=QUALITY, optimize=True, progressive=True)
import os
print(OUT, canvas.size, os.path.getsize(OUT) // 1024, 'KB')
