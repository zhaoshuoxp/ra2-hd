#!/bin/bash
# RA2 HD, phase 4 (P6, topic 44): the public edition's release files, which
# carry no game files of EA's (ra2hd/docs/phase4-release-audit.md).
#
#   ra2hd/packaging/build_release.sh OUT_DIR --windows-exe EXE [--no-build]
#                                    [--programs-only]
#
# EXE is vera20k.exe from the "RA2 HD Windows program" workflow
# (.github/workflows/ra2hd-windows.yml). Writes into OUT_DIR (which must not
# exist):
#   RA2HD-<v>-macOS-arm64.zip      RA2HD.app without the mod (ad-hoc signed)
#   RA2HD-<v>-Windows-x64.zip      RA2HD-Windows: RA2HD.cmd, README.md,
#                                  windows\playable.ps1, windows\vera20k.exe
#   RA2HD-<v>-Mod.7z.001...        RA2HD-Mod, the packed HD mod for both
#                                  platforms, in 1900 MiB store-only volumes
#   RA2HD-<v>-Movies.7z.001...     RA2HD-Movies, KingsZNHONE's HD movie pack
#   SHA256SUMS.txt                 every file above
#   stage/                         the unpacked folders, for a test run
# --programs-only writes the two programs and SHA256SUMS.txt alone: a release
# whose HD art and movies are an earlier release's volumes, which its notes
# link to (1.1.0 plays 1.0.0's). It needs no mod and no movie pack here.
# Environment: RA2HD_PROGRAM, the macOS program to ship with --no-build
# (tools/ra2hd/build_app.sh).
# The version is the fork's (src/util/ra2hd_app.rs, VERSION). Needs 7zz
# (Homebrew sevenzip). Paths: ra2hd/config.toml (mod, movies).
# Never run this while the owner runs a benchmark or a test on this Mac.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
repo="$(cd "$here/../.." && pwd)"
out=""
exe=""
build=1
packs=1
while [ $# -gt 0 ]; do
  case "$1" in
    --windows-exe) exe="$2"; shift 2 ;;
    --no-build) build=0; shift ;;
    --programs-only) packs=0; shift ;;
    -*) echo "unknown option $1" >&2; exit 2 ;;
    *) out="$1"; shift ;;
  esac
done
[ -n "$out" ] && [ -n "$exe" ] || { echo "usage: build_release.sh OUT_DIR --windows-exe EXE [--no-build] [--programs-only]" >&2; exit 2; }
[ ! -e "$out" ] || { echo "$out exists" >&2; exit 1; }
[ -f "$exe" ] || { echo "no $exe" >&2; exit 1; }
"$here/check_windows_exe.sh" "$exe"
for file in dxcompiler.dll LICENSE-DXC.txt; do
  [ -f "$(dirname "$exe")/$file" ] || {
    echo "no $file beside $exe (both are in the workflow's artifact)" >&2; exit 1; }
done
command -v 7zz > /dev/null || { echo "no 7zz (brew install sevenzip)" >&2; exit 1; }
version="$(sed -n 's/^pub const VERSION: &str = "\(.*\)";/\1/p' "$repo/src/util/ra2hd_app.rs")"
[ -n "$version" ] || { echo "no VERSION in src/util/ra2hd_app.rs" >&2; exit 1; }
mod=""
if [ "$packs" = 1 ]; then
eval "$(python3 "$here/../tools/ra2hd_paths.py" --shell)"
mod="$RA2HD_MOD"
[ -d "$mod/hd_art/ini" ] || { echo "no art additions in $mod/hd_art/ini (make_art_additions.py)" >&2; exit 1; }
[ -f "$RA2HD_MOVIES/manifest.json" ] || { echo "no movie pack at $RA2HD_MOVIES" >&2; exit 1; }
fi
stage="$out/stage"
mkdir -p "$stage"

if [ "$packs" = 1 ]; then
# The mod, packed, without the files taken from the game (topic 43).
if [ -f "$mod/expandmd90.mix" ]; then
  cp -cR "$mod" "$stage/RA2HD-Mod"
else
  python3 "$here/../tools/phase3/repack_mod.py" "$mod" "$stage/RA2HD-Mod"
  rm -rf "$stage/RA2HD-Mod.stage"
fi
rm -f "$stage/RA2HD-Mod/art.ini" "$stage/RA2HD-Mod/artmd.ini" "$stage/RA2HD-Mod/expand90.mix" \
  "$stage/RA2HD-Mod/hd_art/pack/reference.pal"
find "$stage/RA2HD-Mod" -name .DS_Store -delete
# Nothing of the game's may remain: no INI but the fork's own, no palette,
# string table, movie or archive but the mod's picture archives (with the
# HD art folders packed by repack_mod.py, topic 50).
left="$(cd "$stage/RA2HD-Mod" && find . -type f \( -iname '*.ini' -o -iname '*.pal' -o -iname '*.csf' \
  -o -iname '*.mix' -o -iname '*.shp' -o -iname '*.vxl' -o -iname '*.bik' \) \
  ! -path './hd_art/ini/*' ! -path './languages/ra2hd.*' ! -name 'expandmd9?.mix' \
  ! -path './hd_art/pack/*.mix' ! -path './hd_art/ui/*.mix' | head -5)"
[ -z "$left" ] || { echo "game files left in the mod: $left" >&2; exit 1; }
fi

# The macOS app, without the mod.
if [ "$build" = 1 ]; then
  "$repo/tools/ra2hd/build_app.sh" --no-mod "$stage"
else
  "$repo/tools/ra2hd/build_app.sh" --no-build --no-mod "$stage"
fi

# The Windows program.
win="$stage/RA2HD-Windows"
mkdir -p "$win/windows"
cp "$here/windows/README-public.md" "$win/README.md"
cp "$here/windows/RA2HD.cmd" "$win/RA2HD.cmd"
cp "$here/bench/windows/playable.ps1" "$win/windows/playable.ps1"
cp "$exe" "$win/windows/vera20k.exe"
# Beside the program, where wgpu looks for it; playable.ps1 copies it there.
cp "$(dirname "$exe")/dxcompiler.dll" "$(dirname "$exe")/LICENSE-DXC.txt" "$win/windows/"
# VERA's ice tiles, which playable.ps1 puts beside the program.
mkdir "$win/windows/Terrain"
cp "$repo/data/Terrain/vera_ice.mix" "$repo/data/Terrain/vera_ice_tiles.ini" "$win/windows/Terrain/"
cp "$repo/LICENSE-GPL" "$win/LICENSE-GPL"

# The movie pack, with its credit.
if [ "$packs" = 1 ]; then
cp -cR "$RA2HD_MOVIES" "$stage/RA2HD-Movies"
cat > "$stage/RA2HD-Movies/CREDITS.txt" <<'EOF'
The HD movies in this folder are KingsZNHONE's HD movie pack, which its
author shared publicly. RA2 HD redistributes it unchanged, with credit.
EOF
fi

# Archives.
(cd "$stage" && ditto -c -k --norsrc --noextattr --noqtn --keepParent RA2HD.app "../RA2HD-$version-macOS-arm64.zip")
(cd "$stage" && 7zz a -tzip -mx=9 "../RA2HD-$version-Windows-x64.zip" RA2HD-Windows > /dev/null)
if [ "$packs" = 1 ]; then
(cd "$stage" && 7zz a -t7z -mx=0 -v1900m "../RA2HD-$version-Mod.7z" RA2HD-Mod > /dev/null)
(cd "$stage" && 7zz a -t7z -mx=0 -v1900m "../RA2HD-$version-Movies.7z" RA2HD-Movies > /dev/null)
fi
(cd "$out" && shasum -a 256 RA2HD-"$version"-* > SHA256SUMS.txt)
max="$(cd "$out" && stat -f %z RA2HD-"$version"-* | sort -n | tail -1)"
[ "$max" -lt 2147483648 ] || { echo "a file is 2 GiB or more ($max bytes)" >&2; exit 1; }
cat "$out/SHA256SUMS.txt"
echo "release files in $out (source $(git -C "$repo" rev-parse --short HEAD), version $version)"
