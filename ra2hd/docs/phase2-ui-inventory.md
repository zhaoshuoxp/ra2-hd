# Phase 2, W1.1: UI inventory

Status: done 2026-12-04 (reading only; nothing was built or run).
Inputs: the VERA20K fork at `vera20k/` (branch `ra2hd/sync-20261204`) and
RA2 HD at `/Users/Aone/RA2remaster/ra2-hd`. Paths below are relative to
those roots unless absolute. It sizes W1.2-W1.5 of `docs/phase2-plan.md`
under the owner's 2026-12-04 decisions: keep VERA's retail 800x600 layouts,
re-skin them with RA2 HD's UI art, and add a display scale.

## 0. Summary

- **VERA already has almost every screen of the skirmish flow, and most
  of RA2 HD's extras.** It has an edition switch (main menu, restarts the
  game), skirmish setup with every retail option and more, Choose Map with
  a preview and search, VERA's own "HD Map Previews", skirmish save, load
  and delete, an autosave, six Options pages, keyboard, sound, the score
  screen, and 13 languages including `zh-CN` and `zh-TW`. Missing in the
  retail style: a launch-time edition choice. Out-of-scope buttons need
  hiding: WW Online, Network and Replays.
- **Shell geometry is already "logical size times display scale".**
  `shell_scale_for_window` (`src/ui/shell/geom.rs:34`) fits the 800x600
  dialog into the GPU surface at any non-integer factor. What stops it
  looking HD:
  1. All shell art is 1x paletted SHP/PCX, stretched.
  2. All text is drawn as hard native pixels on purpose
     (`src/render/text_engine/pixels.rs:1-7`).
  3. The shell is quantized through an RGB565 presenter
     (`src/render/shell_surface_present.rs`).
- **The HUD has a layer drawn at window pixels: sidebar surfaces, column
  text and battlefield text** (`app/presentation/{sidebar_surface,window_ui}.rs`).
  Its scale is tied to the Options Zoom times the Sidebar size
  (100/150/200 %). It is not a continuous display scale. Upstream already
  has an HD sidebar hook: `hd_art/pack/sidebar/<hash>.png` at 4x
  (`src/render/sidebar_smoothing.rs:208`). The fork has not used it yet.
- **RA2 HD's HD UI art** (§2): a 4x pack in `.local/ui-packs/yuri-emblem-ui-v1/`
  (356 PNG) and about 2-3x backgrounds in `public/res/{ui,presentation}`.
  It covers cameos, the sidebar and command bar, radar frames, the build
  clock, menu buttons, list and checkbox parts, flags, loading crops,
  `pudlgbgn`, `mnscrnl` and `bkgdmd(y)`. It has **none** for the shell
  frame pieces, the skirmish backdrop, `powerp`, cursors, `grfxtxt`,
  `progbarm` or full ls800 screens.
- **Languages** (§4): VERA's `zh-CN`/`zh-TW` files cover VERA's own text
  but only 15 game labels, so unit names, retail menus and map names stay
  English. RA2 HD's `retail-*-zh-*.json` supply the whole CSF. VERA's
  pixel CJK font covers GB2312 and **no** Traditional-only hanzi.

## 1. The skirmish flow, screen by screen

Legend: **V** = VERA20K, **H** = RA2 HD. "HD art" means RA2 HD has a
picture for that exact retail slot; sizes are in §2.

### 1.1 Launch, intro, splash

- **V**: `app/frontend/startup_splash.rs` draws the retail GLS splash
  (`GLSL(MD).SHP`, `GLS(MD).PAL`, at least 6 s, fitted like the menus,
  with VERA's legal notice). `app/frontend/fullscreen_movie.rs` plays the
  EA logo and intro (Bink, first launch only, `[VERA] SkipIntro`). Then
  the startup failure card and the update offer (`docs/en/menu-reference.md` §1).
- **H**: `src/gui/component/SplashScreen.tsx` (retail `glsl.png`, text,
  copyright, disclaimer). No boot intro.
- **HD art**: none.
- **Gaps**: hide the update offer and Check for Updates, which point at
  upstream's server. The splash stays retail, as in RA2 HD.

### 1.2 Edition choice (RA2 / YR)

- **V**: a main-menu button `SWITCH_EDITION`
  (`ui/main_menu_shell/layout.rs:165-173`, `VERA:SwitchToYR`/`SwitchToRA2`).
  - It confirms, saves `[VERA] RA2Mode=` and restarts; `-ra2` overrides
    the saved edition for one launch.
  - RA2 Mode is experimental upstream (`docs/en/ra2-mode.md`; its known
    gaps include menus still showing YR art).
- **H**: `src/gui/component/edition/{EditionSelect,LocalizedEditionSelect}.tsx`
  at launch: two covers (`public/res/editions/ra2.jpg` 480x640, `yr.jpg`
  363x550), a language list, disclaimer, copyright. Also "Switch Game" on
  the main menu (`src/gui/screen/mainMenu/main/HomeScreen.ts:79-82`).
- **HD art**: the covers only (no retail slot).
- **Gap**: no launch-time choice. Two ways to add one: a retail-style page
  before the main menu (fork-owned) that restarts like the switch, or a
  launcher argument from the W5 bundle.

### 1.3 Main menu

- **V**: `ui/main_menu_shell/{layout,state,typed_codes}.rs`,
  `app/frontend/main_menu_shell_render.rs` (1480 lines), chrome atlas
  `render/main_menu_shell_chrome.rs:119`.
  - Buttons: Single Player, WW Online, Network, Replays (VERA),
    Movies & Credits, Options, the edition switch, Exit Game.
  - The `ra2ts_l.bik` menu movie plays in the left frame.
  - Wide variant: `[VERA] WideMainMenu=` with `widescreen/*.png`
    (`docs/en/widescreen.md`).
  - The Esc menu has Options, Exit, Full Screen, Stats, Language and
    Window Size.
- **H**: `src/gui/screen/mainMenu/{MainMenuRootScreen,MainMenuController}.ts`,
  `component/MainMenu.ts`, `main/HomeScreen.ts:52-91`.
  - Buttons: Campaign, Skirmish, Load Game, Movies, Options, Switch Game,
    Exit.
  - HD mode adds `component/HdMenuScene.tsx` (radar sweep over
    `menu-radar-*.png`), `OriginalMenuFootage.tsx` and the YR logo.
- **Retail art V draws**: `SDBTNANM.SHP` (17 frames of 156x42,
  `SDBTNANM.PAL`/`SHELL2.PAL`), `SDTP`, `SDBTNBKGD`, `SDBTM`,
  `LWSCRNL`/`LWSCRNS`, `MNSCRNL`/`MNSCRNS` (`SHELL.PAL`),
  `SDWRNANM`/`SDWRNTMP` (`SHELL2.PAL`), `SDMPBTN`, and the list scrollbar
  PCXs.
- **HD art**:
  - `sdbtnanm` → `menu-button-states.png` (2496x840, 4x5 grid).
  - `mnscrnl` → `public/res/ui/save-files-neutral-r3.png` (1323x1189,
    about 2.09x).
  - Arrows and grips → the pack's PCX copies.
  - None for `sdtp`, `sdbtm`, `sdbtnbkgd`, `lwscrnl`, `sdwrn*`, `sdmpbtn`.
  - The HD menu movie (`menu-hd.webm`, 3x) needs a codec VERA lacks
    (Bink only), so it goes to phase 3.
- **Gaps**: hide WW Online, Network and Replays; hide Mods and the
  updater, or lock them to the HD mod. Frame pieces lack HD art (Q2).

### 1.4 Single Player menu

- **V**: `ui/single_player_shell/{layout,state}.rs`: New Campaign, Load
  Saved Game (greyed with no saves), Skirmish, Main Menu. Same chrome as
  1.3.
- **H**: no such page; Campaign, Skirmish and Load Game sit on the main
  menu.
- **Gap**: none. Keep it; New Campaign is phase 3's.

### 1.5 Skirmish setup

- **V**: `ui/skirmish_shell/{page,layout,game_options,statics,state}.rs`
  and `state/*.rs`; rendering in `app/frontend/skirmish_shell_render{.rs,/}`;
  chrome `render/skirmish_shell_chrome.rs`.
  - Rows: 8 shown, up to 120 slots, each with Side, Color, Start and
    Team; computer rows add AI None/Easy/Normal/Hard.
  - Game Speed, Credits and Unit Count sliders.
  - Short Game, MCV Repacks, Crates, Super Weapons and Build Off Ally.
  - The Game Options box: Superweapon Limit, Tech Level, Bases, Fog of
    War, Multi-Engineer, Harvester Truce, No Harvester Auto-Attack,
    Terrain Deformation, cheats.
  - Quick Team Setup and Bulk Seat Actions; a map preview that enlarges
    on click (`app/frontend/preview_zoom.rs`); Start Game and Back.
  - Kept in `[Skirmish]` and `SkirmishSetups.ini`.
- **H**: `src/gui/screen/mainMenu/lobby/{SkirmishScreen.ts,PregameController.ts}`,
  `component/LobbyForm.tsx` and its country, colour, start and team
  selects.
  - Beyond VERA: Destroyable Bridges (VERA has it in rooms only), No Dog
    Engi Kills, and Upload AI Bot (out of scope).
  - Missing in H: a Tech Level control (VERA has one).
- **Retail art V draws**: `MNSCRNLCUSTOMIZEBATTLE.SHP` (backdrop), the
  1.3 right panel, `MNBTTN.SHP`, `trof{l,m,r}.pcx`, `trakgrip.pcx`,
  `gdnarrow{r,p}.pcx`, `cce_i/cce_il/cce_ir/cue_i.pcx`, the flags
  `usai…rani/yrii/obsi.pcx`, and `wol*.pcx`.
- **HD art**:
  - `mnbttn` → `menu-mnbttn.png` (3 states).
  - Checkboxes, `trakgrip`, arrows and grips: yes.
  - 11 flags (not `yrii`) and the `wol*` icons: yes.
  - None for `mnscrnlcustomizebattle`, `trof*` or `gdnarrow*`.
- **Gaps**: no missing control. Optional: Destroyable Bridges in
  Skirmish's Game Options box. Backdrop and combo/slider frames lack HD
  art.

### 1.6 Map selection with previews

- **V**: `ui/skirmish_shell/{choose_map_page.rs,state/choose_map.rs}`,
  `app/shell_maps.rs`.
  - Choose Map `0x6B`: game types (with Favorites), the map list, a search
    line, favourites, a **preview** `0x468` with the author, Use Map,
    Cancel, Create Random Map.
  - Preview textures (`app/frontend/shell_art.rs:46-79`) come from the
    map's `[PreviewPack]`, or with **HD Map Previews**
    (`[VERA] HdMapPreviews`) from VERA's own rendered picture of the map
    (`app/map_picture.rs`).
- **H**: `src/gui/screen/mainMenu/mapSel/{MapSelScreen.ts,component/MapSel.tsx}`
  (types, sort, search) and `lobby/MapPreviewRenderer.ts`
  (`[PreviewPack]` smoothed 2x/4x, start numbers drawn). No pre-rendered
  previews on disk.
- **HD art**: none needed.
- **Gaps**: none in function. Turn HD Map Previews on by default. Check
  that start positions show: the loading screen draws `mmpb.shp` markers.

### 1.7 Loading screen

- **V**: `render/loading_screen_chrome.rs` (1092 lines),
  `app/loading/pump{.rs,/render.rs}`.
  - Draws `LS800<COUNTRY>.SHP` with `MPLS<x>.PAL` (`LS640*` at 640;
    `ls800obs`, `ls800yuri`), `PROGBARM.SHP`, the map preview with
    `MMPB.SHP` markers, and per-player text.
  - Wide `widescreen/loading__ls800<country>[_ra2].png` is drawn **behind**
    the retail art (`render/movie_backdrop.rs:556-565`).
- **H**: `src/gui/screen/game/loadingScreen/{LoadingScreen,LoadingBackdrop}.tsx`,
  `loadingArtwork.ts`, `loadingFlag.ts`, `loadingLayout.ts`.
  - Progress bars, country icon, team, briefing, special unit, map name.
  - Widescreen stretches the 10 px column at x 430-440.
- **HD art**:
  - `loading-unit-<country>.png` for 9 countries: 744x600, a 4x crop of
    ls800 at (210,8), 186x150.
  - `loading-background-yuri.png`: 1448x1086, the whole `ls800yuri`.
  - None for the rest of each ls800, `progbarm`, `mmpb` or `ls800obs`.
- **Gap**: no way to draw an HD screen in place of the SHP. It needs a
  fork hook, and either composites made offline (upscaled ls800 plus the
  HD crop) or the crop drawn over the retail art.

### 1.8 In-game HUD

- **V**:
  - Layout tree `ui/veraui_default.ini`;
    `ui/sidebar/{layout_spec,frame,sidebar_view,cameo_order,gadget_flash,power_bar_anim,command_bar}.rs`.
  - Chrome `render/sidebar_chrome*.rs`, cameos
    `render/sidebar_cameo_atlas.rs`, radar `render/radar/`.
  - Window-pixel layer `app/presentation/{sidebar_surface,window_ui}.rs`.
  - Tooltips `ui/tooltips.rs`, messages and chat `ui/messages.rs`, banner
    `app/presentation/outcome_banner.rs` (`GRFXTXT.SHP`).
  - Cursor `render/cursor_atlas.rs` (`mouse.shp`, `mousepal.pal`) and
    `app/input/hardware_cursor.rs` (scale = menu fit times zoom times
    backing).
  - Options: Sidebar Normal/Large/XL and Columns 2-5, HD Radar, Smooth
    Sidebar (xBR), Health Bars, Super Timers, Detailed EVA Text, Edit
    Layout.
- **Retail art V draws**:
  - From `sidec01(md).mix`/`sidec02(md).mix`: `credits`, `top`,
    `radar`/`radary`, `side1`, `side2`, `side2b`, `side3`, `addon`,
    `tab00-03`, `diplobtn`, `optbtn`, `repair`, `sell`, `r-up`, `r-dn`,
    `powerp`, `sidebttn`, `gclock2`, `lendcap`, `bttnbkgd`, `rendcap`.
  - Cameos `<x>icon.shp` and `<x>uico.shp`, `gorep.shp`.
  - Command bar `button00-10.shp`.
- **H**: `src/gui/screen/game/component/Hud.ts` (parts at lines 178-307),
  `hud/*`, `commandBar/*`, `Minimap.tsx`, `worldInteraction/Tooltip*.ts`,
  `src/gui/{Pointer,PointerSprite}.ts`.
  - Cameo names are drawn live and translated.
  - The radar transition is procedural over one HD base
    (`src/gui/hd/UiRadarTransition.ts`).
  - Cursors are `mouse.shp` traced to 4x at runtime (`NativeUiImage.ts`).
    `HdTargetCursor.ts` and `HdCommandCursor.ts` are unused.
- **HD art**:
  - Every sidebar part above for Allied and Soviet (Yuri reuses Soviet,
    except `yuri-radar-base.png`).
  - 132 cameos, `cameo-rank`, `gorep`, `gclock2` (55 frames per side),
    command bar buttons.
  - None for `powerp`, `mouse` or `grfxtxt`. RA2 HD's result banners are
    frames with live text.
- **Gaps**:
  1. Upstream's HD sidebar hook draws only with Smooth Sidebar on, at a
     whole scale of at least 2 (`ui/sidebar/frame.rs:195-225`), and keeps
     the 1x alpha (`render/sidebar_smoothing.rs:228-232`).
  2. The build clock, darken/flash masks and radar bypass it
     (`sidebar_smoothing.rs:1-10`). `gclock2` needs a hook.
  3. Cameo names stay retail pixels (`sharp` mask). Chinese needs
     `vera20k.<tag>.cameos` or live names.
  4. `grfxtxt` holds baked English.
  5. No HD cursor exists (Q4).
  6. About 43 cameos lack HD: VERA counts 175 retail cameos, RA2 HD has
     132.

### 1.9 Pause menu

- **V**: `ui/pause_menu.rs` (states), `ui/shell/pause_menu.rs` (layout),
  `ui/shell/in_game_shell.rs` (geometry), `ui/shell/diplomacy.rs`.
  - Pages: Game Controls, the Options column, Sound, Keyboard,
    Load/Save/Delete (offline template only), Abort (Leave, Restart or
    Observe), Resume.
  - Wide picture `MenuBackground-InGame{Allied,Soviet,Yuri}.png`.
- **H**: `src/gui/screen/game/gameMenu/{GameMenuController,GameMenuHomeScreen.ts:52-84}`,
  `DiploScreen`, `QuitConfirmScreen`, `hud/YuriPauseBackdrop.tsx`.
- **Retail art V draws**: `bkgd{sm,md,lg}(y).shp` with `UIBKGD(Y).PAL`,
  sized by the battlefield (`bkgdlg` is 856x736, `in_game_shell.rs:361-390`),
  plus `SIDEBTTN`/`SIDE2B`.
- **HD art**: `bkgdmd` → `save-files-{allied,soviet}-r3.png`; `bkgdmdy` →
  `yuri-pause-emblem-hd-v2.png`. None for `lg`/`sm`. A display-scaled
  battlefield picks `bkgdlg`, so the HD `md` art must be centred or used
  as the wide picture.
- **Gap**: art only.

### 1.10 Saved games

- **V**: `ui/shell/saved_games.rs` (Load `B7`, Save `2B4`, Delete `2B5`),
  `ui/shell/saved_file_input.rs`, `app/saved_games_page.rs`,
  `app/frontend/load_saved_game_render.rs`.
  - Skirmish has Load/Save/Delete in the pause menu; Single Player has
    Load Saved Game.
  - Autosave `[VERA] AutosaveMinutes` (`docs/en/autosave.md`).
- **H**: `src/gui/save/*` (saves are replays re-simulated on load, kept in
  IndexedDB; nothing to carry over).
- **HD art**: see 1.3 and 1.9.
- **Gap**: none. "Saves in skirmish" already works.

### 1.11 Options pages

- **V**: `ui/main_menu_dialogs/options.rs` (`ROWS` at 1192),
  `options/shell/launcher_pages.rs`, `app/persistence/options_profile.rs`.
  - **Display**: Zoom (Auto, or 100 % up in 50 % steps), Display,
    Graphics API, Colour Vision, Team Colour, Detail, Full Screen,
    **VSync** (fork default off, `options.rs:1541`), High Refresh,
    Original 4:3, Stats.
  - **Game Options**: difficulty, queues, Original AI, Auto Repair, the
    extensions, end-game options.
  - **UI Options**: Sidebar size and columns, HD Radar, Smooth Sidebar,
    Health Bars, tooltips, and so on.
  - **Audio**: device and three volumes.
  - **Controls**: scroll, right-click, beacons, wheel zoom, lock cursor.
  - **General**: Language, **HD Art** `List(HdLook)` Off/2x/4x (fork,
    `options.rs:653-660`, `VERA:HdLook*`), YR Original Style, HD Map
    Previews, Skip Intro, Show String Keys, Check for Updates.
  - **Whole zoom** has no control: INI only (`[VERA] WholeZoom=`, default
    on, `options_profile.rs:387`).
  - Keyboard `ui/shell/keyboard.rs`, Sound `ui/shell/sound.rs`, Mods
    `ui/mods_shell.rs`.
- **H**: `src/gui/screen/options/*`: `GeneralOpts.tsx`, `HdOptions.tsx`,
  `RenderResolution`/`DisplayResolution`, the language choice,
  `SoundOpts` with `MusicJukebox`, `KeyOpts`, `StorageScreen` (not
  needed).
- **HD art**: as in 1.3 and 1.5.
- **Gaps**: a display-scale control (W1.2); optionally Whole Zoom; hide
  the developer, Mods and updater rows in the player build.

### 1.12 Score screen, return and play again

- **V**: `ui/score_shell.rs` (dialog `0x108`),
  `app/frontend/score_shell_render.rs`.
  - Art: `MPASCRNL`/`MPSSCRNL`/`MPYSCRNL.SHP` with `mp?scrnlbarNN.pcx`
    (`render/main_menu_shell_chrome.rs:431,687`).
  - Buttons: Continue, and VERA's Watch Replay
    (`app/shell_main_menu.rs:615-625`).
  - Wide `MenuBackground-Score*.png`.
  - Continue returns to the shell (`app/shell_main_menu.rs:703-735`); the
    setup is kept in `SkirmishSetups.ini`.
- **H**: `src/gui/screen/mainMenu/score/{ScoreScreen.ts,ScoreTable.tsx,ScoreScene.tsx}`;
  banner `component/GameResultPopup.ts`. Continue only; no play-again
  button either.
- **HD art**: `public/res/presentation/score-{allied,soviet,yuri}-hd.png`
  (1672x941, 16:9 repaints). They fit VERA's existing wide slots as they
  are; nothing at 632x568.
- **Gaps**: hide Watch Replay. Check in play that Continue lands on the
  Skirmish page ("play again"); add a route if it does not.

### 1.13 Campaign shell (phase 3; noted only)

- **V**: `ui/campaign_shell/`, `app/frontend/campaign_shell_render.rs`,
  `ui/campaign_score_shell.rs` (`FSALG`/`FSSLG`/`FSBKGDLG` and the
  `ASCR*`/`SSCR*` score art).
- **H**: `src/gui/screen/mainMenu/campaign/*`, `src/gui/campaign/*`.
- **HD art**: `campaign-backdrop-{topography,world}` (about 1900x825),
  `campaign-loading-housing-r2`, `campaign-backdrop-*-score-original`.

## 2. HD UI art table

Locations:
- Pack: `/Users/Aone/RA2remaster/ra2-hd/.local/ui-packs/yuri-emblem-ui-v1/`
  (also in the app at
  `/Users/Aone/RA2HD/inputs/app/Red Alert 2 HD.app/Contents/Resources/GameResources/ui-packs/`),
  pointer `.local/ui-selection.json`.
- Fixed: `ra2-hd/public/res/ui/` (12 PNG) and `public/res/presentation/`
  (18 PNG); `dist/res` and the app hold the same files.

All are RGBA PNG with true colour and alpha (no palette). Unless noted,
"4x" means exactly 4x the retail canvas in both axes, and the manifest
gives `logicalWidth`/`logicalHeight` equal to the retail size (a frame
strip's whole width).

| Retail slot | HD source | HD size, scale | Conversion notes |
|---|---|---|---|
| `<x>icon.shp` cameos (132) | `<x>icon.png` | 240x192, 4x of 60x48 | Fixed size, 1 frame. For VERA's HD sidebar: name `<frame_hash>.png` in `hd_art/pack/sidebar/`, where `frame_hash` is computed over the palette-converted 1x RGBA (`render/hd_art.rs:61`). Use the `VERA20K_HD_DUMP_SIDEBAR` dumps to get each piece's hash and match it. No baked name; VERA overlays the retail name pixels. |
| `<x>uico.shp` veteran (48) | the icon PNG plus `cameo-rank.png` overlay | 240x192 | Composite offline, or alias the base cameo. |
| `gorep.shp` | `gorep.png` | 240x192, 4x | As cameos. |
| `gclock2.shp` (55 frames) | `{allied,soviet}-gclock2-0..54.png` | 240x192 each, 4x | One file per frame, per side. VERA draws the clock outside the HD path: needs a hook. |
| `credits`, `top`, `side1`, `side2`, `side2b`, `side3`, `addon`, `lendcap`, `bttnbkgd`, `rendcap` (per side) | `{allied,soviet}-<name>.png`, for example top 672x128, side1 672x276, side2 672x200, side3 672x104, addon 672x252, credits 672x64 | 4x | Fixed size (side2/side2b repeat vertically). Hash-named for the HD sidebar. Yuri uses the Soviet files. |
| `tab00-03`, `diplobtn`, `optbtn`, `repair`, `sell`, `r-up`, `r-dn`, `sidebttn` | `{allied,soviet}-<name>.png` horizontal frame strips (allied tab 560x108 for 140x27; soviet tab 640x112; sidebttn 1500x100 for 375x25) | 4x | Slice the strip into `numImages` frames of `file.width` (`src/gui/hd/UiControlArt.ts:18-26`), one PNG per retail frame. |
| `button00-10.shp` command bar (no 05) | `{allied,soviet}-buttonNN.png` | 416x128, 4x of 104x32 (a strip) | Slice as above. |
| `radar.shp` / `radary.shp` | `{allied,soviet,yuri}-radar-base.png` | 672x440, 4x of 168x110 | **Single base image.** RA2 HD makes the open/close frames by applying each retail frame's darkening and flash to it (`UiRadarTransition.ts`). Bake one 4x PNG per retail frame offline the same way. |
| `powerp.shp` | none | | Stays retail (or upscale; Q2). |
| `sdbtnanm.shp` (17 frames, 156x42) | `menu-button-states.png` | 2496x840, a 4x5 grid of 4x frames | Cut frame `f` at `((f%4)*624, (f/4)*168)`. |
| `mnbttn.shp` | `menu-mnbttn.png` | 1512x100, 3 states across, 4x of 126x25 | Slice into 3. |
| `pudlgbgn.shp` (message box) | `public/res/ui/dialog-background-r2.png` (RA2, `dialog.pal`) and `dialog-background-yr-r2.png` (YR, `dialogn.pal`) | 1475x1066 for 451x326 (about 3.27x) and 454x328 (about 3.25x) | Non-integer scale: resample to the target density. RA2 HD **stretches it to the box** (`NativeUiBackdrop.tsx:73`); VERA draws it at its canvas. No `pudlgbga`/`s`/`y` (side variants). |
| `mnscrnl.shp` (shell page background) | `public/res/ui/save-files-neutral-r3.png` | 1323x1189 for 632x568 (about 2.09x) | Fixed size. The 1x list-shaded twin (`mnscrnl.shp:list`, `main_menu_shell_chrome.rs:150`) must be derived from it too. |
| `bkgdmd.shp` Allied/Soviet (`uibkgd.pal`) | `save-files-{allied,soviet}-r3.png` | 1323x1189, about 2.09x | Only the `md` size. |
| `bkgdmdy.shp` | `yuri-pause-emblem-hd-v2.png` (fallbacks `yuri-pause-emblem.png` 728x656, `-original.png` 182x164) | 1322x1190 | As above. |
| `ls800<country>.shp`, region (210,8) 186x150 | `loading-unit-<country>.png` (9 countries) | 744x600, 4x | Crop only: composite onto an upscaled ls800 offline, or draw over the retail art. No `ls800obs`; nothing for RA2 mode's flag variant. |
| `ls800yuri.shp` | `loading-background-yuri.png` | 1448x1086, about 1.81x | Whole screen; resample. |
| Flags `usai`, `frai`, `geri`, `gbri`, `rusi`, `lati`, `djbi`, `arbi`, `japi`, `rani`, `obsi.pcx` | same names `.png` | 188x92, 4x of 47x23 | One to one. No `yrii`. |
| List and checkbox PCX: `uparrow{r,p}`, `dnarrow{r,p}` (18x22), `sbgrip{t,m,b}`, `trakgrip`, `cce_i`, `cce_il`, `cce_ir`, `cue_i` (18x18), `wou/wod{ref,act}` (24x24), `wol*` icons, `gt18` | same names `.png` | 4x | One to one. `sbgripm` is the middle tile: VERA tiles it. |
| `icons24.pcx` | `icons24.png` | 1152x96, 4x of 288x24 | One to one. |
| `grfxtxt.shp` (victory and defeat words) | `result-{victory,defeat}-hd-v1-{2x,4x}.png` | 872x224 / 1744x448 for 436x112 | Frame only; text is drawn live (`ResultBannerLettering.tsx`). Not a drop-in. |
| `mpascrnl`/`mpsscrnl`/`mpyscrnl.shp` (632x568) | `presentation/score-{allied,soviet,yuri}-hd.png` | 1672x941, 16:9 | Fits VERA's wide `MenuBackground-Score*.png` as is. For 4:3, crop or keep retail. |
| Main menu movie `ra2ts_l` (632x570) | `menu-hd.webm` 1896x1710 and `menu-original.webm` | 3x | VERA plays Bink only: phase 3. Static HD radar art is in `presentation/menu-radar-*.png` (1671-1672x941). |
| `mouse.shp` / `mouse.sha` (55x43 frames) | none | | RA2 HD traces it to 4x at runtime (`PointerSprite.ts:82-106`). Hotspots: Default and Mini at (0,0); all others centred (`Pointer.ts:221-229`). |
| `sdtp`, `sdbtm`, `sdbtnbkgd`, `lwscrnl`, `sdwrnanm`, `sdwrntmp`, `sdmpbtn`, `mnscrnlcustomizebattle`, `trof{l,m,r}`, `gdnarrow*`, `progbarm`, `mmpb`, `bkgdlg(y)`, `bkgdsm(y)`, `pudlgbg{a,s,y}`, `glsl(md)` | none | | Stay retail unless the owner wants them upscaled (Q2). |

Nothing is 9-slice in either program: every piece is drawn at its fixed
retail size times the density. Only the dialog background is stretched in
RA2 HD.

## 3. Display scale

### 3.1 What VERA does today

**Shell (menus, skirmish, score, loading).**
- `app/frontend/shell_layout.rs:78` `shell_screen_size` is the GPU surface
  size (physical pixels on macOS).
- `fills_window` (`:85`) is true for every size but 800x600 and 640x480.
- `pick`/`on` (`:165-200`) lay out the retail 800x600 rects and scale them
  with `ShellScale::fit`. That is the largest uniform factor that fits,
  centred (`gui/src/shell/geom.rs:84-140`; `ui/shell/geom.rs:26-52`), and
  it may be non-integer: 2.667 at 2560x1600, 3.6 at 3840x2160.
- Art is placed with `render/shell_paint.rs:225 push_entry_scaled`, which
  grows each atlas entry by `ShellScale::art_size(entry.pixel_size)`.
  `ChromeAtlasEntry` (`render/chrome_atlas.rs:366`) keeps the UV rect
  apart from the logical `pixel_size`.
- Text: `render/shell_text.rs` and `render/bit_font.rs` with
  `TextRaster.scale` (`bit_font.rs:168`) draw glyphs as hard native
  pixels, each pixel a block (`render/text_engine/pixels.rs:1-7`,
  `fonts.rs:12-14`).
- Composition: rendered into the RGB565 presenter's source
  (`app/frontend/shell_pass.rs:250`), quantized and presented
  (`render/shell_surface_present.rs`).
- `draw_chrome(.., smooth)` (`render/batch.rs:2831`) has a smoothed path
  for "Smooth Online Menus" only.
- The cursor scale comes from `menu_cursor_scale` (`shell_layout.rs:98`).
- Wide menus are a separate switch (`[VERA] WideMainMenu`, layouts
  `compute_wide_layout`).

**Match.**
- The Options **Zoom** (`ui/main_menu_dialogs/options.rs:300-375`, Auto =
  the largest whole factor showing 800x600, or 100 % up in 50 % steps)
  makes a frame of window size divided by the zoom (`ZoomGeometry`,
  `options.rs:379`).
- The **Sidebar size** (Normal/Large/XL = 100/150/200 %,
  `options.rs:466`) scales the sidebar and command bar in that frame
  (`ui/sidebar/frame.rs`).
- The sidebar surfaces draw at window pixels in whole blocks
  (`frame.rs:195 in_window`). With HD Radar or Smooth Sidebar they draw
  at `floor(zoom times size)`, and the HD sidebar forces a whole scale of
  at least 2 (`frame.rs:216`).
- Battlefield text (messages, tooltips, timers, banner text) and the
  in-game menu's text are drawn after the composite at window pixels
  (`app/presentation/window_ui.rs:1-24`). They follow the zoom; the
  in-game menu also follows the Sidebar size.
- The visible battlefield is the frame times the **wheel camera zoom**.
  The HD default is 200 % (`render/hd_switch.rs:19`); phase 1 benchmarks
  hold 178 %, RA2 HD's 900-pixel-high view, with `VERA20K_CAMERA_ZOOM`
  (`hd_switch.rs:60-80`). Whole zoom: `render/upscale_pass.rs` (fork).

**What upstream already provides.**
- The fitted shell at any factor.
- The window-pixel UI layer for the match.
- The HD sidebar picture hook.
- Wide menu pictures in a mod's `widescreen/` folder, PNG up to 4096 px
  (menus, scores, in-game menus, loading screens).
- `docs/en/zoom-one-pass.md` states upstream's direction: the UI as its
  own layer at its own scale, sampled nearest.

### 3.2 RA2 HD's model

`src/gui/Presentation.ts:4-11`: logical height 900, logical width =
900 x aspect, scale = display height / 900. So 1440x900 at 1.778 on the
Legion, 1600x900 at 2.4 at 4K. The battlefield and the HUD share these
logical pixels; art is chosen at density 2 or 4.

### 3.3 What a logical-size-plus-display-scale change must touch

**Shell.** The geometry is already done. Three parts are missing:
1. **HD art at a slot**, a fork hook at atlas build time.
   - `render/chrome_atlas.rs` (`shp_piece` `:130`, `shp_file_piece`
     `:168`, `pcx_piece` `:180`, `pack_chrome_atlas` `:421`): look up
     `(file, frame)` in the mod's HD UI folder and pack that RGBA at its
     density, with `pixel_size` kept at the retail size.
   - Every atlas built through `ChromeArt` takes it at once:
     `main_menu_shell_chrome.rs`, `skirmish_shell_chrome.rs`,
     `loading_screen_chrome.rs`, score and campaign art.
   - Watch the atlas size: the layout packs pieces into one page of
     power-of-two height (`chrome_atlas.rs:380-415`), and 4x pieces can
     pass 8192 px. Use density 2 on small displays, or split the pages.
   - Derived pieces (the `:list` shaded copies, `blend_black_rgb565`) must
     be made from the HD source too.
2. **Text at display resolution.** An "HD text" mode in
   `render/text_engine/{mod,atlas,pixels,fonts}.rs` and
   `render/bit_font.rs`:
   - Rasterize the outline at `size x scale` with antialiasing instead of
     native pixels plus block scaling.
   - GAME.FNT is a bitmap font, so in this mode Latin should come from
     Noto Sans, whose metrics are already fitted to GAME.FNT
     (`fonts.rs:15-20`), and CJK from Noto Sans CJK.
   - The glyph atlas key gains the scale. Layout and measuring stay in
     native pixels, so the retail boxes still hold the text.
3. **Presentation.** Bypass the RGB565 quantization
   (`shell_surface_present.rs`, `shell_pass.rs:250-300`) while HD UI is
   on, or HD gradients band. Use a linear or Lanczos sampler for HD
   pages: `draw_chrome` already has a smooth variant.

The cursor needs either the 4x trace (RA2 HD's method) at the
`hardware_cursor.rs:270-300` scale, or retail blocks.

**Match.** Five parts:
1. A **display (HUD) scale** independent of the battlefield: Auto =
   window height / 900 (RA2 HD's model) or / 600, continuous.
   - It replaces or extends `SidebarSize` (`options.rs:466`,
     `ui/sidebar/frame.rs` `percent`) and drives the sidebar, the command
     bar, the in-game menu and the window-pixel text in `window_ui.rs`.
   - Options Zoom then stays at 100 %, a frame the size of the window.
2. The **visible battlefield** by the camera only: a default wheel zoom of
   window height / 900 in place of `DEFAULT_ZOOM = 2.0`
   (`hd_switch.rs:19`), keeping the whole-zoom resampling.
3. The sidebar surfaces drawn at `ceil(display scale)` and copied with a
   smooth filter.
   - The HD sidebar hook works today only with Smooth Sidebar on; the
     fork should turn the HD path on with HD art.
   - It should also take the HD picture's own alpha rather than the 1x
     alpha (`sidebar_smoothing.rs:228-232`).
4. Hooks for the build clock, radar frames, power bar and banner, which
   bypass the smoothing path (§1.8).
5. Hit tests: the sidebar keeps layout space in sidebar pixels (frame.rs
   note), so a continuous scale only changes the frame-to-window map.

**Upstream risk.** These are upstream hot files (text engine, sidebar
frame, options). Keep the logic in fork-owned files (`render/hd_ui.rs`,
`render/hd_text.rs`, `app/display_scale.rs`) with thin hooks, per
`tools/ra2hd/README.md`.

## 4. Languages

- **Mechanism** (`src/i18n/mod.rs:1-60`, `src/i18n/README.md`):
  - One UTF-8 `vera20k.<tag>.ini` per language.
  - `[Strings]` holds VERA's own `VERA:` labels **and** any label of the
    game's string table (`GUI:`, `NAME:`, `DESC:`, `STT:`, `TXT_`), which
    replace the CSF's text (`apply`).
  - Shipped files are compiled in; installers read them from a
    `languages` folder. A file of the same name in the settings folder
    replaces a shipped one.
  - Until `[VERA] Language=` is set, the system's preferred languages
    decide. Options › General › Language, or the Esc menu.
  - Optional companions: `vera20k.<tag>.subtitles.txt` and
    `vera20k.<tag>.cameos` (cameo name rows, made with
    `tools/language_assets.py`).
  - 13 languages ship: ar, de, en, es, ko, pt-BR, ru, sv, th, tr, vi,
    zh-CN and zh-TW.
- **zh-CN / zh-TW today**: 1,403 lines each, `Name=简体中文` / `繁體中文`.
  They have all 1,228 VERA label keys; the 21 missing are `[one]` plural
  forms, which Chinese does not need. They hold **15** game labels; `vi`
  holds 1,692 and `th` 1,451. With an English YR install, every unit name,
  retail button, tooltip and map name stays English.
- **Map names**: Choose Map titles come from the PKT `Description` labels
  through the CSF (`map/scenario_sources.rs:494-503 relabel_records`). A
  language file with `DESC:` lines translates them. Custom maps' `[Basic]
  Name` is not translated, as in RA2 HD.
- **RA2 HD's text**: `public/res/locale/`.
  - `retail-{ra2,yr}-{en-US,zh-CN,zh-TW}.json` (schema
    `edition-retail-text-v1`; 4,476 RA2 and 5,211 YR labels, keyed to the
    English CSF by sha256, 80 `desc:` map labels).
  - `{en-US,zh-CN,zh-TW}.json` (about 1,959 keys each: 1,489 `HD:*` and
    GUI overrides).
  - Converting the retail JSON into `[Strings]` lines gives VERA full
    Chinese game text.
  - Problem: VERA has one file per tag, while RA2 Mode reads `ra2.csf`
    and YR `ra2md.csf`, so labels whose text differs between the editions
    need an edition-aware companion (a small fork hook in `i18n`).
- **Fonts** (`src/render/fonts/README.md`, `render/text_engine/{fonts,fnt_fill}.rs`):
  - Text is GAME.FNT; missing CJK comes from `Unifont-CJK-15.bin` (4,766
    glyphs, 1-pixel Song style), then the Noto fallbacks
    (`NotoSansCJKsc-Regular.otf` at 15 px, drawn as hard pixels).
  - Measured here: GAME.FNT plus Unifont cover **all 6,763 GB2312 hanzi**
    and **0 of the 8,668 Big5 hanzi outside GB2312**.
  - So Traditional text mixes the 1-pixel GAME.FNT/Unifont style (shared
    characters) with Noto SC drawn as pixels (Traditional-only ones).
    That is the "no Traditional Chinese font" of phase 0.
  - The text engine keeps the interface locale so Noto CJK can choose
    regional forms (`text_engine/mod.rs:165-167`); whether the SC file
    switches to TC forms needs checking.
- **What Traditional Chinese needs**:
  - In the pixel style, a Unifont-15 table extended to the Big5 set: the
    same `tools/unifont_cjk.py` method; Unifont covers Big5. Ship it as a
    fork-owned bin.
  - With W1.2's HD text, a TC face: Noto Sans CJK TC (about 16 MB OTF,
    OFL) or the SC OTF with `locl` zh-Hant forms.
  - Both need a fork entry in the `fonts.rs` fallback list.
- **Other per-language art**:
  - Cameo name rows: `vera20k.zh-{CN,TW}.cameos`, or live names drawn
    over the HD cameos as RA2 HD does.
  - `grfxtxt` banner words (live text over RA2 HD's frames).
  - Movie subtitles (phase 3).

## 5. Work list for W1.2-W1.5

Sizes: S = up to 2 days, M = up to a week, L = more than a week. Files are
in `vera20k/` unless noted.

**W1.2 Display scale**

| # | What | Files | Size |
|---|---|---|---|
| 2.1 | HUD display scale: Auto (height/900 or /600) or fixed, replacing or extending the Sidebar size; drives the sidebar, command bar, in-game menu and window-pixel text; Options row and i18n keys | new `app/display_scale.rs`; hooks in `ui/sidebar/frame.rs`, `app/presentation/{sidebar_surface,window_ui}.rs`, `ui/main_menu_dialogs/options.rs`, `app/persistence/options_profile.rs`, `i18n/*.ini` | M |
| 2.2 | Battlefield view kept: default camera zoom = height/900 with HD art; Options Zoom pinned to 100 % in the HD build | `render/hd_switch.rs`, `app/input/camera.rs` | S |
| 2.3 | HD text: outline rasterization at the display scale, Noto for Latin in HD mode, atlas keyed by scale | new `render/hd_text.rs`; hooks in `render/text_engine/{mod,atlas,pixels}.rs`, `render/bit_font.rs`, `render/shell_text.rs` | L |
| 2.4 | Shell presentation without RGB565 and with a smooth sampler while HD UI is on | `render/shell_surface_present.rs`, `app/frontend/shell_pass.rs`, `render/batch.rs` | S |
| 2.5 | Captures at 2560x1600, 3840x2160 and 1920x1080 per screen, for sign-off | `phase2/tools` | S |

**W1.3 HD UI art**

| # | What | Files | Size |
|---|---|---|---|
| 3.1 | Converter: RA2 HD pack and `public/res/ui` into the mod. Slice strips and grids into per-frame PNGs; resample non-integer pictures to 2x and 4x; composite veteran cameos and the loading screens; bake the radar frames; write the HD sidebar's hash names from `VERA20K_HD_DUMP_SIDEBAR` dumps; list missing slots | new `phase2/tools/convert_ui.py` (reuses `phase1/tools/pack_mix.py`) | M |
| 3.2 | Shell HD-art hook: per `(file, frame)` HD RGBA in `ChromeArt`, logical `pixel_size` kept, density 2 or 4, derived pieces from HD | new `render/hd_ui.rs`; hooks in `render/chrome_atlas.rs` | M |
| 3.3 | HD sidebar: on with HD art (no Smooth Sidebar needed), the HD picture's own alpha, `gclock2`, radar frames, command bar | `render/sidebar_smoothing.rs`, `render/sidebar_chrome.rs`, `render/radar/*`, `render/sidebar_cameo_atlas.rs` | M |
| 3.4 | Loading screen HD hook (HD picture in place of `ls800*`, or the HD crop over it) | `render/loading_screen_chrome.rs` | S |
| 3.5 | Wide pictures from RA2 HD: score 16:9 pictures and in-game menu backgrounds via `widescreen/`; Widescreen Menus on by default in the HD build | the mod's `widescreen/` folder, `options_profile.rs` default | S |
| 3.6 | Result banner: HD frame plus live, translated text (fallback `grfxtxt`) | `app/presentation/outcome_banner.rs`, new fork file | M |
| 3.7 | Cursor: port RA2 HD's 4x trace of `mouse.shp`, or keep retail (Q4) | `render/cursor_atlas.rs`, `app/input/hardware_cursor.rs` | M |
| 3.8 | Missing slots (Q2): upscale with the phase-1 approach, or leave retail; list them | converter | S to M |

**W1.4 Screens**

| # | What | Files | Size |
|---|---|---|---|
| 4.1 | Launch edition choice in the retail style (two buttons on the shell chrome, language list), restarting into the edition as the switch does | new `ui/edition_shell.rs`, `app/frontend/edition_render.rs`; hooks in `app/shell_route.rs`, `ui/main_menu_shell/layout.rs` | M |
| 4.2 | Player-build trim: hide WW Online, Network, Replays, Watch Replay, Mods, Check for Updates and the developer rows behind a fork switch | `ui/main_menu_shell/layout.rs`, `ui/score_shell.rs`, `options.rs` (thin hooks), new `app/ra2hd_build.rs` | S |
| 4.3 | Score → Skirmish "play again": check, and route if needed | `app/shell_main_menu.rs:703` | S |
| 4.4 | Defaults for the HD build: HD Map Previews on, HD Art 4x if present, Smooth Sidebar or HD path on, VSync, autosave | `app/persistence/options_profile.rs` | S |
| 4.5 | Optional: Destroyable Bridges in Skirmish's Game Options box; a Whole Zoom checkbox | `ui/skirmish_shell/game_options.rs`, `options.rs` | S |

**W1.5 Languages**

| # | What | Files | Size |
|---|---|---|---|
| 5.1 | Converter: RA2 HD `retail-{ra2,yr}-zh-{CN,TW}.json` into `[Strings]` lines, edition-aware (`DESC:` map names included); check against VERA's CSF labels | new `phase2/tools/convert_text.py` | S |
| 5.2 | Edition-aware language companion (`vera20k.<tag>.<edition>.ini` or similar) | hook in `src/i18n/mod.rs`, fork file `src/i18n/edition_text.rs` | S |
| 5.3 | Traditional Chinese pixel font: Unifont-15 table for Big5 (fork-owned bin) plus a fallback-list entry; a TC face for HD text | `tools/unifont_cjk.py` (run), `render/text_engine/{fonts,fnt_fill}.rs`, `render/fonts/` | M |
| 5.4 | Cameo names in Chinese: `.cameos` files, or live names over HD cameos | `tools/language_assets.py`, or `render/sidebar_cameo_atlas.rs` | M |
| 5.5 | Fork labels (display scale, edition page) in en, zh-CN and zh-TW; screen pass with long strings | `src/i18n/vera20k.{en,zh-CN,zh-TW}.ini` | S |

Order: 2.1-2.4 and 3.2 first (every screen depends on them); then 3.1/3.3
with captures, 4.1-4.4 and 5.1-5.3, then the rest.

## 6. Open questions for the owner

1. **Display scale reference**: lay out the HUD on RA2 HD's 900-pixel
   height (sidebar about 1.78x on the Legion, 2.4x at 4K) or on retail's
   600 (larger)? Should the player be able to change it?
2. **UI slots RA2 HD never drew** (shell frame `sdtp`, `sdbtm`,
   `sdbtnbkgd`, `lwscrnl`, `sdwrn*`; skirmish backdrop; `trof*`;
   `powerp`; `progbarm`; `bkgdlg`/`bkgdsm`; side message boxes): keep
   retail (consistent with the art rule), or AI-upscale them in phase 2?
3. **Edition choice**: a new launch page (restart into the edition), or
   keep VERA's main-menu switch only? Should the language choice sit on
   it as in RA2 HD?
4. **Cursor**: retail `mouse.shp` at the display scale, or port RA2 HD's
   traced 4x cursor?
5. **Text style with HD UI**: smooth HD text everywhere (RA2 HD's look),
   or keep the retail pixel font, scaled? This decides the size of 2.3
   and 5.3.
6. **Cameo names**: retail baked names over HD cameos (VERA today), or
   live, translated names (RA2 HD)?
7. **Wide menus**: turn on VERA's Widescreen Menus with RA2 HD's 16:9
   score and pause pictures, or stay 4:3 with side bars?
8. **Main menu movie**: keep retail `ra2ts_l.bik` in phase 2 (HD movie in
   phase 3)?
