#!/usr/bin/env python3
"""Phase 2, W1.5: RA2 HD's retail text into the HD mod's language files.

RA2 HD ships the original game's string tables in English, Simplified and
Traditional Chinese for both editions (`public/res/locale/retail-<edition>-
<language>.json`, labels in lower case). This writes one VERA language
companion per edition and language, `<mod>/languages/ra2hd.<tag>.<edition>.
ini`, a `[Strings]` section of the game's own labels, which the fork puts
over the loaded string table for the language in use
(`vera20k/src/i18n/ra2hd_text.rs`). RA2 HD's own labels (`hd:`) are left
out but those of the startup edition page, and so are labels a VERA
language file cannot hold (plural brackets, empty text).

Usage: convert_text.py [--mod MOD] [--ra2hd RA2HD]
"""

import os as _os, sys as _sys
_sys.path.insert(0, _os.path.join(_os.path.dirname(_os.path.abspath(__file__)), '..'))
import ra2hd_paths as P  # noqa: E402  paths from ra2hd/config.toml
import argparse
import json
import sys
from pathlib import Path

DEFAULT_MOD = Path(P.get('mod'))
DEFAULT_RA2HD = Path(P.get('electron'))

# RA2 HD's own labels the fork's startup edition page reads
# (`vera20k/src/app/ra2hd_edition_page.rs`), from `public/res/locale/<language>.json`.
EDITION_PAGE_LABELS = (
    "hd:chooseedition", "hd:editionra2", "hd:editionyr", "hd:originalgame",
    "hd:expansion", "hd:startupcopyright",
)

# RA2 HD's language name -> VERA's tag.
LANGUAGES = {"en-US": "en", "zh-CN": "zh-CN", "zh-TW": "zh-TW"}
EDITIONS = ("ra2", "yr")


def wanted(label: str, text: str) -> bool:
    own = label.startswith("hd:") and label not in EDITION_PAGE_LABELS
    return bool(text.strip()) and not own and "[" not in label and "=" not in label


def convert(mod: Path, ra2hd: Path) -> None:
    out = mod / "languages"
    out.mkdir(parents=True, exist_ok=True)
    for name, tag in LANGUAGES.items():
        for edition in EDITIONS:
            source = ra2hd / f"public/res/locale/retail-{edition}-{name}.json"
            labels = json.loads(source.read_text(encoding="utf-8"))["labels"]
            own = json.loads((ra2hd / f"public/res/locale/{name}.json").read_text(encoding="utf-8"))
            own = {key.lower(): value for key, value in own.items()}
            labels = dict(labels, **{key: own[key] for key in EDITION_PAGE_LABELS if key in own})
            lines = [
                f"; RA2 HD's {source.name}, written by phase2/tools/convert_text.py.",
                "[Strings]",
            ]
            kept = 0
            for label in sorted(labels):
                text = labels[label]
                if not wanted(label, text):
                    continue
                text = text.replace("\r\n", "\n").replace("\n", "\\n")
                lines.append(f"{label.upper()}={text}")
                kept += 1
            target = out / f"ra2hd.{tag}.{edition}.ini"
            target.write_text("\n".join(lines) + "\n", encoding="utf-8")
            print(f"{target.name}: {kept} labels")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--mod", type=Path, default=DEFAULT_MOD)
    parser.add_argument("--ra2hd", type=Path, default=DEFAULT_RA2HD)
    args = parser.parse_args()
    convert(args.mod, args.ra2hd)
    return 0


if __name__ == "__main__":
    sys.exit(main())
