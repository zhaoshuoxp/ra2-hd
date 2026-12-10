# Phase 2: a complete HD skirmish game on the VERA20K fork

Status: done (started 2026-12-04; final acceptance passed 2026-12-08, see
"Phase 2 result" at the end; owner decisions below). Phase 1 is done
(`docs/phase1-vertical-slice.md`, "Phase 1 result"); its follow-ups are
taken over here. Campaigns follow in phase 3 (`docs/phase3-plan.md`).

## Goal

Everything but the campaigns, finished: a player starts the game, picks
Red Alert 2 or Yuri's Revenge, sets up a skirmish on any shipped map of any
theater, plays it in HD, sees the score and plays again, all through an HD
user interface, in English, Simplified or Traditional Chinese, on the two
reference machines with phase 1's performance and the original game's
behaviour. Phase 3 then tests the campaigns through this finished game.

Owner decision (2026-12-04): the UI comes first, so campaigns can be tested
conveniently; all non-campaign work (UI, HD art for every theater, fixes)
is phase 2, a complete HD skirmish game; campaigns are phase 3.

## Scope

In:

1. **User interface**: main menu and edition choice (RA2 / YR), skirmish
   setup (map, sides, colours, teams, start positions, AI difficulty,
   credits and game options), loading screen, in-game HUD (sidebar, radar,
   cameos, power, tooltips), pause menu, options (graphics with the phase-1
   settings, sound, keyboard, language), score screen, return to menu and
   play again. Drawn with RA2 HD's HD UI art and scaled to the display
   independently of the output resolution, as RA2 HD does ("stable
   display scale").
2. **HD art for every skirmish theater**: temperate (done in phase 1),
   snow, urban, new urban, desert and lunar terrain and environment, the
   theater variants of buildings and overlays, and every unit, building and
   aircraft the skirmish rules can build for every side in both editions.
3. **Fixes**: phase 1's follow-ups (bridge heads on every template and
   bridge kind, the seam audit, art discontinuities found on the new
   theaters) and whatever the owner finds while playing.
4. **Behaviour and performance**: VERA20K's sim-scale deviations reviewed
   for skirmish AI behaviour; phase 1's performance kept across theaters
   and map sizes; phase 1's performance follow-ups.
5. **A playable build** for each reference machine that starts like a game
   (no bench scripts), with settings kept between sessions, for the
   owner's testing. Not renamed or packaged for distribution yet.
6. Regular upstream syncs (`vera20k/tools/ra2hd/sync_upstream.sh`), every
   one to three days.

Out: campaigns, HD movies and radar talk (phase 3); renaming, installers
and distribution, LAN/online (phase 4).

## What we know at the start

- **VERA20K's shell** keeps retail's 800x600 layouts and lets their art be
  swapped; custom screens are written in its Rust GUI. Traditional Chinese
  lacks a font (phase 0). The fork already added the Options entries for HD
  art (Off/2x/4x), VSync and whole zoom, with i18n keys.
- **RA2 HD's UI** (`/Users/Aone/RA2remaster/ra2-hd/src/gui`) is its own
  React/HTML design: main menu, edition choice, custom game and map
  selection, lobby, options (general, graphics, sound, keyboard, storage),
  in-game HUD, score, an optional trainer, three languages. Its HD UI art
  is described in `src/gui/hd` (for example `nativeUiBackdrops.json`: HD
  dialog backgrounds traced to retail SHPs such as `pudlgbgn.shp`), with
  the pictures in the app's resources.
- **RA2 HD's art by theater** (`GameResources`): terrain selections for
  all six theaters (`terrain-<theater>-selection.json`), environment packs
  for desert, snow, urban, new urban and lunar, and 711 object packs (187
  temperate, 270 snow, 8 new urban, 2 lunar, 246 theater-free). How much of
  each theater's buildings and overlays is covered needs an inventory
  (W2.1).
- **Phase-1 tools** (`phase1/tools`) convert pictures, terrain, voxels and
  building guns, pack MIX archives and fix bridge art; they were run on
  temperate only.

## Workstreams

### W1. User interface

1. Inventory: each screen of the skirmish flow in VERA20K's shell and in
   RA2 HD, what each offers, and which HD UI art RA2 HD has for it.
2. Display scale: the shell and the HUD laid out at a logical size and
   drawn at the display's resolution, so text and art are sharp at 4K and
   on the Legion's 2560x1600, without changing the visible battlefield.
3. HD UI art: dialog backgrounds, buttons, sidebar chrome, cameos, radar
   frame, cursors and loading screens from RA2 HD, through a converter in
   `phase1/tools` (or a new `phase2/tools`) into the shell's art slots.
4. Screens RA2 HD has and VERA20K lacks or lays out differently (edition
   choice, map selection with previews, skirmish setup details, options
   pages), in the fork's own files.
5. Languages: English, Simplified and Traditional Chinese for menus, map
   names and game text; a Traditional Chinese font.

### W2. HD art for every theater

1. Inventory: for each theater and each shipped skirmish map, the art the
   map and the rules draw, against RA2 HD's coverage. Output: what converts
   with the current tools, what needs a converter change, and what RA2 HD
   never authored (stays retail, listed for the owner).
2. Convert theater by theater (snow, urban, new urban, desert, lunar)
   with the phase-1 tools, the mod split or extended so a match loads only
   its theater's art.
3. Every side's units, buildings and aircraft in both editions, including
   naval units and the Red Alert 2 edition's own art.
4. Sign-off captures per theater, HD against retail, as in phase 1.

### W3. Fixes

1. Bridge heads registered to the deck geometry on every template, both
   axes, every bridge kind (`fix_bridge_heads.py` generalised).
2. Seam audit per theater: captures and a measure of colour and line
   steps where two art sources meet; fixes in the art.
3. Faults the owner reports from playing the builds.

### W4. Behaviour and performance

1. Sim-scale deviations (per-unit random streams, team updates every 4
   frames, capped path search, staggered patrol scans): what each changes
   in skirmish AI behaviour; make the ones that matter switchable in a
   fork-owned file, measure their cost.
2. Fidelity: HD and no-HD parity digests identical on a map of each
   theater.
3. Performance: the phase-1 scenes plus a large map of each new theater,
   on both machines; phase 1's follow-ups (upstream main-thread cost in
   `inflow`, the M2's GPU limit at 4K, the remaining frames of 50 ms or
   more, the `dense` frame-cost tick count).

### W5. Playable build

1. macOS app bundle and Windows folder that start the game directly with
   the HD mod, settings kept between sessions.
2. Updated with each milestone, so the owner plays the latest state.

## Order

1. W1.1 and W2.1 inventories first: both are reading, and they size the
   rest.
2. W5 early (a build the owner can play) and W1.2 display scale, which
   every UI screen depends on.
3. Then the UI screens (W1.3-W1.5) and the theaters (W2.2-W2.3) in
   alternation, a theater at a time with its sign-off captures.
4. W3 and W4 alongside: fixes as they are found, a performance and
   fidelity pass after each theater.

## Acceptance

1. **Complete skirmish**: from launch to main menu, edition choice,
   skirmish setup on any shipped map of any theater, play, score, return
   and play again, with no retail-only screen left in the flow; settings
   kept; three languages.
2. **Art**: on every theater, everything RA2 HD authored is drawn HD, and
   its UI art is used; the rest is listed. Owner sign-off on captures per
   theater and per UI screen.
3. **Fidelity**: HD and no-HD parity digests identical on a map of each
   theater.
4. **Performance**: on both reference machines, phase 1's results hold on
   the phase-1 scenes and on a large map of each new theater.

## Owner decisions (2026-12-04)

- **UI approach**: keep VERA20K's retail layouts, drawn with RA2 HD's HD
  UI art and the display scale. Screens VERA20K lacks (edition choice, map
  selection with previews, ...) are added in the retail style.
- **RA2 HD extras**: map previews and saves in skirmish are in. Replays
  are not a player feature in phase 2 (VERA20K's replay system may still
  serve unattended checks). The trainer moves to phase 4: it changes the
  game state, and the fork stays presentation only.
- **Effects** (explosions, projectiles, smoke): HD where RA2 HD has them
  (the W2.1 inventory looks for them; none of the 711 object packs is an
  effect pack by name), original otherwise.
- **Sim-scale deviations**: measure each one's effect on skirmish AI;
  restore retail behaviour, behind a switch in a fork-owned file, only
  where the difference is visible in play.
- **Art RA2 HD never authored**: stays retail and is listed for the
  owner; new art is not part of phase 2.

UI decisions for W1.2 (2026-12-04, from `docs/phase2-ui-inventory.md`
section 6):

- **HUD scale**: laid out on RA2 HD's 900-pixel reference height (scale =
  window height / 900), with an Options setting (Auto or fixed steps) so
  the player can change it. The visible battlefield stays phase 1's
  900-pixel-high view, set by the camera, not by the HUD scale.
- **Text**: smooth HD text with HD UI on, rasterized at the display
  scale. Faces (owner, after a comparison sheet against retail GAME.FNT,
  2026-12-04): Noto Sans for Latin, Greek and Cyrillic; Hiragino Sans GB
  W6 for Chinese. Hiragino is Apple's and ships with macOS: the program
  reads it from the system and never bundles it; on Windows and elsewhere
  the bundled Noto Sans CJK draws until a free face is chosen for them
  (phase 4 packaging).
- **Menus**: VERA's Widescreen Menus on, with RA2 HD's 16:9 pictures where
  it has them.
- **Cursor**: port RA2 HD's traced 4x cursor (W1.3).

Upstream and bench decisions (2026-12-04, relayed from the phase0-1
session with the owner's words):

- **Upstream syncs take release tags only**, not `origin/main`: merge the
  newest `vX.Y.Z` tag (no dev-build suffix) and name it in the sync
  commit. No rollback to v0.4.5: the fork's current upstream base
  (v0.4.5+51, untagged) stays, and the next sync is the v0.4.6 release
  tag once it is out. Until then nothing is merged from `origin/main`.
- **The bench always runs the Original AI** (`[VERA] OriginalAI=yes`).
  v0.4.5 made VERA AI the default skirmish opponent, so every bench run
  after the first sync fought a different AI than the runs before it;
  the W4.3 inflow A/B (3b985f4fb against current) is redone with the
  Original AI on both sides before any draw-cost change is blamed on
  upstream.

Owner decisions (2026-12-05):

- **Edition choice (Q3)**: the RA2HD app opens on a startup edition page
  laid out as RA2 HD's (box covers, language buttons, copyright lines);
  the other edition restarts the game in it (fork topic 22).
- **Cameo names (Q6)**: lettered live from the type's `UIName=` in the
  language in use, not baked into the cameo pictures. The side word
  (Allied, Soviet, Yuri; Yuri's kept on infantry) is left out to save
  room, and a long name such as Air Force Command Headquarters goes on
  two lines (fork topic 21).
- **Movies (Q8)**: the retail movies are fine as they are.
- **Computer players**: the RA2HD app starts with the original game's AI
  (`OriginalAI=yes`), as the bench does.

W2.2 status (2026-12-05): one mod declares every theater's pictures (fork
topic 20); 4x art and terrain converted for all six theaters (about
10,300 terrain pictures). Hidden HD matches on snow, urban, new urban and
desert maps show no art problem. Known gaps: 402 desert terrain pictures
with no RA2 HD match (YR's desert draws retail there); 4 cameos (the MiG, a top-down
helicopter, two placeholders) have no HD picture and are lettered over
their retail picture; bridges on
the new theaters are W3 work.

Owner decisions (2026-12-05, after the sign-off sheet):

- **W1.3-W1.5 UI signed off** on the sheet in
  `docs/phase2-ui-retail/w13-signoff.png`.
- **Edition page on every start**: the current edition goes to the main
  menu; the other restarts the game (EA logo, loading splash) back to the
  edition page.
- **Buildups**: urban, new urban, desert and lunar borrow temperate's RA2
  HD buildups where the retail SHPs match in canvas and frames (137 per
  scale).
- **Lunar now** (phase 2): converted with the rest and checked on YR's
  only lunar map, `sov06lmd.map`; the outpost, SEAL and lunar walls RA2 HD
  never drew stay retail.
- Follow-ups done the same day: the Single Player and Movies & Credits
  pages draw the HD menu scene wide; VERA's superweapon column draws the
  HD cameos.

Owner decisions (2026-12-05, evening):

- **Edition picker window** (replaces the edition page on every start):
  RA2HD.app opened by hand is a 1280x720 edition picker window with no
  intro; a pick starts the game copy in that edition, full screen with the
  EA logo and splash; its main menu has no edition switch, and leaving it
  returns to the picker (fork topic 22, 755182d92). Confirmed in the app.
- **Each edition's splash and intro**: the splash follows the edition
  (Statue of Liberty and Kirovs; Brutes and Genetic Mutator), drawn from
  the owner's GPT-made 16:9 HD art in the mod's `hd_art/ui/splash`; each
  edition plays its own first-run intro once (fork topic 23, 947234dec).
  Confirmed in the app, as are the superweapon cameo names (cb98547ab).
- VERA's superweapon column is a Phobos feature RA2HD never turns on: no
  check needed. The placeholder-picture superweapon is test-only: ignored.

Done (2026-12-05, night):

- **Upstream sync**: v0.4.7 (out the same day as v0.4.6, contains it)
  merged; two API adaptations; fork tests, fidelity (identical over 3100
  ticks) and captures pass. Upstream fault at v0.4.7: a single-player
  scenario in RA2 Mode panics in `ra2_base_defense.rs`; RA2 skirmish is
  fine.
- **Red Alert 2 edition art (W2.3)**: the mod now has its own `art.ini`
  (`phase2/tools/convert_ra2_art.py`, report in
  `phase2/work/ra2-art-report.json`): 642 sections declare HD pictures; 10
  stay retail because RA2 Mode draws RA2's own, different SHPs (cloning
  vat, psychic sensor and their anims, four urban civilian buildings).
  Checked on an RA2 Mode skirmish (`mp02t2`, revealed):
  `docs/phase2-terrain-signoff/ra2-edition-art.jpg`.
- **Sign-off sheet per theater (W2.4)**:
  `docs/phase2-terrain-signoff/sheet.jpg` (one pair per theater in the
  same folder; tool `phase2/tools/terrain_signoff_sheet.py`): signed off
  by the owner (2026-12-05) for snow, urban, new urban, desert and lunar.

## Working rules carried over

- Fork rules in `vera20k/tools/ra2hd/README.md`: every hunk marked, code in
  fork-owned files, presentation only except where W4 makes a deviation
  switchable, one topic one commit, never push to `origin`.
- Bench and capture runs on the M2 only when the Mac is otherwise idle; no
  builds or zips while the owner runs a benchmark.
- Visible art discontinuities are fixed in the art where possible.

W3/W4 status (2026-12-05, late night):

- **W4.2 fidelity per theater**: HD and no-HD parity digests identical on
  a skirmish map of each new theater (snow `xmp21s2`, urban `xmp29u2`, new
  urban `fight`, desert `dunepatr`, lunar `lunar-test`) and on the RA2
  edition (`mp02t2`, RA2 Mode), 3070-3100 ticks
  (`phase2/work/runs.noindex/match/fid/run_fid.sh`).
- **W3.1 bridges**: survey of every bridge kind per theater, HD against
  retail at 200% (`phase2/work/bridges`, map finder
  `phase2/tools/bridge_survey.py`). Low bridges (concrete and wood) and
  wooden high bridges match retail in every theater; new urban's concrete
  high bridge is clean. Snow's and urban's concrete decks had a dark line
  at every piece, as temperate had: `fix_bridge_seams.py` run on the 2x
  and 4x `BRIDGE.sno.png` and `BRIDGE.urb.png` (originals in
  `phase1/work/bridge-orig`); joints gone at 2x/200% and 4x/178%
  (`docs/phase2-bridges/bridges.jpg`). Snow heads (2026-12-06): snow covers
  the deck's lines, but the heads kept a pale centre line that stopped
  short at the joint, and their asphalt was a step off the deck's.
  `fix_bridge_heads.py --covered-deck` (with `--near X,Y,R` for maps with
  several bridges) finds the centre line on the heads, fades it out
  toward the deck and matches colour and joints; run on `xmp18s3`'s X
  (98,96) and Y (82,115) bridges, 46 snow head tiles repainted (originals
  in `phase1/work/bridgehead-orig`), before/after/retail in
  `docs/phase2-bridges/snow-heads.jpg`. Follow-up the same day (owner:
  the white dashes and the pale block too): the pale block at the far
  railing (X west, Y east) is a pillar top of the HD head art drawn over
  the railing, and those heads' railings sat 1-5 pixels off the deck's;
  the head's railing band is moved onto the deck's and the block takes
  the deck's railing and the head's snow, so the railing runs straight on
  (`docs/phase2-bridges/snow-railing.jpg`). The dashes were then claimed
  redrawn, but a fade weight dropped the redraw (owner: still off at the
  joint). Measured again (cross-axis brightness profiles slid over each
  other, which snow does not fool, retail 0.0 everywhere), the snow deck
  itself was the larger fault: its white dash lines drift up to 4 px
  within a piece and step back at the next, a saw tooth along the whole
  deck, as the yellow lines did on temperate before
  `fix_bridge_seams.py`, which fitted only yellow lines.
  `fix_bridge_seams.py --white-dashes` now also fits the two dash lines
  (a lane apart, framing the centre line) and straightens them; run on
  the 2x and 4x `BRIDGE.sno.png` (without the flag the output is byte
  for byte the installed one, so temperate and urban are unchanged).
  The heads' dashes are no longer redrawn: each head's own are bent
  across the axis onto a line from where the road on the land has them
  to where the deck has them just past the joint (the deck's end piece
  lies over the heads near the joint, so the joint is where the head
  stops showing). Head against deck over the last 40 px before every
  visible joint: before up to 4.4 px off, now within 0.4
  (`docs/phase2-bridges/snow-deck.jpg`, `snow-heads.jpg`). 48 snow head
  tiles in all (46 changed by this pass; the previous ones in
  `phase1/work/snow-dashes-prev-20261206`). Then the two spots left
  (`docs/phase2-bridges/snow-spots.jpg`): the flat pale far sidewalk by
  Y east's pillar top came from matching the snowy sidewalk band to the
  deck's mean (gain about 0.88); on snow only the joints are matched
  now. The pale blocks over the near railing (Y west, X east) are near
  pillar tops: each head's near railing is moved across onto the deck's
  (Y west 2.9 px off before, 0.0 now, retail 0.1) and the column takes
  the deck a whole cell further on, with the head's land side where the
  deck there is water. 36 tiles changed; the previous ones in
  `phase1/work/snow-spots-prev-20261206`. Then the near railing where a
  head shows it (Y west, X east; on Y east and X west the deck's end
  piece hides it): the HD heads drew it as two thin pale bars, Y west
  with its middle post missing. It now takes the deck's rail and posts,
  from as far along the deck as puts a post midway between the deck's
  last post and the head's end post, which is where retail has it (posts
  at 483 and 1629 along, retail 485 and 1628;
  `docs/phase2-bridges/snow-near-railing.jpg`). 6 tiles changed; the
  previous ones in `phase1/work/snow-railing-prev-20261206`. Left: a
  faint lighter square under Y west's near railing at the joint (retail
  is lighter there too).
- **W3.2 seam audit** (2026-12-06, first pass): `phase2/tools/seam_audit.py`
  measures every edge between two terrain cells of one level in a view
  captured with and without the HD mod (200%, 2x art, map revealed;
  `phase2/work/bridges/survey.sh`). It finds the cell grid by drawing the
  retail tiles around the camera cell and correlating them with the retail
  capture, leaves out pixels another tile draws over and pixels that do
  not look like the cell's tile in retail (units, buildings, trees), and
  cells with an overlay or next to one (HD ore is drawn larger). Per edge:
  the colour step across it and a thin line on it, HD minus retail (retail
  steps too where textures change). Ten views, two per theater
  (`xhills`, `xmp06t2`, `xmp13s4`, `xcarville`, `xbarrel`, `xoceansid`,
  `fight` twice, `deathvalleygirlmw` twice; views picked for the most
  tile sets away from start positions; results in `phase2/work/seams`),
  4112 edges: the median edge adds nothing (step +0.1, line +0.2, 90th
  percentile +3.7/+3.8), but a few tiles and joints do
  (`docs/phase2-seams/audit-first.jpg`):
  - new urban `clerx01.ubn` is drawn flat pale grey where retail has
    textured pavement: every such cell shows as a pale diamond (step
    +20 to +30 at each of its edges);
  - urban and desert cliff tiles show their diamonds in the sand at the
    cliff's foot (ripples and brightness change at the tile edge, often a
    thin line: urban `Cliff15` step +12/line +15, desert `Cliff01`-`07`,
    `Cliff35`/`36` step or line +5 to +12);
  - temperate paved road tiles (`Proad01`/`02`) carry a dark line along
    their outer edge where they meet sand, grass or pavement (line +23);
  - new urban pave shore: a line along it and pale pavement tiles beside it
    (line +16);
  - snow cliff tiles a step lighter than rough LAT beside them (+5, mild).
  Not seams: parking lots (urban and new urban `Rough06`) step because the
  HD markings are much brighter than retail's. Lunar has no shipped
  skirmish map and was not audited.

  Fixes in the art (2026-12-06, `phase2/tools/fix_terrain_seams.py`, run in
  order by `phase2/tools/seam_fixes.sh`; the pictures they replace are kept
  in `phase1/work/seam-fix-orig/terrain`, and every run first puts those
  back, so the script can be run again; 370 pictures installed, the previous
  ones in `phase1/work/seam-fix-prev-20261206/terrain`):
  - variants: new urban `Clerx01`/`Clerx01a` and urban `clear01` (whose base
    picture was pale grey with a dark wedge) take a sibling's picture,
    mirrored, its colour moved by the ratio of the retail tiles' means;
  - ground: on desert and urban cliffs (`Cliff01`-`40`, `Cliff33a`/`34a`)
    the sand that retail paints with the plain tile's colours takes the
    plain tile's HD texture at the same place in the diamond, keeping the
    tile's own shade away from the edges; snow cliffs keep their texture
    and only have the snow's light moved toward plain snow near the edges
    (a new texture smoothed the snow in the rock);
  - kerb: temperate paved roads (`Proad01`-`21` with the `a`-`c` variants of
    `01`/`02`, `proadc`, `p_end`): edge pixels in front of a light kerb,
    darker than it, where retail is light too, take the kerb's colour;
  - band: on the new urban pave shore pieces the audit and an edge scan
    flagged, the lightness of a 6 px band along the pavement edge follows
    retail's ring by ring, keeping the texture.
  Measured again on fresh captures with the fixed art, same ten views
  (`phase2/work/seams3`; `docs/phase2-seams/fixes-first.jpg`): `Clerx01`
  edges step +15 to +3 (line +7 to +2); urban cliffs +18 to +9, urban
  `clear01` +10 to +2; desert cliffs +5.6 to +4.4; paved road kerb edges
  line +28 to +6..+10 at every cell (the first capture of the fix showed
  only every fourth cell changed: the game picks the letter variants at
  random, which the first run had left out); pave shore line +16 to about
  0; snow cliffs +3.5 to +2.6. No view got worse.

  Second pass (2026-12-06; 276 pictures installed again, the previous ones
  in `phase1/work/seam-fix-prev-20261206b/terrain`;
  `docs/phase2-seams/fixes-second.jpg`). The owner still saw a line at the
  desert cliff foot: the HD cliff tiles have a dark rim 2-3 px along the
  diamond's edge that retail paints in other colours, so the ground fix had
  left it; it now takes the 4 px rim next to the ground too (desert, urban
  and snow cliffs). And urban stone walls (`Cliff15` and others) have a dark
  column at the face's end, a dark post at every cell where two pieces
  meet: the new `wall` fix lifts end columns darker than the face inside
  them, unless retail draws that column dark too (timber frames' beams);
  it runs after the ground fix, on the pictures as that left them. Measured
  on fresh captures (`phase2/work/seams4`, `seams5`): desert cliffs +4.4 to
  +3.9 (line +3.6 to +2.4; the cliff-foot rim line gone), urban cliffs +8.6
  to +5.5 (line +8.8 to +2.4; the `Cliff15` joints step +20 to +8, line +11
  to +1.5), snow unchanged. The other big cliff-to-cliff steps the audit
  lists (desert `Cliff02`|`06` +27, temperate `Cliff25` +23) show no line in
  the captures: the HD rock is redrawn with more contrast than retail's, so
  the mean colours on the two sides differ more; left as they are. The
  "light line inside `Proad03`" listed after the first pass was a misread:
  its line is negative (retail draws a solid white lane line on that cell
  edge, at the top of the view, where HD's intersection draws dashed ones),
  so it is a redraw, not a seam. Left: the kerb in HD a little darker than
  retail's overall, and a faint dark edge (about 10 levels, 2 px) where
  plain sand meets the top of some desert cliffs.
- **W4.1 sim-scale deviations** (2026-12-06): measured with upstream's
  `sim-bench` switches, no code change (`phase2/tools/w41_deviation_ab.sh`,
  summary `phase2/tools/w41_summary.py`, runs in `phase2/work/w41`).
  Skirmish, every computer on Original AI, 36000 ticks (40 game minutes),
  seeds 1-20, seven maps (two players: `xmp06t2`, `xmp21s2`, `xmp29u2`,
  `dunepatr`; four: `xmp01t4`, `xmp28u4`, `xmp04t8`, which admits four
  computers), five settings: `base` (as a real match plays), `paths`
  (`--serial-paths`: path search without the congestion cap), `scans`
  (`--serial-scans`: patrol scans in native order on one frame, every team
  every frame), `stream` (`--shared-stream`: one random stream), `retail`
  (all three). 700 matches. Each setting sends a match down another path
  from its first frames, so settings are compared as samples (per map
  Welch's t; pooled over maps with each value over its map's base median,
  Mann-Whitney, since a few matches have huge outliers). Result: no
  deviation changes what the AI does measurably. Matches decided within 40
  minutes: base 54/140, paths 44, scans 52, stream 50, retail 45 (Fisher p
  0.26-0.90); units and buildings lost, built and spent within a few
  percent of base, p 0.2-1.0, except `paths` units lost (median -7%, p
  0.03, one of 16 tests; `retail` -4%, p 0.19). Frame cost against base:
  paths +5%, stream +2%, scans -9%, retail -6% (staggered and parallel
  patrol scans cost more than retail's order on matches this size, 0.15-0.4
  ms a frame). Per the owner's rule (a retail switch only where the
  difference shows in play), no switch is added; the hooks would be
  `transitions.rs` (`batch_path_searches`, `batch_target_scans`,
  `separate_turn_streams`) and `persistence/mod.rs`. Found on the way: in
  13 of the 300 four-player matches, in every setting (more than 1500
  live objects at the end: base 1, paths 2, scans 1, stream 3, retail 6),
  objects pile up at about one a frame from some point in the match, to
  2000-20000 live objects at the end (e.g. `base/xmp28u4-18`: from tick
  21300, 8134 at the end, Computer3 credited with 8002 units lost against
  42 built). Diagnosed (2026-12-07, `phase2/work/w41/runaway.md`): a
  Yuri computer's Genetic Mutator kills infantry over an occupied cell;
  the `GENDEATH` anim's `BRUTE` is refused there, stays in limbo, and the
  anim retries with a new one every frame (`anim_make_infantry` in
  `src/sim/anim_class/ai.rs`). That is gamemd's own leak, kept on purpose
  (NPExt fixes it: VERA's NPatch setting On frees the refused object), so
  not a VERA20K fault and nothing for the fork to change.
- **W4.3 bench prep** (2026-12-07): the phase-1 scenes on one map of each
  other theater, built by `phase2/tools/make_theater_scene.py` (it pads a
  map to the eight starts the bench needs with land picks far from every
  start and 36 cells clear of the centre, read off the map's preview, and
  takes the centre, which is also the camera pan, as the mean of the map's
  own starts; regenerating Long March this way matches `p1_dense` and
  `p1_inflow` byte for byte). Maps in `phase2/work/w43/maps`
  (`w43_<theater>_<dense|inflow>.map`), overlays in `phase2/work/w43/overlay`:
  snow `xroulette` (121,123), urban `xpowdrkeg` (121,116), desert
  `sedonapass` (110,116, two starts added), new urban `rushhr` (106,100,
  four added), lunar `lunar-test` (56,56). Dense check runs to frame 7700
  fight in every theater; lunar's map is small, so the human loses at
  frame 4301 (kept, noted). `analyze.mjs` now keeps only a match's own
  ticks from `trace_tick_ms` (a match decided early spins on near-empty
  ticks after its end, which put phase-1 dense at 1463% throughput and
  0.09 ms a tick; now 99.75% and 1.32 ms). Package `~/RA2HD-Phase2-Bench`
  (zip on the Desktop, 9.0 GB): scripts in `phase2/bench`, `SCENES=theaters`
  (`-Only theaters` on Windows) runs the five inflow scenes, VERA only; the
  mod's 4x art is packed into two archives (`4x/expandmd90.mix`,
  `4x/expandmd91.mix`) as one MIX tops out at 4 GB. The 3b985f4fb inflow
  A/B is not run (the owner dropped it: upstream will change anyway).
  Waiting on the owner's M2 and Legion runs.
- **Health bars and the faint art leftovers** (2026-12-07, owner after the
  phase-2 report). Unit health bars: VERA and RA2 HD both draw retail's
  PIPBRD/PIPS pictures scaled with the world, so their size against the
  unit is retail's (at 200% the bar is about 63 px wide in both, a
  Grizzly about 95 px; captures in `phase2/work/hp`); left as they are.
  Building health bars: the mod's `pips.png`
  (`phase2/tools/make_hd_pips.py`) redraws the building pips as RA2 HD's
  Electron app does in HD mode (`createHdBuildingHealthBar`): each pip a
  small cube on a box one pip wide and two pixels taller, faces coloured
  from the retail frame's pixels, the empty pip outlined, drawn at 4x
  through upstream's interface pictures; other frames keep retail's
  pixels. RA2's PIPS.SHP differs (19 frames, 10x15 against YR's 21,
  16x16), so the mod also ships `pips.ra2.png` and RA2 Mode looks for
  `NAME.ra2.png` first (fork topic 24, `render/interface_picture.rs`).
  Leftovers: the owner keeps the snow Y-bridge light patch and the
  slightly dark temperate kerb; the desert cliffs' dark rim is fixed in
  the art (`fix_terrain_seams.py rim`, after the ground fix in
  `seam_fixes.sh`): RA2 HD drew a dark rim about 3 px wide along the base
  diamond's edge where the cliff meets plain sand (about 40 levels darker
  on `cliff02`); each ring is lifted toward retail's rim-to-sand contrast
  but never above the HD sand inside it (lifting it as far as retail's
  showed a light line), the same amount on all three channels. 102
  sub-tiles of the 42 desert cliff members changed (2x only; previous
  pictures in `phase1/work/seam-fix-prev-20261207`). Fresh captures
  (`seam-shots7`, audits `phase2/work/seams7`): cliff-sand line des-a max
  10.8 -> 5.8, des-b 13.0 -> 5.3; the three `cliff02` spots 11-13 ->
  3.2-5.3 with steps at retail's.
- **Package rebuilt, Windows playable build** (2026-12-07, owner: repack
  with the health bars and the rim fix, and a playable Windows build). The
  bench package's mod is the source mod again (2x archive 4011 pictures
  with both pips pictures, the 102 rim-fixed terrain pictures; the 4x
  archives were unchanged and kept); `mac/vera20k` and
  `windows/vera20k-src` carry the uncommitted `interface_picture.rs`
  change; `RA2HD.app` rebuilt. W5 on Windows: `windows/playable.ps1`
  (source `phase2/bench/windows`) assembles `RA2HD-Play` beside the
  package: `RA2HD.exe` (builds it first if needed), `Mods\RA2HD` as a
  junction to the package mod, and on the first run only `config.toml`
  (`common\yr`, `mod = "RA2HD"`, settings beside it) and `VERA.INI` (the
  macOS app's first settings plus `Ares=Off`), and a desktop shortcut. No
  fork code: the folder is a plain VERA20K start, so the main menu keeps
  its edition switch (the macOS app's picker is macOS-only). Found while
  self-testing: Red Alert 2 mode mounts a mod's numbered archives as
  `expandNN.mix`, not `expandmdNN.mix`, so with the packed package mod RA2
  mode had no 2x HD art (the macOS app's loose mod was never affected, the
  bench runs YR only). `playable.ps1` hard-links `expand90.mix` to
  `expandmd90.mix` in the mod (checked on the Mac: RA2 mode then mounts it
  and draws `pips.ra2.png`). Not run on Windows yet.
- **Health bars under wheel zoom and while scrolling (2026-12-07, owner's
  Windows bench look).** Two faults, both in the bench's view (Options zoom
  100, wheel zoom 178%/240%): unit health bars stayed at whole steps of
  their pixels (1x at 178%, 2x at 240%) and looked small beside the units;
  building bars shook against their roofs while the view scrolled. The
  second also affects play at wheel zoom 100%: the edge pass shifted the
  battlefield by the camera's sub-world-pixel remainder before the Extras
  sweep, so strips, brackets and pips stepped by whole world pixels against
  their objects. Fix (`841d7c8f1`): with HD art on and the wheel zoomed in,
  unit strips take the world's size and all strips stay in the world pass
  (`ui_overlays::world_scaled_health`); the shift now runs after the Extras
  sweep (smoothing stays before it), with its parameters encoded in the
  command stream. Measured on M2 4K captures (`phase2/tools/capture_health_scroll.sh`,
  `phase2/work/runs.noindex/health-scroll`, desert AI base, 8 frames at the
  fastest pan): bar against building 2.2 x 1.8 px before, at most 0.6 x 0.3
  px after (refinery, power plant); unit strip 70 -> 83 px wide at 240%.
  Windows patch `~/Desktop/RA2HD-HealthBarFix.zip`; RA2HD.app and the Mac
  bench binary rebuilt. Tests: 45 pass; 5 fail on HEAD as well (physical
  input hashes of the bench's game folder).

- **Play tests on Windows and the Mac** (2026-12-08, six rounds; the
  owner's lists, screenshots and screen recordings; each round committed,
  then `RA2HD.app`, the bench package and its zip rebuilt).
  1. Windows list of eight (`a6600148a`, `76589b57f`, `538297acd`,
     `48671c3cf`): snow art in a box on the packed mod (a packed mod's
     theater pictures now give their own canvas); building guns' owner
     colour flat (`convert_voxels.py` turret packs had no shade plane:
     now stepped from brightness, `--guns-only`); small pictures decoded
     whole and the first HD frame waited for (buildup flicker, soft first
     frame); the menus draw every local map's HD picture while they show,
     about one every 5 s; `RA2HD.exe` on Windows runs as the RA2HD app
     (edition picker and splash).
  2. Second round (`0ecd54184`, `8331b6f11`): the opening waits for HD
     pictures and looks HD voxels up on the hook; the load page's box
     scales; Replays has a Delete button. Art (mod, not git): the power
     plants' animations had a whole-frame saw tooth of 0.25 px and still
     parts re-rendered per frame (`fix_anim_wobble.py --retail`); stray
     specks in the psychic sensor's and tower's animation shadows
     (`clean_anim_shadow.py`); both checked in still-camera captures.
  3. Third round (in `8331b6f11`): the in-game Save dialog's text showed
     through the "saved" box (the box cut texts in shell pixels while the
     match's texts are rastered at the window's zoom); the barracks
     buildup shimmered: no part moves, but RA2 HD re-shaded the finished
     parts every stage (`phase2/tools/steady_buildup.py` holds pixels
     retail draws the same in two stages; `G?PILEMK`, 2x and 4x).
  4. Fourth round (`d492a3d1b`): the F0 menu loading box scales; on
     Windows and a busy Mac the match opened with the whole map's ground
     at 1x for about 0.3 s (the terrain twins read their art over the
     first frames: they now wait for it, up to 5 s, fork topic 27); the
     barracks halls still changed height (RA2 HD built the left hall's
     roof 7-8 px low in stages 5-8): `steady_buildup.py --whole` also takes
     the next stage where HD leaves a part empty that retail draws.
  5. Fifth round (`0c2293bf4`): the ground wait lengthened the black screen
     before the match; the twins now start reading when their atlas is
     built and are made, and waited for, at the loading screen's end
     (about 0.6 s on an idle M2), so the match opens at once with HD
     ground.
  6. Sixth round (`4cbd6a586`): on the Mac a second game icon flashed in
     the Dock every few seconds: each map-picture run, a process of its
     own, was checked in by AppKit as the bundle's regular app before
     winit applied its Prohibited policy. On macOS that run now draws with
     no window and no event loop (the Android helper's path), the picture
     pixel for pixel the same (fork topic 28); the owner confirmed in the
     app that the icon no longer flashes. The client layer guard pins
     `build_instances.rs`' extra name from the health bar fix.
- **W4.3 performance closed** (2026-12-08): the Legion's runs (2026-12-07,
  standard and theater scenes) and a full M2 run (2026-12-08, `48671c3cf`;
  original art 57.5/53.6/33.8 average FPS, HD 96.6/87.2/58.0) were judged
  sufficient by the owner; benchmarks run from now on only on request.
  Records in `phase2/work/perf-records`.
- **W4.1 closed** (owner, 2026-12-08): VERA20K's four sim-scale deviations
  stay as upstream has them, with no switch, since none changes the AI
  measurably.

## Phase 2 result

Accepted by the owner on 2026-12-08:

1. **Complete skirmish**: launch, edition picker, skirmish setup, play,
   score, play again, on the macOS app and the Windows `RA2HD.exe`
   (picker and splash checked on Windows).
2. **Art**: every theater signed off (2026-12-05); the snow bridge's
   railings checked in game on `xmp18s3` (2026-12-08); the barracks
   buildup accepted as it is.
3. **Fidelity**: HD and no-HD digests identical on a map of each theater
   and on the RA2 edition (W4.2).
4. **Performance**: sufficient on both machines (W4.3).
5. **Behaviour**: upstream's sim-scale deviations kept (W4.1).

Left as they are by the owner's choice: the snow Y-bridge's light patch,
the slightly dark temperate kerb, the faint lighter square under Y west's
near railing, desert terrain pictures RA2 HD never drew (retail), the four
cameos without an HD picture (lettered over retail). Code at `4cbd6a586`
on `ra2hd/phase1`, not pushed. Campaigns follow in phase 3
(`docs/phase3-plan.md`).
