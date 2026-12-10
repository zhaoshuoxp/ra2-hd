# Phase 2, W1.3 item 3.8: UI art that stays retail

Owner rule (2026-12-04): art RA2 HD never authored stays retail and is
listed here. Made with `phase2/tools/convert_ui.py` (2026-12-05); the
pictures show every piece at its 1x size (large ones shrunk to 400 px),
labelled with that size.

## What is HD now

| Area | HD | Source |
|---|---|---|
| Sidebar (both sides, Yuri's radar base) | 302 pieces | `convert_ui.py sidebar`, upstream's HD sidebar hook |
| Menus and dialogs: menu buttons (17 states), check boxes, arrows, flags, WOL icons, the Allied and Yuri dialog pictures, the save list's map | 39 pieces | `convert_ui.py shell`, fork topic 17 |
| Loading art: the nine countries' unit pictures, Yuri's background | 10 pictures | `convert_ui.py loading`, fork topic 17 |
| Score page backgrounds (16:9) | 4 pictures | `convert_ui.py score`, the mod's `widescreen/` |
| Cursor | all frames | `convert_ui.py cursor` (RA2 HD's tracer) |
| Result banner | victory, defeat | `convert_ui.py result`, fork topic 18 |

## What stays retail

[`sidebar-retail.png`](sidebar-retail.png), 65 pieces:

- the command bar's two 856x32 bases and its 52x32 tabs;
- the radar's 121x96 logo frames (Yuri, Allied, Soviet), shown while the
  radar is closed or opening;
- 4 cameos (60x48) RA2 HD has no picture for: the MiG, a top-down
  helicopter and two placeholders (2026-12-05: 23 more were matched by eye,
  `CAMEO_BY_EYE` in `convert_ui.py`; the picture below predates that and
  still shows 27). They keep the retail picture with its own name covered
  and the name lettered live; and five 64x48 pictures;
- the 45x21 and 45x19 player-list flags (RA2 HD's flags are 47x23) and a
  few 20x15, 16x2 and 12x2 markers.

[`menus-retail.png`](menus-retail.png), 209 pieces:

- the main menu's own art: the 168x177 and 168x199 side panels, the
  156x84 buttons, the animated 92x53 warning light (91 frames), the
  440x36 title strips;
- the side emblems on dialogs (452x326, 451x326) and the 260x136 emblem
  cards;
- the save list's other pictures (632x568 except the plain map, the three
  472x448 map variants);
- the menus' text boxes, list frames and bars (the long thin pieces),
  the 126x25 strip buttons (RA2 HD's `mnbttn` art matched only one of
  their three states, so all three stay retail to look alike).

Nothing here blocks play: these draw as before, smoothed by the HD menus.
