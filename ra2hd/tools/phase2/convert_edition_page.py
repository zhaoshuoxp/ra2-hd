#!/usr/bin/env python3
"""Phase 2 (owner's Q3): RA2 HD's edition covers for the startup edition page.

RA2 HD's edition page (`EditionSelect.tsx`) shows the two box covers,
`public/res/editions/ra2.jpg` and `yr.jpg`. This writes them as PNG (the
engine reads PNG) into `<mod>/hd_art/ui/edition/`, where the fork's page
(`vera20k/src/app/ra2hd_edition_page.rs`) reads them. The page's labels come
from `convert_text.py`.

Usage: convert_edition_page.py [--mod MOD] [--ra2hd RA2HD]
"""
import os as _os, sys as _sys
_sys.path.insert(0, _os.path.join(_os.path.dirname(_os.path.abspath(__file__)), '..'))
import ra2hd_paths as P  # noqa: E402  paths from ra2hd/config.toml
import argparse
from pathlib import Path

from PIL import Image

DEFAULT_MOD = Path(P.get('mod'))
DEFAULT_RA2HD = Path(P.get('electron'))


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--mod", type=Path, default=DEFAULT_MOD)
    parser.add_argument("--ra2hd", type=Path, default=DEFAULT_RA2HD)
    args = parser.parse_args()
    out = args.mod / "hd_art/ui/edition"
    out.mkdir(parents=True, exist_ok=True)
    for name in ("ra2", "yr"):
        source = args.ra2hd / f"public/res/editions/{name}.jpg"
        picture = Image.open(source).convert("RGB")
        picture.save(out / f"{name}.png", optimize=True)
        print(f"{name}.png: {picture.size[0]}x{picture.size[1]}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
