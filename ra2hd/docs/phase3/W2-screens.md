# W2 campaign screens: first pass (2026-12-08)

The first mission (TRN01T) brings the campaign page and the loading page.
Both are art-only: VERA's shell already swaps a retail piece for
`hd_art/pack/shell/<frame hash>.png` (fork topic 17), so no VERA code
changed for W2. The art is in the mod folder
(`phase1/mod/RA2HD/hd_art/pack/shell`, 49 -> 118 files, 203 MB), not in
git; the tools that make it are in `phase3/tools`.

## What is in the pack

- **Loading pages, all 40 missions** (26 RA2, 14 YR): the Electron
  per-mission SVG foreground over its world backdrop, registered as
  `paintCampaignBackdrop` does (source width 1760, centred longitude
  cycle, grid lines). 4x pages, except SOV01T, whose Electron source has
  2x only. Each replaces the mission's 800x520 retail page by its hash.
- **Loading title strip and progress bar** (800x40 each) and the
  progress fill (456x25), from the Electron housing chrome; RA2 and YR
  share them.
- **Campaign page**: the HD selection foreground (from the Electron
  `interface-selection-2x.png`) and the three emblems. The retail emblem
  frames carry their own background, so the idle frame is the HD crop and
  frames 1-7 add the Electron vector arrows (travel (frame-1)*10 px).
  Frame order: `phase3/work/w2/emblem-frames.json`.

- **Campaign page in a wide window** (Experimental > wide main menu,
  `[VERA] WideMainMenu=yes`): VERA draws the mod's
  `widescreen/MenuBackground-Campaign_ra2.png` in place of the page's
  background, as tall as it and centred on it. The picture (2528x1136,
  2x) is the Electron topography sheet dimmed to the page's level with
  the HD page background faded in at its middle, as the Electron app
  paints its selection backdrop; made by `compose_campaign_wide.py`.
  RA2 mode only: the YR page has no HD art (Electron has none either)
  and keeps VERA's blurred fill. Without the wide menu the page stays
  4:3 with black bars, as every VERA menu page does.

`phase3/work/w2/pack-report.txt` lists every hash and its source.

## Tools (phase3/tools)

1. `render_loading_pages.mjs`: the loading SVGs to PNG, 2x and 4x
   (Playwright with the system Chrome).
2. `compose_loading_pages.py`: world + grid + foreground per mission.
3. `render_loading_chrome.mjs`: title strip and bar PNGs.
4. `pack_loading_pages.py <dumps> <composed> <chrome> <shell dir>`: maps
   the dumped retail pieces (`VERA20K_HD_DUMP_SHELL`) to the pages and
   writes the pack.
5. `render_campaign_emblems.mjs`: the emblem frames.
6. `compose_campaign_wide.py <topography> <page 2x> <out>`: the wide
   campaign picture.
7. `compose_score_wide.py <backdrop.png> <out.png> [width]`: the wide
   score pictures (`MenuBackground-CampaignScoreAllied.png` and
   `...Soviet.png`, in `work/w2/wide/` and installed in
   `phase1/mod/RA2HD/widescreen/`), from the Electron score backdrops:
   the middle stays 1:1 without its silver frame and the outer rays run
   on to the window's edge.

Re-run order: 1, 2, 3, dump each mission's loading page once, 4, 5, 6, 7.

## Checked

`--shell-capture` frames, retail vs HD, in `captures/w2-screens/`
(`w2-before-after.png`): ALL01T (RA2) and ALL01UMD (YR) loading at
800x600, the RA2 campaign page at 1920x1080. Text, objectives, portraits
and the bar position are unchanged; only the art is sharper.

Wide window: `captures/w2-screens/campaign-wide-ra2-hd.png` (1920x1080,
`--wide-main-menu`). A faint edge of the middle box still shows on the
map; the emblems' pictures are opaque, so the middle cannot fade wider.

## W2.1-W2.3 done 2026-12-09

- HD difficulty slider (topic 32, `3fb791e07`):
  `captures/w2-screens/slider-retail-vs-hd.png`.
- YR briefing around the projection (topic 33, `8acf296b8`):
  `captures/w2-screens/yr-briefing-wrap-retail-vs-hd.png`.
- Mission browser (topic 34, `ae4ec572d`): Select Mission on the campaign
  page, one row per mission with its briefing and a check mark per
  difficulty won (`[VERA] RA2HDCompleted=`, wins with the trainer
  unchanged only): `captures/w2-screens/mission-browser-ra2-zh.png`. The
  Electron app's preview picture is not drawn (the briefing fills that
  place). The click route (button, list, Back, Play Mission) was checked
  only in captures through its test switch; the owner's first play is its
  first real click test.
- Score page: VERA's retail score page already has the tally reveal, the
  par time and the emblem animation the Electron app copies; the wide
  pictures show on a wide page. Left: the 4:3 page keeps retail SCRBK.
- The architecture guards were not run with topics 32-34; their pins came
  with `19e0b51cf`.

## Was not done (before 2026-12-09)

- The difficulty slider is still retail (the Electron one is a red
  vector track and grip).
- YR briefing text sits over the projection, as in retail; the Electron
  app wraps it around the projection.
- The mission browser (list, preview, per-difficulty completion): the
  trainer switch's single-mission list covers replay for now.
- Score page: the wide pictures show on a wide page
  (`captures/w2-screens/campaign-score-wide-allied.png`); the 4:3 page
  keeps retail SCRBK. The fork's `campaign-score-0x103-steady`
  checkpoint fails with `--mod RA2HD` even without these pictures (it
  was written for the plain game), so it is not a check of them.
- The wide pages need the Experimental "wide main menu" switch; without
  it every menu, the campaign page included, stays 4:3 as in retail.
- Only shell captures were checked; the full game window was not seen.

## Owner round 2026-12-09 evening

- New Campaign keeps the emblems in every case (the topic-30 trainer list
  on New Campaign is gone); the mission list stays the Select Mission
  button (`e0cfbd1be`, topics 30 and 34), now laid out as the Electron
  browser: side tabs (gold rim on the shown side), the side's missions
  left with the difficulty under them, the picture
  (`hd_art/pack/missions/<map>.png`, 640x416 from `loading-composed`,
  `tools/make_mission_thumbs.py`), name and briefing right; it opens on
  the first mission not won. Captures: `captures/w2-screens/`
  `mission-browser-yr-en.png`, `mission-browser-yr-zh.png`,
  `mission-browser-yr-zh-sov03.png` (row switch), `mission-browser-ra2-zh.png`
  (three tabs), `campaign-emblems-yr-zh.png` (New Campaign). The tab
  clicks were not clicked in a capture; the owner's play is their test.
- Wide mission loading pages (`53cbe76af`, topic 36): 40 bands
  `hd_art/pack/shell/<hash>.wide.png` from `compose_loading_pages.py
  --wide`; `captures/w2-screens/loading-wide-*.png`.
- HD result banner on campaign missions (`b8081bd01`, topic 18):
  `captures/w2-screens/mission-banner-zh-CN.png`.
- W6: a mid-mission save and its load (trainer steps `1000:Save,1001:Load`
  in the ALL01T win route) played on to the win, noted the mission won
  and started ALL02S with its initial save
  (`runs.noindex/mission-ALL01T-normal-20261209-172830`). The game's own
  Save and Load pages call the same commands.

## 4:3 score backdrops (2026-12-10)

- The campaign score page needs nothing: the Electron app's campaign
  backdrops (`campaign-backdrop-{allied,soviet}-score-original-*.png`) are
  the retail ASCRBKMD/SSCRBKMD pixel for pixel (mean difference 0), so its
  4:3 page is retail too, as VERA's is.
- The skirmish score page on a 4:3 page drew the retail MP?SCRNL (632x568,
  a 10 px frame), where the Electron app draws `score-<side>-hd.png` with
  CSS `cover` (VERA's wide page already does, from `widescreen/`).
  `phase3/tools/compose_score_43.py` lays the widescreen picture inside the
  retail frame at 2x, `cover`-cut about a focus (Allied 0.64, Soviet and
  Yuri 0 = their left, where the figure is), and makes the dimmed copy
  (about a third as bright) from the retail copies' ratio. Eight pieces in
  `hd_art/pack/shell/`, by retail hash: Allied 51fe1fa1af82ff59 /
  fbb62fe708c1e33d (both editions), YR Soviet 3f0fb49ad5a7e669 /
  aeed842be475727d, RA2 Soviet 89592517fd392259 / 4a3b49a7729cc529, Yuri
  195f80bf15b8e8a1 / 53cb5afb2c8437c9. No engine change (topic 17's hook).
  Captures `score-0x108-steady` at 800x600, YR sides 0-2 and RA2 sides
  0-1: `captures/w2-screens/score-43-hd.png` (retail:
  `score-43-retail.png`). The 640-wide page's MP?SCRNS stays retail.

