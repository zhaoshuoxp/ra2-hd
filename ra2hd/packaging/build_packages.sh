#!/bin/bash
# RA2 HD: build the macOS app and the Windows playable package from this
# source and the HD mod (the release's mod volumes joined, packed, or the
# loose mod the tools in ra2hd/tools wrote).
#
#   ra2hd/packaging/build_packages.sh OUT_DIR [--with-game-data DIR] [--no-build]
#
# Writes into OUT_DIR (which must not exist):
#   RA2HD.app          the macOS program with the mod inside
#                      (tools/ra2hd/build_app.sh), and RA2HD-Movies beside it
#   RA2HD-Windows/     README.md, windows\setup.ps1, build.ps1, playable.ps1,
#                      windows\vera20k-src (this commit's source, git archive),
#                      common\mods\RA2HD (the packed mod; a loose one is packed
#                      by repack_mod.py),
#                      RA2HD-Movies, and common\yr only with --with-game-data
#
# --with-game-data DIR copies a retail game folder into common\yr: the
# owner's full edition, which is never uploaded. Without it the player points
# playable.ps1 at their own installation (-GameDir).
# Paths: ra2hd/config.toml (mod, movies); see ra2hd/tools/ra2hd_paths.py.
# Never run this while the owner runs a benchmark or a test on this Mac.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
repo="$(cd "$here/../.." && pwd)"
eval "$(python3 "$here/../tools/ra2hd_paths.py" --shell)"
out=""
game=""
build=1
while [ $# -gt 0 ]; do
  case "$1" in
    --with-game-data) game="$2"; shift 2 ;;
    --no-build) build=0; shift ;;
    -*) echo "unknown option $1" >&2; exit 2 ;;
    *) out="$1"; shift ;;
  esac
done
[ -n "$out" ] || { echo "usage: build_packages.sh OUT_DIR [--with-game-data DIR] [--no-build]" >&2; exit 2; }
[ ! -e "$out" ] || { echo "$out exists" >&2; exit 1; }
mod="$RA2HD_MOD"
[ -f "$mod/artmd.ini" ] || { echo "no mod at $mod" >&2; exit 1; }
if [ -n "$game" ]; then
  [ -f "$game/ra2md.mix" ] || { echo "no Yuri's Revenge archives in $game" >&2; exit 1; }
fi
mkdir -p "$out"

# macOS
if [ "$build" = 1 ]; then
  RA2HD_MOD="$mod" "$repo/tools/ra2hd/build_app.sh" "$out"
else
  RA2HD_MOD="$mod" "$repo/tools/ra2hd/build_app.sh" --no-build "$out"
fi
if [ -d "$RA2HD_MOVIES" ]; then
  cp -cR "$RA2HD_MOVIES" "$out/RA2HD-Movies"
fi

# Windows
win="$out/RA2HD-Windows"
mkdir -p "$win/windows/vera20k-src" "$win/common/mods"
cp "$here/windows/README.md" "$win/README.md"
cp "$here/bench/windows/setup.ps1" "$here/bench/windows/build.ps1" "$here/bench/windows/playable.ps1" \
  "$win/windows/"
git -C "$repo" archive --format=tar HEAD | tar -x -C "$win/windows/vera20k-src"
if [ -f "$mod/expandmd90.mix" ]; then
  cp -cR "$mod" "$win/common/mods/RA2HD"   # already packed (the release's mod)
else
  python3 "$here/../tools/phase3/repack_mod.py" "$mod" "$win/common/mods/RA2HD"
fi
if [ -d "$RA2HD_MOVIES" ]; then
  cp -cR "$RA2HD_MOVIES" "$win/RA2HD-Movies"
fi
if [ -n "$game" ]; then
  cp -cR "$game" "$win/common/yr"
fi
echo "packages in $out (source $(git -C "$repo" rev-parse --short HEAD))"
