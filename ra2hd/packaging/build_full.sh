#!/bin/bash
# RA2 HD fork, phase 4 (topic 46): the owner's full edition, never published.
# Both programs carry the retail game folder, the HD mod and the HD movies,
# so each unpacks and plays with no game folder question.
#
#   ra2hd/packaging/build_full.sh OUT_DIR --game DIR [--windows-exe EXE] \
#       [--program MAC_PROGRAM] [--mod PACKED_MOD] [--no-mac] [--no-zip]
#
# Writes into OUT_DIR (which must not exist):
#   RA2HD.app      Contents/Resources/Mods/RA2HD (the packed mod),
#                  Contents/Resources/Game (the game folder) and
#                  Contents/Resources/RA2HD-Movies; the program sets
#                  VERA.INI's [Paths] GameDir to the bundled game on every
#                  launch (src/util/ra2hd_app.rs, GAME)
#   RA2HD/         RA2HD.exe with VERA.INI ([Paths] GameDir=Game, relative to
#                  it), Mods\RA2HD, Game, RA2HD-Movies and Terrain (VERA's ice
#                  tiles, src/assets/ice_pack.rs) beside it
#   RA2HD-<version>-Full-macOS-arm64.zip, RA2HD-<version>-Full-Windows-x64.zip
#                  (stored, not compressed), unless --no-zip
#
# --game: a retail Yuri's Revenge folder (ra2.mix, ra2md.mix).
# --windows-exe: the Windows program (ra2hd-windows.yml's vera20k.exe, with
#   the artifact's dxcompiler.dll and LICENSE-DXC.txt beside it);
#   without it only the macOS edition is made, and with --no-mac only the
#   Windows one.
# --program: the macOS program (default: target/shipping/vera20k).
# --mod: a packed mod (expandmd90.mix); default: the `mod` path of
#   ra2hd/config.toml, packed by repack_mod.py when it is loose.
# Movies: the `movies` path of ra2hd/config.toml.
# Never run this while the owner runs a benchmark or a test on this Mac.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
repo="$(cd "$here/../.." && pwd)"
eval "$(python3 "$here/../tools/ra2hd_paths.py" --shell)"
out="" game="" exe="" program="" mod="$RA2HD_MOD" zip=1 mac=1
while [ $# -gt 0 ]; do
  case "$1" in
    --game) game="$2"; shift 2 ;;
    --windows-exe) exe="$2"; shift 2 ;;
    --program) program="$2"; shift 2 ;;
    --mod) mod="$2"; shift 2 ;;
    --no-mac) mac=0; shift ;;
    --no-zip) zip=0; shift ;;
    -*) echo "unknown option $1" >&2; exit 2 ;;
    *) out="$1"; shift ;;
  esac
done
[ -n "$out" ] && [ -n "$game" ] && { [ -n "$exe" ] || [ "$mac" = 1 ]; } || {
  echo "usage: build_full.sh OUT_DIR --game DIR [--windows-exe EXE] [--program P] [--mod M] [--no-mac] [--no-zip]" >&2; exit 2; }
[ ! -e "$out" ] || { echo "$out exists" >&2; exit 1; }
[ -f "$game/ra2.mix" ] && [ -f "$game/ra2md.mix" ] || { echo "no game archives in $game" >&2; exit 1; }
if [ -n "$exe" ]; then
  [ -f "$exe" ] || { echo "no Windows program $exe" >&2; exit 1; }
  "$here/check_windows_exe.sh" "$exe"
  for file in dxcompiler.dll LICENSE-DXC.txt; do
    [ -f "$(dirname "$exe")/$file" ] || {
      echo "no $file beside $exe (both are in the workflow's artifact)" >&2; exit 1; }
  done
fi
movies="$RA2HD_MOVIES"
[ -f "$movies/manifest.json" ] || { echo "no HD movies at $movies" >&2; exit 1; }
version="$(sed -n 's/^pub const VERSION: \&str = "\(.*\)";/\1/p' "$repo/src/util/ra2hd_app.rs")"
# Both programs are of this version: --program and --windows-exe name files
# that an earlier build may have left.
program="${program:-$repo/target/shipping/vera20k}"
[ "$mac" = 1 ] || program=""
for file in "$program" "$exe"; do
  [ -n "$file" ] || continue
  LC_ALL=C grep -a -q "RA2 HD $version (VERA20K " "$file" || {
    echo "$file is not RA2 HD $version" >&2; exit 1; }
done
mkdir -p "$out"
out="$(cd "$out" && pwd)"

if [ ! -f "$mod/expandmd90.mix" ]; then
  python3 "$here/../tools/phase3/repack_mod.py" "$mod" "$out/.mod"
  mod="$out/.mod"
fi
copy_mod() {  # copy_mod DEST: the packed mod without Finder litter
  cp -cR "$mod" "$1"
  find "$1" -name .DS_Store -delete
  rm -f "$1/expand90.mix"
}

# macOS: one app.
if [ "$mac" = 1 ]; then
RA2HD_MOD="$mod" RA2HD_PROGRAM="$program" \
  "$repo/tools/ra2hd/build_app.sh" --no-build --no-mod "$out"
res="$out/RA2HD.app/Contents/Resources"
copy_mod "$res/Mods/RA2HD"
# Red Alert 2 Mode's name of the 2x pictures, a link inside the bundle
# (the program would otherwise add a hard link after signing).
ln -s expandmd90.mix "$res/Mods/RA2HD/expand90.mix"
cp -cR "$game" "$res/Game"
cp -cR "$movies" "$res/RA2HD-Movies"
find "$res/Game" "$res/RA2HD-Movies" -name .DS_Store -delete
codesign --force --sign - "$out/RA2HD.app"
codesign --verify --strict "$out/RA2HD.app"
fi

# Windows: one folder.
if [ -n "$exe" ]; then
win="$out/RA2HD"
mkdir -p "$win/Mods"
cp "$exe" "$win/RA2HD.exe"
cp "$(dirname "$exe")/dxcompiler.dll" "$(dirname "$exe")/LICENSE-DXC.txt" "$win/"
cp "$repo/LICENSE-GPL" "$win/"
mkdir "$win/Terrain"
cp "$repo/data/Terrain/vera_ice.mix" "$repo/data/Terrain/vera_ice_tiles.ini" "$win/Terrain/"
copy_mod "$win/Mods/RA2HD"
# Red Alert 2 Mode's name of the 2x pictures: a copy, since a zip keeps no
# links on Windows (windows\playable.ps1 makes a hard link instead).
cp -c "$win/Mods/RA2HD/expandmd90.mix" "$win/Mods/RA2HD/expand90.mix"
cp -cR "$game" "$win/Game"
cp -cR "$movies" "$win/RA2HD-Movies"
find "$win" -name .DS_Store -delete
# Since VERA20K v0.5.0 one VERA.INI holds the startup paths ([Paths],
# relative to the file's folder) and the settings; there is no config.toml.
# The first settings are the ones windows\playable.ps1 writes (the macOS
# app's, with Ares off: the game folder carries Ares.dll).
printf '%s\r\n' \
  "; RA2 HD fork: the full edition's first settings (ra2hd/packaging/build_full.sh)." \
  '[Paths]' 'GameDir=Game' 'Mod=RA2HD' \
  '[INI]' 'Profile=yr' \
  '[VERA]' 'HdArt=yes' 'HdArtDensity=2' 'WideMainMenu=yes' 'HdRadar=yes' 'VSync=yes' \
  'AutosaveMinutes=10' 'Ares=Off' > "$win/VERA.INI"
printf '%s\r\n' \
  "RA2 HD $version, full edition (private: carries the original game's files)." \
  '' \
  'Double-click RA2HD.exe. If Windows SmartScreen stops it, choose More info,' \
  'then Run anyway. Keep the folder together: VERA.INI names Game, Mods' \
  'and RA2HD-Movies beside the program. Settings and saves stay in this folder.' \
  '' \
  'Upgrading: unpack into a new folder, then copy your own files over from the' \
  'old one, those that are there: VERA.INI, VERAUI.INI, SkirmishSetups.ini and' \
  'the folders saves, replays, PlayProfiles, Maps and NetworkMaps. From 1.0.0' \
  'keep the new VERA.INI, which that version did not have. Unpacking over the' \
  'old folder replaces your VERA.INI with the first settings.' \
  > "$win/README.txt"
fi

if [ "$zip" = 1 ] && [ "$mac" = 1 ]; then
  (cd "$out" && ditto -c -k --norsrc --noextattr --noqtn --zlibCompressionLevel 0 --keepParent RA2HD.app \
    "RA2HD-$version-Full-macOS-arm64.zip")
fi
if [ "$zip" = 1 ] && [ -n "$exe" ]; then
  (cd "$out" && 7zz a -tzip -mx=0 -bd "RA2HD-$version-Full-Windows-x64.zip" RA2HD >/dev/null)
fi
rm -rf "$out/.mod"
echo "full edition in $out (source $(git -C "$repo" rev-parse --short HEAD))"
