#!/bin/bash
# RA2 HD fork, phase 2 (W5): assemble RA2HD.app, the owner's playable macOS
# build. See tools/ra2hd/README.md, topic "Playable build".
#
#   tools/ra2hd/build_app.sh [--no-build] [--no-mod] [OUT_DIR]
#
# --no-mod leaves the mod out: the public edition's app, which plays the
# shared mod volumes unpacked into RA2HD-Mod beside it (src/util/ra2hd_app.rs,
# phase 4, topic 44).
#
# Builds the release program (unless --no-build) and writes OUT_DIR/RA2HD.app
# (default OUT_DIR: ~/RA2HD-Phase2): the program named RA2HD, which keeps its
# data in ~/Library/Application Support/RA2HD (src/util/ra2hd_app.rs), and
# the HD mod in Contents/Resources/Mods/RA2HD. A plain release build carries
# the languages and VERA's terrain inside the program, so nothing else is
# needed. The mod is cloned (APFS copy-on-write), which costs no space.
#
# Environment: RA2HD_MOD, the mod folder to ship (default: the `mod` path of
# ra2hd/config.toml, see ra2hd/tools/ra2hd_paths.py).
#
# Never run this while the owner runs a benchmark or a test on this Mac.
set -euo pipefail
repo="$(cd "$(dirname "$0")/../.." && pwd)"
build=1
with_mod=1
while [ $# -gt 0 ]; do
  case "$1" in
    --no-build) build=0; shift ;;
    --no-mod) with_mod=0; shift ;;
    *) break ;;
  esac
done
out="${1:-$HOME/RA2HD-Phase2}"
mod="${RA2HD_MOD:-$(python3 "$repo/ra2hd/tools/ra2hd_paths.py" mod)}"
if [ "$with_mod" = 1 ]; then
  [ -d "$mod/hd_art" ] || { echo "no mod at $mod" >&2; exit 1; }
fi

cd "$repo"
if [ "$build" = 1 ]; then
  cargo build --release --bin vera20k 2>&1 | tail -2
fi
program="$repo/target/release/vera20k"
[ -x "$program" ] || { echo "no program at $program" >&2; exit 1; }

stage="$out/.RA2HD.app.new"
rm -rf "$stage"
mkdir -p "$stage/Contents/MacOS" "$stage/Contents/Resources/Mods"
version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
commit="$(git rev-parse --short HEAD)$(git diff --quiet HEAD -- src || echo +)"
stamp="$(date +%Y%m%d.%H%M%S)"
# Upstream's Info.plist, renamed; the version names the fork commit built.
sed -e 's/<string>VERA20K<\/string>/<string>RA2HD<\/string>/' \
  -e 's/io\.github\.yuriplanet\.vera20k/local.ra2hd.phase2/' \
  -e "s/@VERSION@/$version-ra2hd-$commit/" -e "s/@BUILD@/$stamp/" \
  -e 's/@MINIMUM_MACOS@/12.0/' \
  -e 's/VERA20K reads/RA2HD reads/' \
  .github/release/macos/Info.plist.in > "$stage/Contents/Info.plist"
plutil -lint -s "$stage/Contents/Info.plist"
cp "$program" "$stage/Contents/MacOS/RA2HD"
cp LICENSE-GPL "$stage/Contents/Resources/"
# Icon: upstream's red star (no tile; this build is not distributed).
iconset="$out/.RA2HD.iconset"
rm -rf "$iconset"
mkdir -p "$iconset"
for size in 16 32 128 256 512; do
  sips -s format png -z "$size" "$size" .github/release/icon.png \
    --out "$iconset/icon_${size}x${size}.png" > /dev/null
  sips -s format png -z $((size * 2)) $((size * 2)) .github/release/icon.png \
    --out "$iconset/icon_${size}x${size}@2x.png" > /dev/null
done
iconutil -c icns -o "$stage/Contents/Resources/RA2HD.icns" "$iconset"
rm -rf "$iconset"
if [ "$with_mod" = 1 ]; then
  cp -cR "$mod" "$stage/Contents/Resources/Mods/RA2HD"
fi
codesign --force --sign - "$stage"
codesign --verify --strict "$stage"
# Replace the previous app only once the new one is complete.
rm -rf "$out/RA2HD.app"
mv "$stage" "$out/RA2HD.app"
if [ "$with_mod" = 1 ]; then
  echo "built $out/RA2HD.app ($version-ra2hd-$commit, mod $(du -sh "$mod" | cut -f1))"
else
  echo "built $out/RA2HD.app ($version-ra2hd-$commit, no mod)"
fi
