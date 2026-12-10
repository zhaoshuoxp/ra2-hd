#!/usr/bin/env python3
"""Phase 2, W2.4: per-theater sign-off sheet, RA2 HD against retail.

Each row is one theater: the same hidden capture (map, camera, frame) with
the HD mod (left) and without it (right), the sidebar cut off. Rows are
also written one per file for a closer look.

Usage: terrain_signoff_sheet.py OUT_DIR LABEL=HD_SCRN,RETAIL_SCRN ...
"""
import os
import sys

from PIL import Image, ImageDraw, ImageFont

SIDEBAR = 330  # px of a 2560-wide capture the HD sidebar takes
BOTTOM = 60
ROW_W = 1200  # each half of a row, px


def font(size):
    for path in ('/System/Library/Fonts/Supplemental/Arial Bold.ttf',
                 '/System/Library/Fonts/Helvetica.ttc'):
        if os.path.exists(path):
            return ImageFont.truetype(path, size)
    return ImageFont.load_default()


def view(path):
    im = Image.open(path).convert('RGB')
    w, h = im.size
    scale = w / 2560
    im = im.crop((0, 0, w - int(SIDEBAR * scale), h - int(BOTTOM * scale)))
    return im.resize((ROW_W, im.height * ROW_W // im.width), Image.LANCZOS)


def main():
    out, pairs = sys.argv[1], sys.argv[2:]
    os.makedirs(out, exist_ok=True)
    rows = []
    title = font(34)
    for pair in pairs:
        label, files = pair.split('=', 1)
        hd, retail = (view(p) for p in files.split(','))
        h = max(hd.height, retail.height)
        row = Image.new('RGB', (ROW_W * 2 + 12, h + 52), (24, 24, 24))
        row.paste(hd, (0, 52))
        row.paste(retail, (ROW_W + 12, 52))
        d = ImageDraw.Draw(row)
        d.text((10, 8), f'{label}  RA2 HD', font=title, fill=(255, 220, 120))
        d.text((ROW_W + 22, 8), f'{label}  retail', font=title, fill=(200, 200, 200))
        row.save(os.path.join(out, f'{label.lower().replace(" ", "-")}-pair.png'))
        rows.append(row)
    sheet = Image.new('RGB', (rows[0].width, sum(r.height + 16 for r in rows)), (12, 12, 12))
    y = 0
    for r in rows:
        sheet.paste(r, (0, y))
        y += r.height + 16
    sheet.save(os.path.join(out, 'sheet.png'))
    half = sheet.resize((sheet.width // 2, sheet.height // 2), Image.LANCZOS)
    half.save(os.path.join(out, 'sheet-small.png'))
    print(os.path.join(out, 'sheet.png'), sheet.size)


if __name__ == '__main__':
    main()
