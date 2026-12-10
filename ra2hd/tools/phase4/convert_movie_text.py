#!/usr/bin/env python3
"""Phase 4: movie subtitles per language into the HD mod (topic 42).

The game's subtitle files (`subtitle.txt` for Red Alert 2, `subtitlemd.txt`
for Yuri's Revenge) hold the cues' times, places, colours and text in the
language of one release. Electron RA2 HD carries the cues' text in
English, Simplified and Traditional Chinese (`public/res/locale/<language>.json`,
labels `hd:movie:<movie>:<NN>` for Red Alert 2 and `hd:movie:yr_<movie>:<NN>`
for Yuri's Revenge, NN counting the movie's cues that have text, in file
order). This writes, for each language and edition, the game's file with
each cue's text replaced by the language's line of its number (lines from
the Electron files and `movie_subtitles_extra.json`) and movies the
language has no lines for left out: `<mod>/languages/ra2hd.<tag>.<edition>.
subtitle.txt`, UTF-16 like the game's. The fork shows these for the
language in use whatever the install's own files say
(`vera20k/src/i18n/ra2hd_movie_text.rs`). The times come from the
Chinese release's files (a release whose English file has no cues).

Usage: convert_movie_text.py [--mod MOD] [--ra2hd RA2HD] [--game GAME]
"""

import os as _os, sys as _sys
_sys.path.insert(0, _os.path.join(_os.path.dirname(_os.path.abspath(__file__)), '..'))
import ra2hd_paths as P  # noqa: E402  paths from ra2hd/config.toml
import argparse
import json
import re
import sys
from pathlib import Path

DEFAULT_MOD = Path(P.get('mod'))
DEFAULT_RA2HD = Path(P.get('electron'))
DEFAULT_GAME = Path(P.get('game'))
EXTRA = Path(__file__).with_name('movie_subtitles_extra.json')

# Electron RA2 HD's language name -> VERA's tag.
LANGUAGES = {"en-US": "en", "zh-CN": "zh-CN", "zh-TW": "zh-TW"}
LABEL = re.compile(r"hd:movie:(yr_)?([a-z0-9_]+):(\d+)$", re.IGNORECASE)


def electron_lines(path: Path) -> dict:
    """{electron movie name: [line, ...]} from one Electron locale file."""
    found = {}
    for label, text in json.loads(path.read_text(encoding="utf-8")).items():
        match = LABEL.match(label)
        if match:
            name = (match.group(1) or "").lower() + match.group(2).lower()
            found.setdefault(name, {})[int(match.group(3))] = text
    lines = {}
    for name, cues in found.items():
        if sorted(cues) != list(range(len(cues))):
            raise SystemExit(f"{path.name}: {name} has gaps in its cue numbers")
        lines[name] = [cues[index] for index in range(len(cues))]
    return lines


def localized(game: str, lines: dict, prefix: str) -> tuple:
    """`game` (the native file's text) with the language's text; and how
    many movies and cues it keeps."""
    out, movie, keep, kept, cues = [], None, True, 0, 0
    begin = re.compile(r"\s*BeginMovie\s+(\S+)", re.IGNORECASE)
    for line in game.split("\r\n"):
        if line.startswith("/"):
            continue  # a line the game's parser never reads (TITLMVIE's test cues)
        match = begin.match(line)
        if match:
            name = prefix + match.group(1).lower()
            movie, number = lines.get(name), 0
            keep = movie is not None
            kept += keep
        elif re.match(r"\s*EndMovie", line, re.IGNORECASE):
            if not keep:
                keep = True
                continue
            if number != len(movie):
                raise SystemExit(f"{name}: {number} cues but {len(movie)} lines")
            movie = None
        elif movie is not None and line.strip().startswith("<") and 'Text="' in line:
            if number >= len(movie):
                raise SystemExit(f"{name}: more cues than lines")
            text = movie[number].strip().replace('"', "\u201d").replace("\n", " ")
            line = re.sub(r'Text="[^"]*"', lambda _: f'Text="{text}"', line)
            number += 1
            cues += 1
        if keep:
            out.append(line)
    return "\r\n".join(out), kept, cues


def convert(mod: Path, ra2hd: Path, game: Path) -> None:
    extra = json.loads(EXTRA.read_text(encoding="utf-8"))
    out = mod / "languages"
    out.mkdir(parents=True, exist_ok=True)
    for name, tag in LANGUAGES.items():
        lines = electron_lines(ra2hd / f"public/res/locale/{name}.json")
        for movie, languages in extra["lines"].items():
            if movie in lines:
                raise SystemExit(f"{movie} is in Electron's {name}.json already")
            lines[movie] = languages["en" if tag == "en" else tag]
        for movie, source in extra["aliases"].items():
            lines[movie] = lines[source]
        for edition, prefix, source in (("ra2", "", "subtitle.txt"), ("yr", "yr_", "subtitlemd.txt")):
            raw = (game / source).read_bytes()
            if raw[:2] != b"\xff\xfe":
                raise SystemExit(f"{source}: not UTF-16 little endian")
            text, movies, cues = localized(raw[2:].decode("utf-16-le"), lines, prefix)
            target = out / f"ra2hd.{tag}.{edition}.subtitle.txt"
            target.write_bytes(b"\xff\xfe" + text.encode("utf-16-le"))
            print(f"{target.name}: {movies} movies, {cues} cues")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--mod", type=Path, default=DEFAULT_MOD)
    parser.add_argument("--ra2hd", type=Path, default=DEFAULT_RA2HD)
    parser.add_argument("--game", type=Path, default=DEFAULT_GAME)
    args = parser.parse_args()
    convert(args.mod, args.ra2hd, args.game)
    return 0


if __name__ == "__main__":
    sys.exit(main())
