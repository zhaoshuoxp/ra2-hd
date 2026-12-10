#!/bin/bash
# Phase 2, W3.2: the terrain seam fixes, in order (fix_terrain_seams.py).
# PACK is the art pack to change (default: the installed one), KEEP where
# the pictures it replaces are kept. Every run first puts the kept
# originals back, so the script can be run again.
set -e
eval "$(python3 "$(dirname "$0")/../ra2hd_paths.py" --shell)"  # RA2HD_* paths (ra2hd/config.toml)
tools="$(cd "$(dirname "$0")" && pwd)"
cd "$RA2HD_WORK"
PACK=${PACK:-$RA2HD_MOD/hd_art/pack}
KEEP=${KEEP:-phase1/work/seam-fix-orig/terrain}
fix() { python3 "$tools/fix_terrain_seams.py" --pack "$PACK" --keep "$KEEP" "$@"; }
# Members with letter variants (the game picks one per cell at random).
variants() { for v in $2; do echo "$1$v.$3"; done; }
seq2() { for i in $(seq "$2" "$3"); do printf "%s%02d.%s\n" "$1" "$i" "$4"; done; }

if [ -d "$KEEP" ]; then
    for f in "$KEEP"/*.png; do
        [ -e "$f" ] && cp "$f" "$PACK/terrain/"
    done
fi

# New urban Clerx01/Clerx01a and urban clear01: flat pale variants.
fix --theater NEWURBAN variant Clerx01.ubn=Clerx01b.ubn Clerx01a.ubn=Clerx01e.ubn
fix --theater URBAN variant clear01.urb=clear01b.urb

# Desert and urban cliffs: the sand at the foot and on top.
fix --theater DESERT ground clear01.des $(seq2 cliff 1 40 des) $(variants cliff33 a des) $(variants cliff34 a des)
fix --theater URBAN ground clear01a.urb $(seq2 cliff 1 40 urb) $(variants cliff33 a urb) $(variants cliff34 a urb)

# Desert cliffs: a dark rim along the diamond's edge where the cliff meets
# plain sand (after the ground fix: it works on the pictures as left).
fix --theater DESERT rim $(seq2 cliff 1 40 des) $(variants cliff33 a des) $(variants cliff34 a des)

# Urban stone walls: a dark column at the face's end shows as a post where
# two pieces meet (after the ground fix: it works on the pictures as left).
fix --theater URBAN wall $(seq2 cliff 1 40 urb) $(variants cliff33 a urb) $(variants cliff34 a urb)

# Temperate paved roads: the kerb's dark outline on the edge.
fix --theater TEMPERATE kerb $(seq2 Proad 1 21 tem) \
    $(variants Proad01 'a b c' tem) $(variants Proad02 'a b c' tem) $(seq2 proadc 1 14 tem) $(seq2 p_end 1 4 tem)

# New urban pave shore: the groove and line on the pavement side.
fix --theater NEWURBAN band pshore01.ubn:0:SW pshora01.ubn:0:SW,SE pshore07.ubn:0:NE \
    pshora03.ubn:0:NW,SW pshore08.ubn:0:SE pshora04.ubn:0:SW,SE pshore06.ubn:0:NE,SE \
    pshore03.ubn:0:SW

# Snow cliffs: the snow beside them a little lighter.
fix --theater SNOW --own-texture ground clear01.sno $(seq2 cliff 1 40 sno) $(variants cliff33 a sno) $(variants cliff34 a sno)
