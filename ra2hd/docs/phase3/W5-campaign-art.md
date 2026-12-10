# W5 campaign-only art (2026-12-09)

The phase-1/2 conversion took RA2 HD's `hd-packs` and the theaters'
`environment-packs`. RA2 HD also keeps the art it drew for the campaigns
in its campaign folders (`campaign/<game>/<map>/*.json` with their pages:
the Golden Gate, the time machines, Einstein's lab, Yuri's castle, the
Hollywood Bowl, the Psychic Dominator, mission fences, flags, farms,
headstones, scenery), and the voxel converter took only the families
tagged TEMPERATE. Both are now in the mod. The mod folder is not in git;
the tools are in `phase1/tools`, `phase2/tools` and `phase3/tools`.

## Inventory

`phase3/tools/inventory_campaigns.py` runs phase 2's inventory
(`phase2/tools/inventory_theaters.py`) over the 40 campaign maps: the
object types each places and its task forces bring (with the map's own
rules sections over the edition's), the art sections those reach, the
member VERA loads in the map's theater and RA2 HD's status for those
bytes, now with the campaign folders' manifests, and whether the
converted mod has the picture. Output: `phase3/work/w5/inventory.json`
and `summary.md`. "Campaign-only" means phase 2's skirmish inventory did
not draw that section in that theater.

| | Drawn | HD (any pack) | Retail | Campaign-only | Campaign-only retail |
|---|---|---|---|---|---|
| RA2 | 1220 | 1152 | 68 | 228 | 16 |
| YR | 1615 | 1547 | 68 | 116 | 2 |

Counted without the campaign folders, 59 RA2 and 59 YR campaign-only
rows (art section and shape) had no RA2 HD art; with them, 16 and 2.
So 43 RA2 and 57 YR rows have HD art only in the campaign folders, and
the game drew them retail. Now every row with RA2 HD art is in the mod
(the summary's "not converted" lists are empty).

## Conversion

- `phase2/tools/convert_theaters.py --campaign` (2x, then `--scale 4
  --out <mod>/4x`): the campaign folders' member manifests join the
  packs (the packs keep precedence for the same bytes), and only their
  files are written; the run's other "new" files, phase 2's own
  re-bakes, are left as they are. A campaign `reuse` manifest
  (`campaign-source-reuse`) names pages kept in another family's folder
  (an environment pack, or another mission's folder); they are found by
  the first page's SHA-256 (`page_dir`).
  - 2x: 158 pictures (153 new files, 5 replaced), 65 art sections newly
    declared in `artmd.ini` (822 -> 887 `Picture=`); 4x: 160 pictures.
  - The 5 replaced 2x pictures were retail bakes: the snow flags
    CAGEFGL, CARUFGL, CAUSFGL, and the Psychic Beacon's desert and lunar
    buildup NDPSYBMK, NLPSYBMK (now temperate's HD buildup, borrowed as
    phase 2 borrows the others). No later art fix had touched them
    (no originals in `phase1/work/*-orig`).
  - All 620 new 2x/4x files decode completely (every APNG frame).
  - Backups: the previous `artmd.ini` and file lists in the session
    scratchpad only (`artmd.ini.pre-w5`, `mod-files-pre-w5.txt`).
- `phase1/tools/convert_voxels.py --append --theater <T> --only ...`:
  the 15 voxel families RA2 HD tagged with another theater, added to
  `hd_art/pack/voxel-report.json` (126 -> 144 entries, 30 files):
  - URBAN: AMBU, BCAB, CIVP, CRUISE, FTRK, JEEP, PDPLANE, TUG, YCAB;
  - NEWURBAN: CBLC, DDBX, DOLY;
  - SNOW: PROPA, TRUCKB, WINI.
  Several are civilian cars that the urban and snow skirmish maps place
  too, so this also closes a phase-2 gap.

## Checked

Fresh captures at 2x (`captures/w5/`):

- `all01umd-hd.png`, `all01umd-retail.png` and the crops
  `all01umd-bridge-retail-vs-hd.png`, `all01umd-lab-retail-vs-hd.png`:
  the Golden Gate (CASANF04/09/10), the time machine CATIME01 and
  Einstein's lab draw RA2 HD's art.
- `sov07tmd-castle-hd.png`: Yuri's castle CATRAN03.
- `sov01t-ships-hd.png`: the cruise ships CRUISE and tugs TUG (their HD
  voxels `e63090228e50b89d` and `e43fc5617df9198e` decode in that run's
  log).

4x (2026-12-10): the same three scenes at HdArtDensity 2 and 4, ZOOM
200 (400 draws the same view, so 200 is the cap), runs
`mission-{ALL01UMD,SOV01T,SOV07TMD}-normal-20261210-1141*/1143*/1144*`
and `-114629`/`-114706` in `runs.noindex`. The 4x runs log 4310 4x
pictures and no errors; every picture sits where the 2x one does (mean
difference 0.55, 0.0 and 0.2 of 255; at this zoom 2x is already one
texel per pixel, so 4x looks the same). A file check over all 2155 4x
pictures (`check4x.py`, session scratchpad): each has its 2x twin at
exactly twice the size with the same frame count, and the 4x frame
downsampled matches the 2x one (median 4.7, worst 10.6) except the
Psychic Beacon buildup NTPSYBMK/NNPSYBMK (32-60, shadow frames ~199):
RA2 HD's 2x and 4x sources are two renders, the same shape and place
(centroids within 0.5 px), the 2x one ~10% brighter, and its shadow
frames blue and slightly smaller. Shadows draw from coverage only, so
the colour does not show; left as RA2 HD ships it.

Not checked: each of the 158 pictures one by one in a capture.

## Left retail (RA2 HD has no art)

RA2: snow CAIND01, CANEWY20/21, CARUS01, SIGN01; temperate CAMSC13;
urban CAMOV01/02 anims, CANEWY04, NAPSYA/NAPSYB anims, SROCK01 rubble;
the infantry GHOST (seal) and VLADIMIR. YR: the NAPSYB anim in new urban
and temperate.

## Owner round 2026-12-09 evening (mod, not git)

- White House fountain C[D,N,T,U]WSH18A (2x and 4x, the four theaters
  are the same file): RA2 HD drew the basin rim rounder and paler in two
  of its ten frames, so the basin jumped. `phase2/tools/fix_anim_wobble.py
  --one-state --retail cuwsh18a.shp uniturb.pal` holds the retail-still
  parts (the rim) to the per-pixel median; originals in
  `phase1/work/anim-wobble-orig/{RA2HD,4x}/CUWSH18A*` (the other theaters
  were the same bytes). Still-camera capture SOV02T (88,75), frames
  1700-1798: rim difference to frame 0 max 17.6 -> 9.8 grey levels, the
  rest the water and spray.
- Yuri Grinder YAGRND_B (grinding anim, 2x and 4x): blots of shadow above
  the building, a new place each frame (retail: one-pixel debris
  shadows). `phase2/tools/clean_anim_shadow.py --small 1` drops every
  shadow piece above the ground shadow; 0 such pixels left in all 96
  shadow frames. Originals in `phase1/work/anim-shadow-orig/{RA2HD,4x}/`.
  Not seen in a game capture (the grinding needs a unit sent in).

## Owner round 2026-12-09 night (mod, not git)

- Grinder, again (owner video: blots above the moving arms at 3-4 s).
  VERA draws a theater's letter in the picture's name, so in temperate
  `[YAGRND_B]` loads `YGGRND_B.png` (the log line `[YAGRND_B]
  YGGRND_B.png`), not the snow `YAGRND_B.png` the first pass cleaned.
  `YGGRND_B` (2x and 4x) cleaned the same way; originals beside the
  others in `phase1/work/anim-shadow-orig/`. Grinder capture (temperate
  skirmish, a grinder at 152/202 fed initiates, ZOOM 200, frames 610-1100
  every 3): pixels of aloft shadow in the crop over the building, max
  523 -> 0. Lesson: an art fix covers every theater letter of the name.
- Every other animated building (owner: "check all buildings"; the
  Soviet radar seen too): `phase3/tools/clean_anim_shadows_all.py` goes
  through each `Shadow=yes` building anim named in artmd, every theater
  letter, 2x and 4x, and erases a shadow piece other than the largest
  when it lies more than 80% outside the retail shadow (grown 2 px) or,
  where retail has no aloft shadow, wholly above the ground shadow. 344
  files read, 120 changed (log `clean-anim-shadows-all.log`); the largest
  changes were the Tesla coil, the shipyards, the repair depots, the
  Genetic Mutator, the Psychic Dominator, the Construction Yard, the oil
  derricks, the missile silos and the radars (97 px in 20 frames).
  Originals in `phase1/work/anim-shadow-orig2/{RA2HD,4x}/`. Checked in a
  capture: the radar (skirmish, ZOOM 200, 30 frames): no dark specks in
  the air, the shadow only on the ground.
- Fountain, again (owner video 2: still flashing). Frames 8 and 9 of
  C?WSH18A drew a different basin; `phase3/tools/steady_fountain.py`
  gives them the basin of frames 0 and 1 (rows from 126 at 2x down),
  keeping their own jet (a column 9 px each side of the centre, down to
  row 150), image and mask alike; 2x and 4x, the four theaters the same
  file. Originals (after the shadow pass) in
  `phase1/work/fountain-orig2/`. Still-camera capture SOV02T (88,75),
  ZOOM 200, 49 frames: rim difference between neighbouring frames max
  8.3, evenly 4-8 (the water), no spike left.
- Fountain, third time (owner video 3, YR Allied 2 ALL02UMD, the two
  fountains top left of the start base; owner: the base's place and size
  wobble). All ten HD frames draw their own rim and shadow, not only 8
  and 9, and the centre pedestal changes shape too (8 and 9 lower and
  stepped). `steady_fountain.py` v3: every colour frame takes frame 0's
  basin from row 126 (2x) down and keeps only its own water (frame 0's
  water, 2 px in) and jet; the pedestal (what is neither water nor white
  in some frame, in a box round the centre) takes frame 0's pixels but
  the jet's white; each frame's water is levelled to the frames' median
  mean and spread (8 and 9 were lighter, more contrast); every shadow
  frame is the first. Source always `phase1/work/fountain-orig2/`; 2x and
  4x, the four theaters one file. Still capture ALL02UMD (141,99), ZOOM
  200, frames 2010-2109: the rim, pedestal and shadow no longer change
  between frames (mean change in the pedestal box 24.3 before, only the
  jet's spray there now); the rim ring's neighbouring-frame difference
  max 11.8 -> 4.9.
- Fountain, fourth time (owner 2026-12-10: the base is fixed, one frame
  still jumps). Frames 8 and 9 draw their ripples in another style, so the
  water jumped going into 8 and back to 0 (art step 7.0 against 4.3-5.3).
  `steady_fountain.py` now redraws their water as a cross-fade from frame
  7's to frame 0's before levelling. Still capture ALL02UMD (141,99) ZOOM
  200, frames 2010-2109: basin change per anim step 1.4-3.7, the two
  spikes (5.2, 5.0) gone.
- Yuri bust CAEAST02 (SOV05UMD; owner: the head is not HD). The head is
  the bust's voxel turret `CAHEAD` (`TurretAnimIsVoxel=true`), and RA2
  HD's 8 headings for it sit in the campaign work folder
  (`ra2-hd/.local/campaign/yr/sov05umd/yr-cahead-r1-4-*`), not in
  `hd-packs`, so `convert_voxels.py --guns-only` never saw them. Staged
  as a turret pack (`hd-packs/campaign-sov05-cahead/yr-cahead-r1/turret/`
  in a scratch resources folder) and converted with `--theater
  NEWURBAN`: `hd_art/pack/voxels/520382321dfb807c.png` (retail
  `cahead.vxl` SHA-256 matched), added to `voxel-guns-report.json`.
  Capture SOV05UMD at ZOOM 200: the head is HD. At 100% zoom building
  guns keep their retail voxels (topic 7), the head too.
