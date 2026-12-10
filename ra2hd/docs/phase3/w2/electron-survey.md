# Electron campaign screens: facts for W2 (survey 2026-12-09)

Paths under /Users/Aone/RA2remaster/ra2-hd. Campaign area = left 632x568 of the 800x600 page (sidebar at x=632).
Font: Fira Sans Condensed 500 (public/res/fonts/fonts.css).

## Difficulty slider (src/gui/campaign/CampaignSelection.tsx:92-112, CampaignInterfaceHd.ts:91-98)
- range 0..2 step 1, default normal. Track height 24: left cap, right cap, middle tile repeated (8x24 tiles).
- HD track tile: fill #160000, 1px stroke #e00000 at y=0.5 and y=23.5; left cap adds x=0.5 line, right cap x=7.5.
- HD grip 14x24: rect x=.5 y=.5 w=13 h=23 stroke #ff2626; fill horizontal gradient #200000 -> #ff0000 (0.5) -> #200000;
  grooves M4 2v20 and M10 2v20 stroke #690000.
- Retail art: trakgrip.pcx, trofl.pcx, trofr.pcx, trofm.pcx.
- Geometry (page): label GUI:Difficulty left 180 top 468; GUI:Harder right edge x=460 top 468 (15px #ffff54);
  slider left 180 top 499 w 280 h 24; value text left 180 top 522 w 280 centred 13px. Grip x = 180/313/446.
- Same for RA2 and YR.

## Mission browser (src/gui/campaign/CampaignMissionList.tsx, CampaignScreen.ts:116-213)
- Opened by sidebar button HD:CampaignSelectMission on the selection page. Sidebar while browsing:
  HD:CampaignStartMission, GUI:Load, GUI:Back.
- Panel x 24-608, y 24-550, bg #080604df, border 1px #862b24, padding 18, gap 12.
  Header h2 22px + faction select. Two columns ~217 / 313 px, gap 18.
- Buttons: colour #ffff54, bg #170b09e8, border #862b24, padding 9x12; selected border #ffb137; 15px.
- List row: `NN · Name:All01` + 12px second line HD:CampaignMissionComplete (at selected difficulty) / Available.
- Right: preview (aspect 800/520, contain, black), h3 18px title, briefing Brief:SovNN[md] pre-line lh 1.45 #efdbb0.
- Bottom: GUI:Difficulty + 3 buttons TXT_EASY/NORMAL/HARD, selected #ffb137, " ✓" if completed at that difficulty.
- Preview: mission's loading picture (ls800s01.shp+ldscrns.pal RA2; ls800a01.shp+ls800a01.pal YR).
- Lists: RA2 mapsel.ini ALL01-12, SOV01-12, TRN01-02; YR mapselmd.ini all01umd..all07smd, sov01umd..sov07tmd. Nothing locked.
- Completion: per edition/faction/mission/difficulty, written only on a trusted victory (no trainer use).
- Launch plays [Basic] Intro and Brief movies first.

## YR loading briefing wrap (CampaignBriefingLayout.ts:1-16, CampaignLoadingScreenApi.tsx:27-65)
- Briefing box at page (20,60), YR font 14px lh 1.35 (18.9px), shadow 1px 1px #000, colour [Colors] SovietLoad/AlliedLoad.
- Box width 319. Excluded region (page coords) polygon (339,60) (339,94) (L-8,U+40) (L-8,D+40) (339,380), +6px margin;
  below y 380 full 319 width.
- (L,U,D) per mission: all01 244,142,179; all02 246,141,178; all03 232,103,140; all04 245,141,178; all05 235,271,308;
  all06 241,100,137; all07 244,303,340; sov01 244,141,178; sov02 246,96,133; sov03 239,100,137; sov04 243,140,177;
  sov05 243,303,340; sov06 239,99,136; sov07 241,109,146.
  (source .local/campaign/yr/<m>/interface-hd.json loading.layout.projection)
- Without HD: YR width max(80, 225-20)=205 (155 for sov06lmd), no wrap. RA2 width 760, no wrap.

## Score (CampaignResult.tsx:31-119, ScoreScreen.ts:76-197)
- Panel 472x448 at (80,60) frames [5..0] in 400 ms; emblem 44 frames at (104,196) 15 fps; title types 32 ms/char,
  220 ms pause, message, 220 ms, 1200 ms linear tally (kills, par, your time). Click/Space/Enter skips.
- Text 16px lh 20 #ffff54: title (124,67) w385; message (124,91); HeadsTaken (124,172) value (296,172);
  ParTime / YourTime labels x 169 / 344 top 442 w114 centred, values top 460. Par from map [Ranking] ParTimeEasy/Medium/Hard.
