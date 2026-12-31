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
# Builds the program (unless --no-build) with upstream's `shipping` profile,
# whole-program optimization (Cargo.toml; since RA2 HD 1.1.0, about 8% less
# time a frame than --release on the dense scene), and writes OUT_DIR/RA2HD.app
# (default OUT_DIR: ~/RA2HD-Phase2): the program named RA2HD, which keeps its
# data in ~/Library/Application Support/RA2HD (src/util/ra2hd_app.rs), and
# the HD mod in Contents/Resources/Mods/RA2HD. A plain build carries
# the languages inside the program; VERA's ice tiles go beside them in
# Contents/Resources/Terrain (src/assets/ice_pack.rs), without which a map
# that uses them does not load. The mod is cloned (APFS copy-on-write), which costs no space.
#
# Environment: RA2HD_PROGRAM, the program to ship (default: target/shipping/
# vera20k, which the build writes); RA2HD_MOD, the mod folder to ship (default: the `mod` path of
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
# Relative paths are the caller's: made absolute here, before the cd below
# (OUT_DIR need not exist yet).
absolute() {
  case "$1" in
    /*) printf '%s\n' "$1" ;;
    *) printf '%s\n' "$PWD/$1" ;;
  esac
}
out="$(absolute "$out")"
mod=""
if [ "$with_mod" = 1 ]; then
  mod="${RA2HD_MOD:-$(python3 "$repo/ra2hd/tools/ra2hd_paths.py" mod)}"
  mod="$(absolute "$mod")"
  [ -d "$mod/hd_art" ] || { echo "no mod at $mod" >&2; exit 1; }
fi
program="${RA2HD_PROGRAM:+$(absolute "$RA2HD_PROGRAM")}"

cd "$repo"
if [ "$build" = 1 ]; then
  cargo build --profile shipping --bin vera20k 2>&1 | tail -2
fi
program="${program:-$repo/target/shipping/vera20k}"
[ -x "$program" ] || { echo "no program at $program" >&2; exit 1; }

stage="$out/.RA2HD.app.new"
rm -rf "$stage"
mkdir -p "$stage/Contents/MacOS" "$stage/Contents/Resources/Mods"
version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
commit="$(git rev-parse --short HEAD)$(git diff --quiet HEAD -- src || echo +)"
stamp="$(date +%Y%m%d.%H%M%S)"
# Upstream's Info.plist, renamed; the version is RA2 HD's (VERSION in
# src/util/ra2hd_app.rs, topic 45), the build number the build time.
ra2hd_version="$(sed -n 's/^pub const VERSION: \&str = "\(.*\)";/\1/p' src/util/ra2hd_app.rs)"
sed -e 's/<string>VERA20K<\/string>/<string>RA2HD<\/string>/' \
  -e 's/io\.github\.yuriplanet\.vera20k/io.github.zhaoshuoxp.ra2hd/' \
  -e "s/@VERSION@/$ra2hd_version/" -e "s/@BUILD@/$stamp/" \
  -e 's/@MINIMUM_MACOS@/12.0/' \
  -e 's/VERA20K reads/RA2HD reads/' \
  .github/release/macos/Info.plist.in > "$stage/Contents/Info.plist"
plutil -lint -s "$stage/Contents/Info.plist"
cp "$program" "$stage/Contents/MacOS/RA2HD"
cp LICENSE-GPL "$stage/Contents/Resources/"
mkdir "$stage/Contents/Resources/Terrain"
cp data/Terrain/vera_ice.mix data/Terrain/vera_ice_tiles.ini "$stage/Contents/Resources/Terrain/"
# Icon: RA2 HD's own, the Electron RA2 HD app's (phase 4, topic 45).
cp electron/desktop/icons/app-icon.icns "$stage/Contents/Resources/RA2HD.icns"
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
  echo "built $out/RA2HD.app ($ra2hd_version, engine $version, $commit, no mod)"
fi
