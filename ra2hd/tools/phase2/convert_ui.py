#!/usr/bin/env python3
"""Phase 2, W1.3: convert RA2 HD's UI art into the HD mod.

Each step writes into the mod folder (default: the configured `mod`) and
can be run on its own:

  cursor   mouse.sha traced to 4x as RA2 HD traces it at runtime
           (native_trace.py), as the interface picture mouse.png.
  sidebar  RA2 HD's sidebar chrome and cameos as VERA's HD sidebar pictures
           (hd_art/pack/sidebar/<hash>.png), matched to the pieces
           VERA20K_HD_DUMP_SIDEBAR dumped.
  score    RA2 HD's 16:9 score pictures as VERA's wide score backgrounds
           (widescreen/MenuBackground-Score*.png). YR's Soviet picture is
           darkened to 62 % as RA2 HD draws it.

Usage: convert_ui.py [--mod DIR] [--ra2hd DIR] STEP...
"""

import os as _os, sys as _sys
_sys.path.insert(0, _os.path.join(_os.path.dirname(_os.path.abspath(__file__)), '..'))
import ra2hd_paths as P  # noqa: E402  paths from ra2hd/config.toml
import argparse
import sys
from pathlib import Path

from PIL import Image, ImageEnhance

DEFAULT_MOD = Path(P.get('mod'))
DEFAULT_RA2HD = Path(P.get('electron'))


def score(mod: Path, ra2hd: Path) -> None:
    src = ra2hd / "public/res/presentation"
    out = mod / "widescreen"
    out.mkdir(exist_ok=True)
    # (VERA's picture, RA2 HD's faction, brightness): RA2 HD dims the
    # Soviet picture in Yuri's Revenge only (ScoreScene.tsx).
    for name, faction, brightness in [
        ("MenuBackground-ScoreAllied.png", "allied", 1.0),
        ("MenuBackground-ScoreSoviet_ra2.png", "soviet", 1.0),
        ("MenuBackground-ScoreSoviet.png", "soviet", 0.62),
        ("MenuBackground-ScoreYuri.png", "yuri", 1.0),
    ]:
        image = Image.open(src / f"score-{faction}-hd.png").convert("RGB")
        if brightness != 1.0:
            image = ImageEnhance.Brightness(image).enhance(brightness)
        image.save(out / name, optimize=True)
        print(f"score: {out / name} {image.size[0]}x{image.size[1]}")


PACK = Path(P.get('resources')) / 'ui-packs/yuri-emblem-ui-v1'
# Where VERA20K_HD_DUMP_SIDEBAR runs left their pieces (one folder per side).
DUMPS = Path(P.work('phase2', 'work', 'runs.noindex', 'w13'))
# A piece takes the closest picture whose mean colour difference, in 0-255
# steps, is at most MATCH_LIMIT and at most MATCH_RATIO of the next closest
# other picture's (RA2 HD's redraws shift colours, so the distance alone
# does not tell a match); the rest stay retail and are listed.
MATCH_LIMIT = 45.0
MATCH_RATIO = 0.8
# Chrome pieces of one family (tabs, buttons) differ only in a small icon.
MATCH_RATIO_CHROME = 0.9
# This close, a cameo is its picture whatever its siblings score.
MATCH_SURE = 16.0
# The side a dump folder's match played, as RA2 HD names its chrome.
DUMP_SIDES = {"0": ("allied",), "8": ("soviet",), "9": ("soviet", "yuri")}


def read_dump(path: Path):
    import numpy as np

    data = path.read_bytes()
    width, height = int.from_bytes(data[0:2], "little"), int.from_bytes(data[2:4], "little")
    rgba = np.frombuffer(data[4:], dtype=np.uint8).reshape(height, width, 4)
    return rgba


def hd_frames(pack: Path):
    """Every 4x frame the pack has, keyed by its 1x size: whole pictures, the
    frames of horizontal strips (any whole split of the logical width), and
    the veteran cameos (icon plus the rank overlay)."""
    import json

    import numpy as np

    manifest = json.loads((pack / "manifest.json").read_text())
    rank = Image.open(pack / "cameo-rank.png").convert("RGBA")
    frames = {}
    seen = set()
    for asset in manifest["assets"]:
        key = (asset["file"], asset.get("overlay"))
        if key in seen or not asset["file"].endswith(".png"):
            continue
        seen.add(key)
        lw, lh = asset["logicalWidth"], asset["logicalHeight"]
        image = Image.open(pack / asset["file"]).convert("RGBA")
        if image.size != (lw * 4, lh * 4):
            continue
        if asset.get("overlay") == "cameo-rank":
            image = Image.alpha_composite(image, rank)
        name = asset["id"] + ("+rank" if asset.get("overlay") else "")
        pixels = np.asarray(image)
        for count in range(1, 13):
            if lw % count:
                continue
            fw = lw // count
            for index in range(count):
                crop = pixels[:, index * fw * 4 : (index + 1) * fw * 4]
                label = name if count == 1 else f"{name}#{index}/{count}"
                frames.setdefault((fw, lh), []).append((label, crop))
    return frames


def downscale(pixels):
    """A 4x RGBA frame to 1x: alpha-weighted box average."""
    import numpy as np

    h, w = pixels.shape[0] // 4, pixels.shape[1] // 4
    blocks = pixels.astype(np.float32).reshape(h, 4, w, 4, 4)
    alpha = blocks[..., 3:4]
    weight = alpha.sum(axis=(1, 3))
    rgb = (blocks[..., :3] * alpha).sum(axis=(1, 3)) / np.maximum(weight, 1e-6)
    return rgb, weight[..., 0] / 16.0


# Cameos RA2 HD redrew too freely for the distance test, matched by eye on
# a sheet of each retail cameo beside its candidates (2026-12-05): retail
# piece hash prefix -> RA2 HD frame label. The MiG, the top-down helicopter
# and the two placeholders have no RA2 HD picture and stay retail.
CAMEO_BY_EYE = {
    "0d7b595e": "psicuico.shp+rank",
    "252e757d": "lunruico.shp+rank",
    "2c529c69": "shkuico.shp+rank",
    "449ca82c": "forcicon.shp",
    "456c91c2": "ttnkuico.shp+rank",
    "566e00dc": "lunricon.shp",
    "57f36db4": "schpicon.shp",
    "5bb0e8c4": "doguico.shp+rank",
    "68ef5169": "clonicon.shp",
    "72551dc8": "psisicon.shp",
    "74b64096": "sapcicon.shp",
    "7b1ff821": "trkaicon.shp",
    "7b3f7c8e": "trstuico.shp+rank",
    "7c59880f": "tnkdicon.shp",
    "7ee142c2": "muteicon.shp",
    "892d858c": "tanyuico.shp+rank",
    "8f29a982": "zepuico.shp+rank",
    "9a7388b4": "tnkduico.shp+rank",
    "a33a527b": "psyricon.shp",
    "abe1de40": "pdomicon.shp",
    "b8ddd310": "npwricon.shp",
    "bd5ba269": "ccomuico.shp+rank",
    "dfc3fbc4": "ttnkicon.shp",
}


def sidebar(mod: Path, ra2hd: Path) -> None:
    import numpy as np

    out = mod / "hd_art/pack/sidebar"
    out.mkdir(parents=True, exist_ok=True)
    frames = hd_frames(PACK)
    small = {
        size: [(label, crop, *downscale(crop)) for label, crop in entries]
        for size, entries in frames.items()
    }
    pieces, sides = {}, {}
    for folder in sorted(DUMPS.glob("sidebar-dump-*")):
        side = DUMP_SIDES.get(folder.name.rsplit("-", 1)[1], ())
        for path in folder.glob("*.rgba"):
            pieces.setdefault(path.stem, path)
            sides.setdefault(path.stem, set()).update(side)
    matched, missed = [], []
    for name, path in sorted(pieces.items()):
        rgba = read_dump(path)
        h, w = rgba.shape[:2]
        candidates = small.get((w, h), [])
        rgb = rgba[..., :3].astype(np.float32)
        mask = rgba[..., 3] > 128
        if w == 60 and h == 48:
            # Cameos: the retail name in the bottom rows stays the
            # piece's own and the HD cameo has none.
            mask[36:, :] = False
        scored = []
        for label, crop, hd_rgb, hd_alpha in candidates:
            both = mask & (hd_alpha > 0.5)
            if both.sum() < mask.sum() * 0.8 or not both.any():
                continue
            diff = float(np.abs(hd_rgb[both] - rgb[both]).mean())
            scored.append((diff, label, crop))
        # Chrome of the other side never stands in for this side's.
        prefix = lambda label: label.split("-")[0] if "-" in label else None
        own = [e for e in scored if prefix(e[1]) in (None, *sides[name])]
        scored = sorted(own or scored, key=lambda entry: entry[0])
        best = scored[0] if scored else None
        # The runner-up is another picture: a veteran cameo and its plain
        # icon, or a strip's frames, are the same art.
        base = lambda label: label.split("+")[0].split("#")[0].replace("uico", "icon")
        other = next((e for e in scored[1:] if base(e[1]) != base(best[1])), None) if best else None
        ratio = best[0] / other[0] if best and other and other[0] > 0 else 0.0
        limit = MATCH_RATIO if (w, h) == (60, 48) else MATCH_RATIO_CHROME
        # Only a cameo is sure by distance: chrome siblings share all but a
        # small icon, which a blank button or a missing frame lacks.
        sure = (w, h) == (60, 48) and best is not None and best[0] <= MATCH_SURE
        by_eye = CAMEO_BY_EYE.get(name[:8]) if (w, h) == (60, 48) else None
        if by_eye:
            crop = next(crop for label, crop, *_ in candidates if label == by_eye)
            Image.fromarray(crop).save(out / f"{name}.png", optimize=True)
            matched.append((name, w, h, by_eye + "(eye)", 0.0, 0.0))
        elif best and (sure or (best[0] <= MATCH_LIMIT and ratio <= limit)):
            Image.fromarray(best[2]).save(out / f"{name}.png", optimize=True)
            matched.append((name, w, h, best[1], round(best[0], 1), round(ratio, 2)))
        else:
            near = (best[1], round(best[0], 1), round(ratio, 2)) if best else None
            missed.append((name, w, h, near))
    report = mod / "hd_art/pack/sidebar-report.txt"
    with report.open("w") as file:
        for row in matched:
            file.write("matched %s %dx%d %s %.1f %.2f\n" % row)
        for name, w, h, near in missed:
            file.write(f"retail {name} {w}x{h} nearest={near}\n")
    print(f"sidebar: {len(matched)} pieces HD, {len(missed)} stay retail; {report}")


SHELL_DUMP = DUMPS / "shell-dump"
# RA2 HD's menu pictures outside the pack, each drawn at about 2x to 3.3x
# of a retail page or dialog (non-integer: resampled to 4x of the piece).
SHELL_PICTURES = [
    "dialog-background-r2.png",
    "dialog-background-yr-r2.png",
    "save-files-neutral-r3.png",
    "save-files-allied-r3.png",
    "save-files-soviet-r3.png",
    "yuri-pause-emblem-hd-v2.png",
]
# Without a runner-up of the same shape, only this close a picture counts.
SHELL_ALONE_LIMIT = 30.0
# Dark pictures stay close in colour even when the art differs; the shapes
# must also agree (luminance correlation over the drawn pixels).
SHELL_SHAPE = 0.7


def luminance_correlation(a_rgb, b_rgb, mask) -> float:
    import numpy as np

    weights = np.array([0.299, 0.587, 0.114], dtype=np.float32)
    a = a_rgb[mask] @ weights
    b = b_rgb[mask] @ weights
    a, b = a - a.mean(), b - b.mean()
    return float((a * b).sum() / np.sqrt((a * a).sum() * (b * b).sum() + 1e-6))


def tone_matched(picture, hd_rgb, rgb, mask):
    """A menu picture outside the pack graded to the piece's mean colour
    (the retail game shades some copies, such as the save list's map)."""
    import numpy as np

    gain = rgb[mask].mean(axis=0) / np.maximum(hd_rgb[mask].mean(axis=0), 1.0)
    gain = np.clip(gain, 0.3, 1.2)
    graded = picture.astype(np.float32)
    graded[..., :3] = np.clip(graded[..., :3] * gain, 0, 255)
    return graded.astype(np.uint8), hd_rgb * gain


def shell_candidates(pack: Path, ra2hd: Path):
    """(label, RGBA array) of every picture a menu piece may take: the
    pack's interface files (the menu button grid and strip cut into
    frames) and the menu pictures in `public/res/ui`."""
    import json

    import numpy as np

    manifest = json.loads((pack / "manifest.json").read_text())
    out = []
    for asset in manifest["assets"]:
        name, file = asset["id"], asset["file"]
        if file.endswith("icon.png") or "-" in name and name.split("-")[0] in ("allied", "soviet", "yuri"):
            continue
        if name in ("cameo-rank", "gorep.shp") or not file.endswith(".png"):
            continue
        pixels = np.asarray(Image.open(pack / file).convert("RGBA"))
        if name == "menu-button-states":
            # sdbtnanm.shp: 17 frames of 156x42 in a 4x5 grid.
            for frame in range(17):
                x, y = (frame % 4) * 624, (frame // 4) * 168
                out.append((f"{name}@{frame}", pixels[y : y + 168, x : x + 624]))
        elif name == "menu-mnbttn":
            for frame in range(3):
                out.append((f"{name}@{frame}", pixels[:, frame * 504 : (frame + 1) * 504]))
        else:
            out.append((name, pixels))
    for file in SHELL_PICTURES:
        out.append((file, np.asarray(Image.open(ra2hd / "public/res/ui" / file).convert("RGBA"))))
    return out


def shell(mod: Path, ra2hd: Path) -> None:
    import numpy as np

    out = mod / "hd_art/pack/shell"
    out.mkdir(parents=True, exist_ok=True)
    candidates = shell_candidates(PACK, ra2hd)
    resized = {}
    matched, missed = [], []
    def best_picture(rgba):
        """(fits, best, ratio) of the closest candidate for one piece."""
        h, w = rgba.shape[:2]
        rgb = rgba[..., :3].astype(np.float32)
        mask = rgba[..., 3] > 128
        if not mask.any():
            return False, None, 0.0
        scored = []
        for label, pixels in candidates:
            ph, pw = pixels.shape[:2]
            if pw < w * 1.5 or abs((pw / ph) / (w / h) - 1) > 0.02:
                continue
            key = (label, w, h)
            if key not in resized:
                picture = pixels
                if (pw, ph) != (w * 4, h * 4):
                    picture = np.asarray(
                        Image.fromarray(pixels).resize((w * 4, h * 4), Image.LANCZOS)
                    )
                resized[key] = (picture, *downscale(picture))
            picture, hd_rgb, hd_alpha = resized[key]
            both = mask & (hd_alpha > 0.5)
            if both.sum() < mask.sum() * 0.8:
                continue
            if luminance_correlation(rgb, hd_rgb, both) < SHELL_SHAPE:
                continue
            if label in SHELL_PICTURES:
                picture, hd_rgb = tone_matched(picture, hd_rgb, rgb, both)
            scored.append((float(np.abs(hd_rgb[both] - rgb[both]).mean()), label, picture))
        scored.sort(key=lambda entry: entry[0])
        best = scored[0] if scored else None
        base = lambda label: label.split("@")[0]
        other = next((e for e in scored[1:] if base(e[1]) != base(best[1])), None) if best else None
        ratio = best[0] / other[0] if best and other and other[0] > 0 else 0.0
        fits = bool(best) and (
            (other is not None and best[0] <= MATCH_LIMIT and ratio <= MATCH_RATIO)
            or (other is None and best[0] <= SHELL_ALONE_LIMIT)
        )
        return fits, best, ratio

    for path in sorted(SHELL_DUMP.glob("*.rgba")):
        rgba = read_dump(path)
        h, w = rgba.shape[:2]
        if not (rgba[..., 3] > 128).any():
            continue
        fits, best, ratio = best_picture(rgba)
        if fits:
            Image.fromarray(best[2]).save(out / f"{path.stem}.png", optimize=True)
            matched.append((path.stem, w, h, best[1], round(best[0], 1), round(ratio, 2)))
        else:
            near = (best[1], round(best[0], 1), round(ratio, 2)) if best else None
            missed.append((path.stem, w, h, near))
    report = mod / "hd_art/pack/shell-report.txt"
    with report.open("w") as file:
        for row in matched:
            file.write("matched %s %dx%d %s %.1f %.2f\n" % row)
        for name, w, h, near in missed:
            file.write(f"retail {name} {w}x{h} nearest={near}\n")
    print(f"shell: {len(matched)} pieces HD, {len(missed)} stay retail; {report}")


CURSOR_SOURCE = Path(P.work('phase2', 'work', 'cursor'))


def cursor(mod: Path, ra2hd: Path) -> None:
    import time

    import numpy as np

    sys.path.insert(0, str(Path(__file__).resolve().parent.parent / 'phase1'))
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    from apng_frames import save_apng
    from convert_pictures import decode_shp

    from native_trace import sample_native_ui

    shp = (CURSOR_SOURCE / "x-mouse.sha/extract/mouse.sha").read_bytes()
    raw = (CURSOR_SOURCE / "x-mousepal.pal/extract/mousepal.pal").read_bytes()[:768]
    palette = (np.frombuffer(raw, dtype=np.uint8).reshape(256, 3).astype(np.uint32) * 255 // 63).astype(np.uint8)
    (cw, ch), frames = decode_shp(shp)
    started = time.time()
    traced, cache = [], {}
    for x, y, w, h, pixels in frames:
        canvas = np.zeros((ch, cw, 4), dtype=np.uint8)
        if pixels is not None:
            index = np.frombuffer(pixels, dtype=np.uint8).reshape(h, w)
            region = canvas[y : y + h, x : x + w]
            region[..., :3] = palette[index]
            region[..., 3] = np.where(index > 0, 255, 0)
        key = canvas.tobytes()
        if key not in cache:
            cache[key] = sample_native_ui(canvas)
        traced.append(cache[key])
    out = mod / "mouse.png"
    save_apng(traced, str(out))
    print(f"cursor: {out} {len(traced)} frames at {cw * 4}x{ch * 4} "
          f"({len(cache)} distinct) in {time.time() - started:.0f} s")


LOADING_DUMP = DUMPS / "loading-dump"
# Where RA2 HD draws a country's unit picture on the 800x600 loading art
# (LoadingScreen.tsx): left, top, width, height.
LOADING_UNIT_BOX = (210, 8, 186, 150)
LOADING_UNITS = "ustates france germany ukingdom russia cuba libya iraq korea".split()
# The loading pictures go in at 2x: the art around the unit is retail.
LOADING_SCALE = 2


def loading(mod: Path, ra2hd: Path) -> None:
    """Each country's 800x600 loading art (dumped by one spawn per country,
    `loading-dump/c<country>/`) with RA2 HD's unit picture laid in, or
    Yuri's whole HD background, written to the shell pack."""
    import numpy as np

    out = mod / "hd_art/pack/shell"
    out.mkdir(parents=True, exist_ok=True)
    k = LOADING_SCALE
    units = {
        name: np.asarray(Image.open(PACK / f"loading-unit-{name}.png").convert("RGBA"))
        for name in LOADING_UNITS
    }
    yuri = Image.open(PACK / "loading-background-yuri.png").convert("RGBA")
    rows = []
    seen = set()
    for path in sorted(LOADING_DUMP.glob("*/*.rgba")):
        if path.stem in seen:
            continue
        rgba = read_dump(path)
        if rgba.shape[:2] != (600, 800):
            continue
        seen.add(path.stem)
        x, y, w, h = LOADING_UNIT_BOX
        crop = rgba[y : y + h, x : x + w]
        rgb, mask = crop[..., :3].astype(np.float32), crop[..., 3] > 128
        best = None
        for name, pixels in units.items():
            hd_rgb, hd_alpha = downscale(pixels)
            both = mask & (hd_alpha > 0.5)
            score = float(np.abs(hd_rgb[both] - rgb[both]).mean())
            shape = luminance_correlation(rgb, hd_rgb, both)
            if shape >= 0.6 and (best is None or score < best[0]):
                best = (score, name)
        whole_rgb, whole_alpha = downscale(np.asarray(yuri.resize((3200, 2400), Image.LANCZOS)))
        both = (rgba[..., 3] > 128) & (whole_alpha > 0.5)
        full = rgba[..., :3].astype(np.float32)
        if luminance_correlation(full, whole_rgb, both) >= 0.8:
            picture = yuri.resize((800 * k, 600 * k), Image.LANCZOS)
            rows.append((path.stem, "loading-background-yuri"))
        elif best is not None and best[0] <= MATCH_LIMIT:
            picture = Image.fromarray(rgba).resize((800 * k, 600 * k), Image.LANCZOS)
            unit = Image.fromarray(units[best[1]]).resize((w * k, h * k), Image.LANCZOS)
            picture.paste(unit, (x * k, y * k))
            rows.append((path.stem, f"loading-unit-{best[1]} {best[0]:.1f}"))
        else:
            rows.append((path.stem, "retail"))
            continue
        picture.save(out / f"{path.stem}.png", optimize=True)
    report = mod / "hd_art/pack/loading-report.txt"
    report.write_text("".join(f"{stem} {what}\n" for stem, what in rows))
    print(f"loading: {sum(what != 'retail' for _, what in rows)} of {len(rows)} loading pictures HD; {report}")


def result(mod: Path, ra2hd: Path) -> None:
    """RA2 HD's result banner pictures (2x of 436x112) into the pack; the
    engine letters the game's own text over them
    (`render/ra2hd_result_banner.rs`)."""
    import shutil

    out = mod / "hd_art/pack/result"
    out.mkdir(parents=True, exist_ok=True)
    for outcome in ("victory", "defeat"):
        shutil.copyfile(ra2hd / f"public/res/ui/result-{outcome}-hd-v1-2x.png", out / f"{outcome}.png")
    print(f"result: 2 banner pictures; {out}")


STEPS = {"cursor": cursor, "loading": loading, "result": result, "score": score, "shell": shell, "sidebar": sidebar}


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--mod", type=Path, default=DEFAULT_MOD)
    parser.add_argument("--ra2hd", type=Path, default=DEFAULT_RA2HD)
    parser.add_argument("steps", nargs="+", choices=sorted(STEPS))
    args = parser.parse_args()
    for step in args.steps:
        STEPS[step](args.mod, args.ra2hd)
    return 0


if __name__ == "__main__":
    sys.exit(main())
