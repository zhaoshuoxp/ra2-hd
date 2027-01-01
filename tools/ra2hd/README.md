# RA2 HD fork of VERA20K

This repository (github.com/zhaoshuoxp/ra2-hd, remote `origin`; the branch
was `ra2hd/phase1`) carries the RA2 HD remaster's changes on top of
upstream VERA20K (remote `upstream`, https://github.com/yuriplanet/vera20k),
with the earlier Electron RA2 HD project in `electron/`. It is never pushed
to `upstream`. Upstream moves fast (about 30 merged PRs a day in
December 2026), so the fork is kept small, marked and easy to re-apply, and is
synced often.

The phase plans and results are in `ra2hd/docs` (phase 1:
`ra2hd/docs/phase1-vertical-slice.md`); the art tools are in `ra2hd/tools`
(topic 41). This
file and the sync script live in `tools/ra2hd/`, a folder upstream does not
have, because upstream's `.gitignore` ignores new Markdown files at the root
and in `docs/`.

## Rules for fork changes

- **Mark every hunk.** A comment starting `RA2 HD fork` (or `Phase-0
  benchmark` for test switches) says what the change is for. A conflict
  shows at once which side is ours.
- **Keep code in our own files.** New behaviour goes in fork-owned files
  (`render/hd_terrain.rs`, `render/edge_smooth.rs`, `app/spawn_camera_pan.rs`,
  ...); upstream files get thin hooks into them. A hook of a few lines
  conflicts rarely and is quick to re-apply.
- **Never change the simulation.** The fork is presentation, assets and
  benchmark switches only. The fidelity check below proves it after each
  sync. The one exception is the offline trainer (topic 29): its sim
  side is VERA's own trainer (`sim/cheats.rs`) plus fork files, every effect of
  it waits for a trainer command, and with the trainer unused
  the digests stay those of the build without it.
- **No formatting churn.** Run `rustfmt --edition 2024` only on lines you
  wrote. Reformatting an upstream file made three of the first sync's
  conflicts and changes nothing.
- **One topic, one commit.** When a topic changes, amend or add commits on
  it, so a topic can be reverted on its own (see "Same fix on both sides").

## Topics

Each topic: what it is for, where it lives, and how to check it still works.
"Hooks" are the upstream files it touches.

1. **HD pictures** (`draw HD pictures with owner weight and off the main
   thread`). The mask's red is a continuous owner weight with an explicit
   ramp step (`render/picture_atlas.rs`); an atlas refresh decodes and
   draws its pictures in `PictureRasterJob` on the background pool, not on
   the main thread; units drawn from HD pictures take the unmasked voxel
   shadow; the atlas refresh logs its step times. A picture's drawn
   rectangle (which seeds an anim's depth) also covers the retail SHP
   frame's: RA2 HD crops its art tighter than retail, which moved a whole
   anim's depth back (the Soviet yard's crane, `NGCNST_C`, hid its claw).
   Hooks: `render/sprite_atlas*.rs`, `render/picture_zoom.rs`,
   `render/selection_overlay.rs`, `sim/parallel.rs` (background pool),
   `app/presentation/instances/units.rs`, `app/presentation/state_owners.rs`
   (the refresh's logged time).
   Check: tests `sprite_atlas`, `picture_atlas`; house colours in a capture
   (`phase1/work/colour`); no long `Sprite atlas:` refresh in the log.
2. **HD terrain objects and bridges**. Overlay sprites (trees, ore, gems,
   walls, low bridges, smudges) and high-bridge bodies drawn from declared
   pictures go to the atlases' HD twins (`render/hd_terrain.rs`).
   Hooks: `render/overlay_atlas.rs`, `render/bridge_atlas.rs`,
   `render/tile_atlas.rs`, `render/hd_art.rs`, `presentation/render/*`.
   Check: tests `hd_terrain`, `overlay_atlas`, `bridge_atlas`; trees and
   bridges sharp in a 178% capture.
3. **2x/4x art and packed archives**. A mod's `4x` folder
   (`AssetManager::HD_DENSE_FOLDER`), `[VERA] HdArtDensity=`, the Options
   page's HD art list, the `4x` folder's MIX archives.
   Hooks: `assets/asset_manager.rs`, `app/process_assets.rs`,
   `app/loading/pump.rs`, `app/spawn_probe.rs`, `app/persistence/*`,
   `ui/main_menu_dialogs/options*`, `i18n/*.ini`.
   Check: tests `options_profile`, `asset_manager`; the Options list shows
   Off/2x/4x; the log's `HD art: ... 4x archives` line.
4. **Whole zoom**. At 178% the composition is drawn at 200% and resampled
   (`render/upscale_pass.rs`, `WholeZoom`, `[VERA] WholeZoom=`).
   Hooks: `app/frame.rs`, `app/handler.rs`, `app/renderer_state.rs`,
   `app/presentation/sidebar_surface.rs`,
   `presentation/render/{mod,draw_passes}.rs`.
   Zoomed out it composes at 1x and shrinks, down to 0.5; farther out the
   frame draws at the camera's zoom. While the wheel's zoom eases between
   two such zooms the frames keep the HD art (`hd_art::note_whole_zoom`).
   Check: test `upscale_pass`; no shimmer while scrolling at 178%.
5. **Edge smoothing**. FXAA over the tactical view
   (`render/edge_smooth.rs`, `VERA20K_EDGE_SMOOTH=1`). Since v0.5.4 upstream
   scrolls by parts of a pixel itself; the fork's own shift is gone.
   Hooks: `render/batch.rs`, `presentation/render/draw_passes.rs`.
   Check: a capture with and without it (no unit tests yet).
6. **VSync-off pacing**. An offline battle with VSync off (the default)
   draws uncapped, services due ticks first and rests when drawing is slow.
   Hooks: `app/handler.rs`, `app/frame.rs`, `app/mod.rs`,
   `app/match_runtime/{frame_pacer,redraw_gate,sim_tick_driver}.rs`,
   `app/persistence/options_profile.rs` (VSync default).
   Check: tests `redraw_gate`, `frame_pacer`, `options_profile`; the bench's
   `uncapped` pass.
7. **HD building guns**: upstream's since v0.5.4, the fork's code deleted.
   Check: the guns sharp in a 178% capture of `phase1/work/maps/guns.map`.
8. **Bench switches**. `VERA20K_SPAWN_HIDDEN_SIZE`, `_FOCUS`,
   `_SKIP_MOVIES`, `_CAMERA_PAN` (`rx,ry,still` holds the view on the
   cell, for captures comparing an object's frames), `_SHOT_FRAMES`,
   `VERA20K_CAMERA_ZOOM`, GPU
   frame times, millisecond log stamps, the leave-at-frame Continue also
   pressed on a score page that comes early (since the upstream sync the
   `dense` bench match is lost at about frame 6750, before its leave frame,
   which left runs on the score page) and again while the page stays up,
   and the architecture guards' counts for the whole fork.
   Check: `architecture_guards` tests; the bench runs.

9. **Playable build** (phase 2, W5). `tools/ra2hd/build_app.sh` writes
   `RA2HD.app` (default `~/RA2HD-Phase2`): the release program named
   `RA2HD`, the HD mod in `Contents/Resources/Mods/RA2HD`, and VERA's ice
   tiles in `Contents/Resources/Terrain` (beside the program on Windows):
   since they are no longer inside the program a map that uses them does not
   load without the folder. The packages before 1.2.0 lack it. Started from it,
   the program keeps its data in `~/Library/Application Support/RA2HD`
   (not VERA20K's), starts its first VERA.INI with `[Paths] Mod=RA2HD`
   (upstream dropped config.toml at v0.5.0), and links the data folder's `Mods/RA2HD` to the
   bundle's mod on every launch, and starts its first VERA.INI with HD art
   on at 2x, the Widescreen Menus, the HD radar and VSync on and an
   autosave every ten minutes, the Options zoom left at Auto, which then
   frames the match on RA2 HD's 900-pixel height (topic 10)
   (`util/ra2hd_app.rs`). Upstream's
   app-bundle mode does the rest (data folder as working directory, the
   game folder question). Hooks: `util/config.rs` (`default_settings_dir`),
   `util/mod.rs`, `main.rs`. Check: tests `ra2hd_app`; open the app,
   choose the game folder once, play a skirmish, quit, reopen: the HD art
   and the options are kept.

10. **Display scale** (phase 2, W1.2). With HD art on (in a capture only
    with `VERA20K_HD_ART=1`, `app/presentation/sidebar_surface.rs` `hd_ui_on`),
    the match follows RA2 HD's 900-pixel reference height
    (`app/display_scale.rs`). At the Options zoom Auto the frame is framed
    900 pixels high (178% at 2560x1600, 240% at 4K), so everything it lays
    out (battlefield text, active-game menus, sidebar) scales by
    `height / 900` at the window's pixels and the battlefield shows 900
    game pixels; the whole zoom keeps the HD art sharp. At a fixed Options
    zoom the sidebar and command bar take `frame height / 900` (never below
    100) times the Sidebar size's step (Normal 1, Large 1.25, Extra Large
    1.5) as their percent. (Until the v0.5.0 sync a match's first frame also
    eased the camera to the 900-pixel view; upstream #5730 starts a match
    at 100% and removed the ease that hook used, so it is gone.) HD art off
    keeps the original sizes. Hooks:
    `app/renderer_state.rs` (`match_zoom_geometry`),
    `app/presentation/sidebar_surface.rs` (`sidebar_frame_for`,
    `hd_ui_on`), `app/mod.rs`. Check: tests `display_scale`; hidden
    battles at Auto at 1920x1080, 2560x1600 and 3840x2160 show the same
    900-pixel view and HUD proportions. Wheel zoom and its middle-button
    reset stay upstream's (`[VERA] MouseWheelZoom=`, off by default, owner
    decision 2026-12-04: players who want them turn them on); the reset
    goes to 1, which is the HD view at Auto.

11. **HD menus** (phase 2, W1.2). With HD art on (in a capture only with
    `VERA20K_HD_ART=1`), the
    menu, loading and splash frames reach the screen in full colour, not
    through the RGB565 codebook, and the menu art is stretched with the
    smooth sampler upstream has for Smooth Online Menus
    (`render/hd_ui.rs`, a switch the app sets once a frame). The credits'
    edge fade keeps working on the 8-bit channels. Hooks:
    `render/shell_surface_present.rs` (`encode_present`, the effects
    words), `render/shell_surface_present.wgsl` (`full_color`),
    `render/batch.rs` (`draw_chrome`), `app/frame.rs` (`render_frame`),
    `render/mod.rs`. Check: tests `hd_ui`; `VERA20K_HD_ART=1 vera20k --mod
    RA2HD --shell-capture main-menu-0xe2-steady --width 2560 --height 1600
    --cursor-x 1280 --cursor-y 800 --output <dir>` shows about four times
    the colours of the same capture without the variable.

12. **HD text** (phase 2, W1.2). Under the same switch, interface text
    is smooth type at the window's pixels: GAME.FNT steps aside, every text
    is shaped from vector fonts at upstream's GAME.FNT-fitted sizes (layout
    stays in native pixels, so the retail boxes hold it), and each glyph is
    rasterised anti-aliased at its window size (since v0.5.0 by upstream's
    own smooth raster, #5762; `render/text_engine/hd_text.rs` keeps the
    faces). Faces, the owner's choice: Noto Sans
    for Latin, Greek and Cyrillic; Hiragino Sans GB W6 for CJK, read from
    macOS's own fonts and never bundled (elsewhere the fork's bundled Noto
    Sans CJK SC Medium draws, topic 40). Hooks:
    `render/text_engine/mod.rs` (the font stack), `render/bit_font.rs` (`set_hd_text`, the native paths),
    `app/frame.rs`, and swash's `render` feature in `Cargo.toml`. Check:
    tests `hd_text`; the HD menu capture above shows smooth text.

13. **Wide skirmish pages down to 16:10** (phase 2, W1.4). With VERA's
    Widescreen Menus on, upstream lays the Skirmish page and the pages over
    it (Choose Map, Create Random Map, the saved-seed browser, Setups) out
    wide only from about 16:9, where the large map fits beside the options;
    16:10 and 3:2 windows fell back to the 4:3 page between black bars.
    There they now take the docked panel too, with the columns narrowed to
    the space beside it (`fitted_frame`): Skirmish keeps the map in the
    panel (upstream's `SkirmishPanelMap` page) and shows no Switch Layout,
    the chooser's preview is narrower. 16:9 and wider keep upstream's pages.
    Hooks: `ui/skirmish_shell/layout.rs` (`fitted_frame`, `fits_wide_pages`,
    `fits_large_map`), `ui/skirmish_shell/mod.rs`,
    `app/frontend/shell_layout.rs` (`skirmish_layout`,
    `sync_skirmish_wide`). Check: tests `ra2hd_fitted_tests`; shell captures
    of `skirmish-0x102-steady`, `skirmish-0x6b-steady`,
    `skirmish-0x105-steady` and `skirmish-0x102-setups` at 2560x1600 with
    `--wide-main-menu` fill the window.

14. **HD main menu scene** (phase 2, W1.4). With the HD interface on, the
    wide main menu and its Single Player and Movies & Credits pages draw
    RA2 HD's redrawn radar scene over the space beside
    the panel, covering it in any window shape, instead of the retail movie,
    its blurred copy and the parent background: the darkened plate, the lit
    plate through a sweep turning once in 14 s, the edition's logo on top
    (`render/hd_menu_scene.rs`). The pictures are the mod's
    `hd_art/ui/menu/{ra2,yr}-{dark,lit,logo}.png`, baked from RA2 HD's art
    by `phase2/tools/convert_menu_scene.py` (outside this repository);
    without them the page stays upstream's. The edition is the one this
    start plays (`ra2_launch::enabled`), `-ra2` included, and a page wider
    than about 3:1 keeps the whole logo. The RA2HD app's first VERA.INI
    turns the Widescreen Menus on (topic 9). Hooks:
    `app/frontend/main_menu_shell_render.rs` (`render_main_menu`,
    `encode_hd_scene`, `hd_scene_draws`), `app/frontend/menu_page_render.rs`
    (the Single Player and Movies & Credits pages),
    `app/frontend/frontend_owners.rs` and `app/initialize.rs` (the scene's
    slot),
    `render/batch.rs` (`batch_texture_for`, `hd_menus`), `render/mod.rs`.
    Check: test `the_menu_scene_shader_validates`; a `main-menu-0xe2-steady`
    capture with `--mod RA2HD --wide-main-menu` and `VERA20K_HD_ART=1` at
    2560x1600, 2560x1440 and 3440x1440 shows the scene edge to edge, and
    so does `movies-0x101-steady` (the page Single Player shares).

15. **Wide loading screen** (phase 2, W1.4). With the HD interface and the
    Widescreen Menus on, a window wider than 4:3 with no picture of the
    player's own (`widescreen/loading__<art>.png`) no longer shows the
    800x600 loading art between black bars: the art's metal frame (columns
    `0..10` and `790..800`) moves out to the window's edges and one plain
    column beside each frame stretches over the gap, so the top rail, the
    bottom rail and the title strip run to the edges. The middle keeps its
    place under the map preview, the copy and the rows
    (`render/ra2hd_loading_bezel.rs`). Other art widths, the campaign
    loading screen and a player's own picture stay upstream's. Hooks:
    `render/loading_screen_chrome.rs` (`bezel_fill`),
    `app/loading/pump.rs` (sets it), `app/loading/render.rs`
    (`build_native_loading_instances`), `render/mod.rs`. Check: tests
    `ra2hd_loading_bezel`; a `skirmish-loading-first-frame` capture with
    `--mod RA2HD --wide-main-menu` and `VERA20K_HD_ART=1` at 2560x1600,
    3440x1440 and 1920x1080 has no black bars.

16. **Wide Options category pages** (phase 2, W1.4). Upstream's wide
    Options (`[VERA] WideMainMenu=`) covers the launcher's main,
    Enhancements, Experimental and Extensions pages only; the category
    pages the older column opens (Display, Game, Interface, Sound,
    Controls, General) stayed the centred 4:3 page between black bars. In
    the windows that take the wide main page they now dock the column's
    panel at the window's right edge too, over upstream's wide background,
    with the heading and rows moved to the middle of the space beside it at
    their authored sizes (`LauncherOptionsLayout::ra2hd_wide_category`).
    Hooks: `ui/main_menu_dialogs/options/shell.rs` (`wide`, the column and
    rows moved into `category_page_controls` so both pages share them).
    Check: tests `ra2hd_wide_category_tests`; `options-0xd5-settings-*`
    captures with `--wide-main-menu` at 2560x1600, 3440x1440 and 1920x1080
    fill the window.

17. **HD menu art** (phase 2, W1.3). With the HD interface on, every menu,
    dialog and loading atlas packs a piece from RA2 HD's own picture when
    the mod has one (`hd_art/pack/shell/<hash>.png`, a whole multiple 2 to 8
    of the piece, named by `hd_art::frame_hash` as the HD sidebar names its
    pictures). The entry keeps the piece's pixel size, so layouts, hit tests
    and draws stay upstream's; only the texels under the quad are denser.
    A page the HD pictures would make too large for the GPU keeps the 1x
    art. `VERA20K_HD_DUMP_SHELL=<folder>` writes the pieces the mod lacks,
    which `phase2/tools/convert_ui.py shell` matches to RA2 HD's interface
    pack (menu buttons, check boxes, flags, dialog and save-list pictures).
    The loading art goes through the same hook: `convert_ui.py loading`
    lays RA2 HD's unit picture for each country into its 800x600 loading
    art (Yuri: RA2 HD's whole background), at 2x, from pieces dumped by one
    spawn per country. Art RA2 HD never drew (the main menu's panels and
    warning light) stays retail. The main menu's atlas is packed again when
    the HD interface is switched on or off. The HD sidebar, the cursor (`mouse.png`) and the
    score pictures (`widescreen/`) come from the same tool and need no
    engine change. Hooks: `render/chrome_atlas.rs` (`pack_chrome_atlas`),
    `render/ra2hd_shell_art.rs`, `render/mod.rs`. Check: tests
    `ra2hd_shell_art`; a `skirmish-0x102-steady` capture with `--mod RA2HD`
    and `VERA20K_HD_ART=1` logs "(39 HD)" on the skirmish atlas and shows
    the HD buttons and flags.

18. **HD result banner** (phase 2, W1.3). Upstream ends a match with the
    retail `GRFXTXT` frame in the battlefield's centre, or the result's
    text in white where that art is missing. With the HD interface on, a
    skirmish shows RA2 HD's banner instead: its 436x112 framed picture
    (`hd_art/pack/result/{victory,defeat}.png`, RA2 HD's 2x pictures,
    copied by `convert_ui.py result`) with the game's own `TXT_VICTORIOUS`
    or `TXT_LOST` lettered over it in RA2 HD's gold, stroke and shadow, in
    the owner's HD faces (Noto Sans; Hiragino Sans GB W6 read from macOS,
    the bundled Noto Sans CJK SC Medium elsewhere, topic 40). The banner
    is lettered when it first shows and again when the text changes, and sampled linearly. Phase 3
    (2026-12-09): campaign missions take it too, lettered with
    `TXT_SCENARIO_WON` / `TXT_SCENARIO_LOST`: the retail `GRFXTXT`
    picture is in the game files' language (the owner saw a Traditional
    "任務完成" with Simplified Chinese chosen). A country's `[EndGameScreens]` card
    and a mod without the pictures keep upstream's banner. Hooks: `app/renderer_state.rs` (the
    field), `app/presentation/render/mod.rs` (lettering before the banner
    is laid out), `app/presentation/outcome_banner.rs` (`banner_quad`,
    `ra2hd_banner_shows`, `ra2hd_texture`),
    `app/presentation/render/draw_passes.rs` (the banner's atlas),
    `render/mod.rs`. Check: tests `ra2hd_result_banner`; the
    `skirmish-defeat-score` route at 800x600 with `VERA20K_HD_ART=1` and
    the mod's pack (`VERA20K_HD_ART_PACK`) logs "HD result banner
    lettered" and shows the banner over the battlefield before the score.

19. **The game's text in the chosen language** (phase 2, W1.5). Upstream's
    language files carry VERA's own text; the game's text (unit names,
    menus, briefings) comes from the player's string table, so a Chinese
    install showed Chinese game text with English chosen, and there was no
    Traditional Chinese game text. `phase2/tools/convert_text.py` writes
    RA2 HD's retail string tables (English, Simplified and Traditional
    Chinese, both editions) into the mod as
    `languages/ra2hd.<tag>.<edition>.ini`. Whenever the language is put
    over the loaded table, the file for the language in use and the running
    edition (`ra2` with RA2 Mode, else `yr`) answers the game's labels,
    behind the language file's own overrides; VERA's labels stay the
    language file's (`i18n/ra2hd_text.rs`). Hooks: `i18n/mod.rs`
    (`apply_catalog`, the module). Check: tests `ra2hd_text_tests`;
    `skirmish-0x102-steady` captures with `--mod RA2HD` and `--language
    en` / `zh-TW` show the page wholly in that language and log "game
    labels from".

20. **One mod for every theater** (phase 2, W2.2). The mod declares
    `Picture=` once for all six theaters in one `artmd.ini`
    (`phase2/tools/convert_theaters.py` adds the other theaters' RA2 HD
    art, the retail buildups it lacks and the declarations), but upstream
    draws nothing for a declared picture it cannot find, and a theater
    substitution can find another theater's art. Once the theater is known
    and before the art is installed (`rules/ra2hd_theater_pictures.rs`):
    a picture named without theater rules, and a building's buildup and
    bib, follow the SHP name the theater loads; a section whose picture
    the theater lacks (or whose found picture is another theater's while
    the theater's own SHP is there, or whose buildup, bib or door picture
    is missing beside its SHP) drops `Picture=` and draws its SHP as the
    original game does; and a picture whose size is no whole multiple of
    the section's one `PictureSize=` (a theater SHP of another canvas)
    takes its own canvas, half its 2x size; a section that keeps its
    picture forgets a `Buildup=` the theater has neither the SHP nor the
    picture of (YR's lunar `YACOMD`), as the game has no buildup then. The
    urban, new urban, desert and lunar buildups take temperate's RA2 HD
    art where the retail SHPs match in canvas and frames (owner decision;
    `convert_theaters.py`'s `BORROW_TEMPERATE`). Hooks: `rules/art_data.rs`
    (the child module), `app/loading/init_helpers.rs`
    (`bind_rules_art_metadata`, `mod_picture_size`). Check: tests
    `ra2hd_theater_pictures`; a hidden HD match on a snow, urban, new
    urban and desert map, and on YR's lunar `sov06lmd.map` (with a
    reveal-map trigger added), logs "draw their SHP" and "take their ...
    picture's own canvas" and shows no art problem on screen.
    Phase 3 (2026-12-09): the pictures that share the section's
    `PictureSize=` (a buildup, a bib, a damaged state) take their own
    canvas the same way as each is read (`own_canvas`, hooked into
    `render/picture_atlas.rs`): YR's ALL02UMD (new urban) showed "[NATBNK]
    NNTBNKMK.png cannot be drawn" at the start, the tank bunker's buildup
    being 128x126 there and 138x126 in the section. Check:
    `phase3/tools/load_sweep.sh` loads all 40 missions for 120 frames with
    the packed mod; no "cannot be drawn" line in any log.
    The Red Alert 2 edition reads `art.ini`, not `artmd.ini`, so the mod
    also carries an `art.ini` (`phase2/tools/convert_ra2_art.py`): RA2's
    retail `art.ini` with the same declarations in each section whose
    shapes and bytes RA2 Mode draws as YR does. RA2 Mode mounts the RA2
    archives ahead of the md ones, so the cloning vat, psychic sensor and
    a few urban civilian buildings, whose RA2 SHPs differ from YR's, stay
    retail there. Check: an RA2 Mode skirmish (`[VERA] RA2Mode=yes`) logs
    "Loading art.ini ... from loose:" the mod and draws HD art.

21. **Cameo names lettered live** (phase 2, W1.5, owner's Q6). Retail
    cameos carry their English name drawn into the picture. With HD art
    on, a cameo the pack has an RA2 HD picture for gets the type's
    `UIName=` in the language in use lettered over its bottom band at the
    sidebar copy's resolution, white with a black outline as RA2 HD does,
    and the retail name pixels stay off it (a cameo with no RA2 HD picture
    keeps its retail picture, its own name covered by the rows above it,
    and is lettered too; `phase2/tools/convert_ui.py`'s `CAMEO_BY_EYE`
    matches the cameos RA2 HD redrew too freely); the side word (Allied, Soviet,
    and Yuri but on infantry) is left out to save room (owner decision),
    a long name narrows to fit or goes on two lines, Latin names in the
    system's Arial Narrow where there is one
    (`render/ra2hd_cameo_names.rs`). Hooks: `render/sidebar_smoothing.rs`
    (`SmoothSource::names`, lettering in `upscale`),
    `render/sidebar_cameo_atlas.rs` (`name_cameos`),
    `app/presentation/render/draw_passes.rs` (the superweapon column
    draws the HD copy too),
    `app/loading/init_helpers.rs` (the names from the rules and the
    string table; superweapons are looked up case-blind, as the atlas
    keys them in upper case), `render/ra2hd_result_banner.rs` (the shared lettering
    helpers). Retail shares one cameo between types (the Aircraft
    Carrier's with Vladimir's Dreadnought, the Demolition Truck's with the
    civilian truck): a piece takes the name of the claimants with TechLevel
    0-10 (a superweapon with its own picture), never the first the atlas's
    maps give, and no name when they disagree (the placeholder cameo every
    unpictured type shows; a label the string table lacks names nothing)
    (owner, 2026-12-09). Check: tests `ra2hd_cameo_names` and
    `sidebar_smoothing`; a
    hidden single-player run of `phase2/tools/make_base_map.py`'s map in
    English and Chinese shows the names on the build icons; the same map
    without the Construction Yard, Barracks and War Factory and with a
    trigger running action 33 for supers 10 and 11 opens on the Defense
    tab and shows the superweapon names.

22. **Startup edition picker** (phase 2, owner's Q3). The RA2HD app runs
    as one of two copies (owner, 2026-12-05). Opened by hand it is the
    edition picker: a 1280x720 window, never full screen and not resizable,
    that skips the EA logo and splash and shows RA2 HD's edition page over
    the main menu: the two box covers (`hd_art/ui/edition`,
    `phase2/tools/convert_edition_page.py`), the heading, language buttons
    and copyright lines (RA2 HD's `HD:` labels, which `convert_text.py`
    keeps for it). A pick of either edition saves it, leaves the
    `play-next` marker in the data folder and starts the app again; that
    copy claims the marker (`playing`, its process ID) and is the game:
    full screen as VERA.INI says, the EA logo and the splash, and no
    edition switch on the main menu. Leaving the game copy the ordinary
    way (Exit Game) starts the picker again; closing the picker quits. The
    system's Quit (Cmd+Q) ends either copy at once. A launch that plays at
    once (`-SPAWN`, a replay on the command line) is never the picker
    (`starts_playing`)
    (`app/ra2hd_edition_page.rs`, `util/ra2hd_app.rs`: `picks`, `plays`,
    `queue_play`). Hooks: `app/frontend/frontend_owners.rs` (the field),
    `app/initialize.rs` (`EditionPage::at_startup`; the picker's window
    and no intro), `app/frontend/main_menu_shell_render.rs` (drawn after
    the menu), `app/handler.rs` (the page takes clicks and keys first; the
    handler applies a language or edition pick; the picker's window leaves
    the saved Full Screen choice alone), `app/shell_driver.rs`
    (`confirm_edition_switch` made crate-wide; the picker's play marker),
    `entry.rs` (`finish`: the game copy's end starts the picker),
    `ui/main_menu_shell/state.rs` (`has_edition_switch`, used by its
    layout and `app/frontend/shell_chrome.rs`),
    `util/ra2hd_app.rs` (`running`; the marker is claimed in
    `prepare_data_folder`), `architecture_guards/client_layers.rs` (the
    page's layer, Pages: it takes no `AppState`). Check: tests
    `ra2hd_edition_page` and `ra2hd_app`; `VERA20K_RA2HD_EDITION_PAGE=1`
    with a `main-menu-0xe2-steady` capture shows the page; RA2HD.app opened
    by hand logs `the edition picker` with a 1280x720 window, and with a
    `play-next` file in its data folder logs `the game copy` full screen.
    On Windows the playable build's `RA2HD.exe`
    (`phase2/bench/windows/playable.ps1`) is the app too, with the picker,
    the game copy, each edition's splash and intro (topic 23); its data
    folder, where the markers go, is the program's own folder
    (`util/ra2hd_app.rs`: `windows_program_folder`). Check: test
    `a_windows_program_named_ra2hd_counts_whatever_its_case`; on Windows,
    the desktop shortcut opens the picker, a pick starts the game full
    screen with that edition's splash.

23. **Each edition's splash and intro** (phase 2, owner 2026-12-05). In
    the RA2HD app the startup splash after the EA logo follows the edition,
    not YR Original Style: Red Alert 2's Statue of Liberty and Kirovs
    (`GLSL.SHP`), Yuri's Revenge's Brutes and Genetic Mutator
    (`GLSLMD.SHP`). The mod's `hd_art/ui/splash/ra2.png` and `yr.png`, when
    there, replace the retail art: drawn over the whole window, cropped to
    its shape (made 16:9, so the retail 4:3 picture is not used for them),
    with the splash's text over them as before. The first-run intro
    (`A00_F00E`, Red Alert 2's in `MOVIES01.MIX` under RA2 Mode, Yuri's
    Revenge's in `movmd03.mix`) plays once per edition: RA2 Mode keeps its
    flag as `[Intro] PlayRA2=`. Hooks: `app/initialize.rs` (the splash's
    edition), `app/frontend/startup_splash.rs` (`ra2hd_splash`,
    `cover_uv`, the HD layer in `render_and_present`),
    `app/persistence/intro_play.rs` (`key`). Check: tests `startup_splash`
    and `intro_play`; with a file in the app's mod copy
    (`RA2HD.app/Contents/Resources/Mods/RA2HD`, rebuilt by `build_app.sh`),
    the game copy logs `Startup splash uses the HD art`.

24. **HD building health pips** (phase 2, owner 2026-12-07). The mod's
    `pips.png` (`phase2/tools/make_hd_pips.py`) redraws the building pips
    (PIPS frames 1/2/4 and the empty 0) as RA2 HD's small cubes, at 4x,
    through upstream's interface pictures; unit pips and the other frames
    keep retail's pixels. RA2 Mode looks for `NAME.ra2.png` first, since
    its PIPS.SHP (19 frames, 10x15) differs from YR's (21, 16x16) and a
    picture needs its SHP's frames; the mod ships `pips.ra2.png` for it.
    Hook: `render/interface_picture.rs` (`find`, `ra2_picture_name`).
    Check: test `interface_picture`; a capture with `[VERA] HealthBars=1`
    logs `pips.shp drawn from pips.png` (`pips.ra2.png` under `-ra2`) and
    shows cubes on building bars.
25. **Opening without game-pixel frames** (phase 2, owner 2026-12-08).
    Through a match's first 5 s (`picture_stream::OPENING`, from the first
    hook with something to stream) each hook waits for the HD frames its
    picture drew, and HD voxel units are looked for on the hook instead of
    the reader thread (`hd_voxel`), so the opening never shows buildings
    or units at game pixels first (a slower PC switched a few frames in).
    Files of at most 96 frames decode whole (`WHOLE_FILE_FRAMES`), so a
    buildup or an animation does not flicker between game pixels and HD.
    The 5 s start within the match's first 600 hooks (`OPENING_HOOKS`) or
    not at all: HD art switched on, or the first zoom in, later in a battle
    streams as usual. A file made on the spot (topic 55's leaned pictures)
    is asked for the drawn frame only.
    Hooks: `render/picture_stream.rs`, `render/hd_voxel.rs`.
    Check: tests `picture_stream`, `hd_voxel`.
26. **Menu fixes** (phase 2, owner 2026-12-08). The saved-game browser's
    message box (Delete's question on Load Saved Game) scales with a page
    scaled to the window (`saved_file_input::box_scale`); upstream drew it
    at retail size over the scaled page; so does the F0 "Mission is
    loading" box Load shows on the menu (`skirmish_shell_render/modals.rs`).
    The Replays page has a Delete
    button (`replays_shell::DELETE`, `recent_replays::delete`): it removes
    the replay's history folder and its loose diagnostic segments. (A
    third item, a message box in a zoomed match cutting the texts under
    it, is upstream's own since v0.5.0, #5725; the fork's hunk is gone.)
    Hooks: `ui/shell/saved_file_input.rs`,
    `app/frontend/skirmish_shell_render/saved_games.rs`, `app/shell_driver.rs`
    (the Delete button),
    `ui/replays_shell.rs`, `app/recent_replays.rs`,
    `app/shell_movies_credits.rs`, `app/frontend/movies_credits_render.rs`,
    `i18n/vera20k.en.ini` (`VERA:DeleteReplayHelp`).
    Check: tests `recent_replays`, `saved_file_input`,
    `the_menu_loading_box_scales_with_the_page`; the
    `load-saved-game-0xb7-box` shell capture with a save in `saves/`.

27. **HD ground is ready when the match opens** (phase 2, owner
    2026-12-08). On Windows and on a busy Mac a match's first frames showed
    the whole map's ground at 1x, doubled, and turned it HD about 0.3 s
    later: the terrain twins (tile, overlay and bridge atlases, about 3300
    pictures) were made on the first frame zoomed in and read their art
    over the following frames. Waiting for it on that frame lengthened the
    black screen before the match, so with HD art on each twin now starts
    its readers when its atlas is built during loading
    (`RgbaTwin::new`, `request_art`, `start_picture_readers`), and the
    loading screen's end (`init_helpers::finish_presentation_assets`, also
    for saved games) makes the twins and waits, up to
    `picture_stream::OPENING` (5 s), for the rest (`hd_art::prepare_hd_twins`,
    `RgbaTwin::wait_for_art`, `HdLoader::wait`); the match's frames then
    only bind or unbind them by the zoom. The HD art switch the loader
    reads is the one `sidebar_surface::hd_art_on` last saw
    (`hd_art::note_switch`, also noted at start-up for a spawn). With HD
    art off nothing is read until the switch is turned on; since the
    v0.5.0 sync the first frame zoomed in then no longer waits: upstream
    #5729 makes a twin empty and fills it within a per-frame budget, and
    the fork's wait applies only to readers started during loading
    (`RgbaTwin`'s `early`). The log says how long each twin
    waited and how long the preparation took (about 0.6 s on an idle M2,
    most of it making the textures).
    Hooks: `render/hd_terrain.rs`, `render/hd_loader.rs`,
    `render/hd_art.rs`, `app/loading/init_helpers.rs`,
    `app/presentation/sidebar_surface.rs`, `app/initialize.rs`, `architecture_guards/client_owners.rs` (one more
    `Atomic*`).
    Check: test `client_statics_are_pinned_per_file_and_kind_with_a_reason`;
    a spawn capture's log shows `terrain twins prepared on the loading
    screen` and no `twin waited` line after it; its first frame shows HD
    ground.

28. **Map pictures stay out of the Dock** (phase 2, owner 2026-12-08).
    The menus draw each local map's picture in a run of their own, about
    one every 5 s while pictures are missing. On macOS that run built a
    winit event loop, and AppKit checked the process in as the bundle's
    regular app before winit applied the `Prohibited` policy at launch's
    end, so a second game icon flashed in the Dock for about half a second
    each time (LaunchServices showed the run as `Foreground`, then
    `BackgroundOnly`). On macOS the run now draws with no window and no
    event loop, through the renderer the Android helper pumps by hand
    (`App::run_map_picture_headless`, which now also passes the picture's
    `Ares=` as the windowed run does), and never reaches AppKit; the
    picture is pixel for pixel the same. A map-picture run also no longer
    prepares the RA2HD data folder: it could take the play marker a pick
    left for the next game copy.
    Hooks: `entry.rs` (`run_with_args`), `app/headless.rs`, `main.rs`.
    Check: run `RA2HD.app/Contents/MacOS/RA2HD --map-picture <map> --sha256
    <hash> --output <png>` while polling `lsappinfo list` for its PID: it
    never appears; the PNG matches the previous build's.

29. **Offline trainer** (phase 3, W0, owner 2026-12-08). The union of the
    RA2 HD Electron trainer and VERA20K's own debug trainer, with the
    Electron limits (credits at most 10,000,000, unit build time 1-120 s,
    512 targets, 64 pending captures) and its scope (the local human
    house, and in a campaign every other house the map puts in the
    player's control, whose units the player commands as their own:
    ALL02S's Tanya is the Germans', its rocketeers the Alliance's;
    `ra2hd_trainer::commands_house`, which heal, protect, invincible, the
    damage boost, heal all and veteran all go through, 2026-12-09), for
    offline skirmish and campaign games only.
    - Sim: VERA's `sim/cheats.rs` (in every build since v0.5.0; until
      then the `debug-tools` core feature, which the client's
      `ra2hd-trainer` turned on. It no longer does: at v0.5.0
      `debug-tools` sends every unit's AI and fire visit to the serial
      walk, away from upstream's pooled plans, so the fork's simulation
      hooks are in every build instead and wait for an admitted offline
      session) holds the shared switches and one-shots: keep credits at
      a target, full power (as in the Electron trainer, +100,000 output
      in `PowerState::effective_totals`, which the power bar reads),
      invincible, damage scale, heal all, veteran
      all, instant build (buildings and defenses only), all technology,
      tech boost, build anywhere, superweapons ready. The fork file
      `sim/ra2hd_trainer.rs` (a child of `cheats`) adds what only the
      Electron trainer had: add or set credits, heal and protect the
      selected objects (a crush kills outside the damage filter, so the
      ground crush in `sim/movement/per_cell.rs` and the jumpjet crash
      crush in `sim/locomotor_lift.rs` skip a protected or invincible
      victim, `ra2hd_trainer::spared_from_crush`, 2026-12-09), capture (with passengers and occupants, applied
      at the frame boundary through `change_owner_with_rules`; an empty
      map garrison is refused, since CheckAutoSellOrCivilian gives it back
      to the civilians the next frame), fast unit
      production (`production/factory/ra2hd_fast_units.rs`; a finished
      unit whose barracks or factory is still letting the last one out,
      the exit's TryLater, stays held and asks again next frame, hooked in
      `production_placement.rs` where retail would abandon and refund it,
      2026-12-08), fast
      recharge, reveal (VERA's Spy Satellite reveal), and the instant win
      (`dev_trigger_current_house_outcome`, the TAction 67 path, so a
      campaign continues to its win movie, score and next mission as
      usual). Every change is one `TrainerCommand` applied between frames
      (`Simulation::apply_ra2hd_trainer`), admitted only with VERA's
      `Offline` debug context.
    - Recording: none, as for VERA's own cheats (owner 2026-12-31; until
      1.1.1 the replay log carried the trainer's commands). The first
      command on an untouched world closes the replay log, which plays up
      to that point, and nothing is recorded after it
      (`input/ra2hd_trainer.rs` `send`); the replay code is upstream's
      unchanged. A command that is refused or has nothing to do leaves the
      log open and the game unmarked (`Simulation::ra2hd_trainer_acts`). A replay of 1.1.1 or older with trainer commands in it does
      not load.
    - Saves: a save carries the sustained state in a trailer after the
      snapshot (`sim/snapshot/ra2hd_trainer_save.rs`), put back after the
      load. A save of a game the trainer changed gets the `[Trainer]` mark
      in its name.
    - Admission (`app/input/ra2hd_trainer.rs` `service`): an offline
      campaign or skirmish gets the `Offline` context, a LAN or online one
      `Network`, replay playback none; the bar and the keys refuse
      outside an offline game and say why. Since upstream v0.5.0 the
      context has one writer, VERA's Cheat Panel service
      (`app/cheat_panel_runtime.rs`), which the master switch admits. The
      trainer must not write the context itself: two writers hand it back
      and forth every frame, and each change clears every switch. Turning
      the master switch off in a game drops the context, which ends every
      effect. A running switch takes a changed amount (fast units' seconds,
      the minimum credits, the damage multiplier) at once, not only when
      next turned on.
      The amounts are pushed only when the Options page's value changes
      (`TrainerUi::see_options`), so the Cheat Panel's own credits target
      and damage scale stay.
    - One cheat tool made of both (owner 2026-12-31; 1.1.0 and 1.1.1 hid
      VERA's): the master switch `RA2HDTrainer=` admits VERA's cheats too
      (the Cheat Panel with its chip and Ctrl+Alt+C, the chat commands,
      the JSON-RPC), through one hunk,
      `RetailOptionsProfile::skirmish_cheats`. A launcher's
      `launch_cheats` sets both for the match until the switch is ticked.
      The "Allow cheat codes" box would be a second switch for the same
      thing and stays hidden, each place by one marked hunk: Options
      (`Setting::available` in `ui/main_menu_dialogs/options.rs`, and its
      place on the launcher page, `options/shell/launcher_pages.rs`), the
      skirmish Game Options (`ui/skirmish_shell/game_options.rs`: the
      control is not built, so its place takes no hover or click, and it
      is last in its column so nothing leaves a gap; `app/shell_skirmish.rs`
      carries the hidden box, not the shared answer, or closing the dialog
      would tick it for good) and the play profiles (`app/play_profiles.rs`,
      `app/persistence/play_profiles.rs`). The `SkirmishCheats` key of
      VERA.INI is not read (`app/persistence/options_profile.rs`).
    - The Cheat Panel's sixth tab, RA2 HD (`app/cheat_panel/ra2hd_tab.rs`),
      has what VERA's tabs lack: heal, protect and unprotect the selected,
      clear all protection, capture, fast units, instant win, reset. A
      button queues its `TrainerItem` for `ra2hd_trainer::service`, the
      bar's path. Six tabs share the row of five with a width
      each (`TAB_WIDTHS`). The panel's Reset All also ends the
      trainer's own effects (`clear_ra2hd_trainer`). No Recharge Wait and the panel's instant recharge are one
      switch (`CheatFlags::instant_superweapons`; the trainer's older
      `fast_recharge` is still read from saves).
    - Still the fork's in either place: Instant Build covers buildings
      only (units are Fast Units), and Full Power adds 100,000.
    - UI: the buttons sit in the bottom command bar right of its own
      buttons (`app/presentation/sidebar_command_bar.rs`), in five groups
      as tabs when the bar has room, else behind one group button (right
      click for the next group). A group's buttons pop up above its tab
      in columns of five (owner 2026-12-08); clicking the tab again closes
      them. The bar's rightmost button is the Cheat Panel's switch, lit
      while the panel is open (`BarHit::Panel`, icon `panel`; a mod
      without it shows the Game tab's picture); the tabs show only where
      a tile is left for it. The panel's own CHEATS button on the
      battlefield is hidden where the bar has the switch or is folded
      away (owner 2026-12-31; `has_panel_switch`,
      `ra2hd_set_bar_switch`), and shows without a bar or the icon, where a
      folded bar would have no room for it, and while VERA's per-factory
      queues lie on the bar's free tiles (`PerFactoryQueues=yes`), which
      then have no trainer buttons. VERA's unit panel docks right of the
      buttons (`reserve_strip`). A right release is the trainer's only when
      its press was, so a map drag may end over a button; a menu or a lost
      focus drops a held press (`TrainerUi::cancel_press`). The tip of a
      switch that is on shows the amount it runs with.
      The pop-up buttons stand outside the bar's surface, so the screen-fixed
      pass draws them from the bar's chrome (`ra2hd_trainer_popup`), and
      their tips register ahead of the tactical view's. A toggle that is
      on and the open group's tab draw lit. Icons are
      52x32 two-frame sheets in the mod's `hd_art/ui/trainer/<side>/`,
      with 4x pictures in the sidebar pack by frame hash, made by
      `phase3/tools/make_trainer_icons.py` from the retail button.
      Capture is a cursor mode (Enter over a target, left click takes,
      right click cancels). The master switch and the amounts are on an
      Options page behind Gameplay; the switch is also on the main menu's
      Options > Experimental page (owner 2026-12-08); Ctrl+Shift+1..0 are the default keys
      of ten functions, all 23 are configurable. Texts in
      `i18n/ra2hd_trainer.<lang>.ini`.
    - Test switch: `VERA20K_RA2HD_TRAINER_SCRIPT` in hidden `-SPAWN`
      runs (`app/ra2hd_trainer_test.rs`, run by `phase3/tools/run_trainer.sh`):
      trainer functions, bar clicks and pointer rests on its buttons, saves,
      loads, builds and launches at given frames, each logged with the
      local house's state. For campaign routes (topic 30) it also selects
      by type and clicks an object or a cell through the match's own mouse
      path (`Select:`, which takes every house the player commands, or
      with `Select:<type>/<n>` only the n-th of them,
      `Click:`, `ForceClick:` with Ctrl, `ClickCell:`; `Click:` and
      `Attack:` aim at a cell where the match's picker finds the object
      itself, since its own cell can lie under a wall or a neighbour's
      art; a cell the view cannot be scrolled onto, past the map's local
      bounds, is not clicked but logged as skipped, as a press there
      would land outside the tactical view), presses the bottom
      bar's native buttons (`CommandBar:<n>`: 4 deploys or undeploys, 6
      guards), lists a house's live objects (`Census:<house>`), clicks a
      house's first live object out of limbo (`Attack:<house>`, or its
      first of a type: `Attack:<house>/<type>`, or its building nearest
      the selection: `Attack:<house>/@building`, or its object of any
      kind nearest it: `Attack:<house>/@object`, or its nearest that is
      no building: `Attack:<house>/@unit`, or that one out of the air:
      `Attack:<house>/@ground`; with `/<rx>/<ry>` after an `@` kind,
      nearest that cell instead; `ForceAttack:` is the same
      with Ctrl held, for an ally; each click logs the
      target's and the selection's mission and attack action), places
      finished buildings near the Construction Yard (`Place:`,
      `PlaceFar:`) or near a cell (`PlaceAt:<type>/<rx>/<ry>`), and
      `DeployScan` logs where the first MCV could deploy (the sim's
      `ra2hd_trainer_test_deploy_cells`). The shell capture `options-0xd5-settings-ra2hd-trainer`
      shows the Options page.
    Since the v0.5.0 sync the client part is three files, one per
    upstream app layer: `app/input/ra2hd_trainer_ui.rs` (input layer:
    `TrainerUi`, the capture cursor and pick), `app/input/ra2hd_trainer_bar.rs`
    (presentation layer: the bar's cells and tooltips) and
    `app/input/ra2hd_trainer.rs` (the client root: admission and sending).
    A trainer key or a layout button bound to a trainer command queues its
    item on `TrainerUi` (`app/in_game_dispatch/hotkeys.rs`); `service`
    drains the queue on the next runtime pass.
    Hooks: `Cargo.toml`, `sim/cheats.rs`,
    `sim/snapshot.rs`, `sim/snapshot/repository.rs` (the save trailer),
    `architecture_guards/*.rs` (the trainer's pinned `is_human_player` reads),
    `sim/power_system.rs`, `sim/world/master_frame.rs`, `sim/production/factory.rs`,
    `sim/movement/per_cell.rs`, `sim/locomotor_lift.rs`,
    `sim/production/factory_lifecycle.rs`, `app/frame.rs`, `app/mod.rs`,
    `app/input/{mod,state,cursor,tooltips,hotkeys}.rs`,
    `app/input_driver.rs` (the bar's clicks and capture mode),
    `app/in_game_dispatch/hotkeys.rs`, `app/input/hotkeys/catalog.rs`,
    `app/persistence/{mod,commands,options_profile,launcher_apply}.rs`,
    `app/persistence/options/launcher.rs`,
    `app/frontend/desktop_options/controls.rs`,
    `app/presentation/{sidebar_build,sidebar_command_bar,world}.rs`,
    `app/presentation/render/{mod,build_instances,draw_passes}.rs`,
    `render/{sidebar_chrome,sidebar_chrome_command_bar}.rs`,
    `ui/main_menu_dialogs/options{,/shell,/shell/launcher_pages}.rs`, `i18n/mod.rs`,
    `app/diagnostics/shell_capture{,/movies}.rs`,
    `architecture_guards/{client_layers,client_owners}.rs`.
    Check: tests `ra2hd_trainer` (`--workspace`: the sim crates and the
    client); a scripted run of every function in a skirmish and a
    campaign mission (ALL01UMD, and ALL02UMD for building, which ALL01UMD
    has no yard for); the trainer win there goes on to the next mission's
    initial save; `--replay-verify` of the log a first command closed; a direct
    LAN pair (`tools/spawn/spawn-e2e.mjs direct`) logs every command
    refused with context `Network`; the parity digests with the master
    switch off equal the build without the trainer. Retail screenshots
    (`VERA20K_SPAWN_SHOT_FRAMES`) of HD art at a fixed 100% zoom show the
    sidebar and bar garbled (they are drawn after the frame the
    screenshot keeps, topic 10), so HD bar captures use 200%.
30. **Campaign run and test mode** (phase 3, W1, owner 2026-12-08). For
    testing missions one by one.
    - Menu: with the trainer's master switch on, the campaign page lists
      every campaign of the battle file, also the `DebugOnly` ones that
      start at each mission, through Ares's list (dialog `0x94`,
      `CampaignListSettings::ra2hd_mission_list`); its Load reads
      `GUI:PlayMission`, which the game's tables lack, from the trainer's
      text in three languages. Off, the page is as before. Phase 3
      (owner, 2026-12-09): New Campaign always shows the emblems and
      starts a side's first mission; the mission list is the campaign
      page's Select Mission (topic 34), with or without the trainer.
    - Hidden runs (`app/ra2hd_mission_run.rs`):
      `VERA20K_RA2HD_TRIGGER_LOG=1|<path>` records VERA's dev trigger trace
      from the mission's first frame into `trigger_log.jsonl`: each Trigger
      spring with its frame, TriggerType ID, Tag, actor, cell and actions
      (handled or not), and each variable change; a `start` line opens
      each mission. `VERA20K_RA2HD_EXIT_AT_OUTCOME=1` ends the launch at
      the local house's win or loss, before the movies and the score page
      (exit code 10 or 11, `spawn_result.json`). With `-SPAWN`
      `IsSinglePlayer=Yes`, a fixed `Seed=` and the trainer's script
      switch (topic 29), a mission plays unattended. The trace only
      observes: digests with and without the log are the same. The
      launch ends once: the sim goes on under the quit cascade and
      reports the outcome again, which is ignored.
    - Routes: `phase3/work/w4/routes/<MISSION>.{win,lose}` are scripts for
      `phase3/tools/run_mission.sh` that play a mission to its win or loss
      with mouse orders only (no trainer function).
    - A shell capture takes `--ra2hd-trainer` for the master switch,
      which a capture cannot read from VERA.INI.
    Hooks: `app/mod.rs`, `app/frame.rs`, `app/match_runtime/sim_tick_driver.rs`,
    `app/shell_campaign.rs`, `app/persistence/options_profile.rs`,
    `app/diagnostics/shell_capture.rs`, `rules/ares_ui_settings.rs`,
    `sim/trigger_runtime/trace.rs` (`trigger_trace_recording`).
    Check: ALL01UMD with a trainer win at frame 1700 exits with 10 and
    logs 76 springs; ALL01UMD's digests over 3000 ticks are equal with and
    without the log; shell captures `campaign-0x94-steady --ra2hd-trainer`
    in English and Simplified Chinese show the list. TRN01T's and TRN02T's
    routes end won (exit 10) and lost (exit 11), each with one outcome
    line, and their trigger logs are byte-identical with and without HD art.
31. **Retail RA2 cameo flashes** (phase 3, W4, 2026-12-08). Retail Red
    Alert 2 maps give FlashCameo (TAction 115) its type as a number: the
    type's slot in the global TechnoType array (the listed buildings,
    vehicles, aircraft and infantry in that order, then the types only
    referenced; RA2's `[BuildingTypes]` has 300, so TRN02T's 364 is E1).
    Yuri's Revenge, which VERA follows, names the type, so the number found
    nothing, the action failed and no cameo flashed (22 actions in 12 RA2
    maps: TRN02T's training hints, ALL01T, ALL07T, ALL12S and eight Soviet
    missions). A number no type is
    called now takes that slot; the game logs `FlashCameo: retail type <n>
    is <id>`. The Electron version does the same
    (`retailCampaignTechno`).
    Hooks: `rules/ruleset/lookup.rs` (`ra2hd_retail_techno_by_index`),
    `sim/trigger_runtime/actions.rs` (115), `rules/native_tech_level_tests.rs`.
    Check: test `ra2hd_retail_flash_cameo_number_is_a_global_slot` (core);
    TRN02T's route logs GAPOWR, GAREFN, GAPILE and E1, with no unhandled
    action, and a capture at frame 1772 shows the power plant cameo lit.
32. **Campaign page HD slider** (phase 3, W2.1, 2026-12-09). With the HD
    menus on, the campaign selection page draws RA2 HD's red slider: a
    dark red track (`#160000`) with a one-pixel `#e00000` rim, under a
    12x22 grip with a red glow, a `#ff2626` rim and two grooves (the
    Electron app's `campaignHdSlider()` art on VERA's thumb size and slider
    rectangle), in place of TRAKGRIP and the grey bevel. The pieces are
    drawn in code at 1x and 4x (`render/ra2hd_campaign_slider.rs`); the 1x
    piece goes into the page's atlas and `render/ra2hd_shell_art.rs` hands
    the pack the 4x copy for its hash. Skirmish and Options trackbars keep
    the retail art; layout and hit test are unchanged.
    Hooks: `render/main_menu_shell_chrome.rs` (`finish_campaign_shell_art`,
    `CampaignShellArt::ra2hd_slider`), `app/frontend/campaign_shell_render.rs`
    (`push_slider`: the track before the thumb).
    Check: tests `render::ra2hd_campaign_slider`; `--shell-capture
    campaign-0x94-steady` with `VERA20K_HD_ART=1`, RA2 (`-ra2`) and YR.
33. **YR briefing around the projection** (phase 3, W2.2, 2026-12-09).
    Retail draws a Yuri's Revenge loading briefing in one box capped at
    400 pixels, over the projection on the picture's right. With the HD
    menus on, a YR briefing (CSF key `LoadBrief:<mission>md`, 800-wide
    page) is broken into lines that follow the projection's left edge as
    RA2 HD lays it out (`CampaignBriefingLayout.ts`: a 319-pixel box, the
    beam from x 339 to the frame's left edge and back, a 6-pixel margin;
    the frame's edge per mission from its `interface-hd.json`). Lines break
    at spaces or between CJK characters, never before closing punctuation;
    each draws on its own with a backing strip, the strips tiling the
    retail backing's area. RA2 briefings and the plain game keep the box.
    Code: `app/loading/ra2hd_briefing_wrap.rs`. Hooks:
    `app/loading/campaign_presentation.rs` (`ra2hd_wrap`),
    `app/loading/pump.rs` (cleared without the HD menus),
    `app/loading/render.rs` (`ra2hd_shaped_briefing`).
    Check: tests `app::loading::ra2hd_briefing_wrap`; `--shell-capture
    campaign-all1-loading-first-frame` at 800x600 with `VERA20K_HD_ART=1`,
    English and Simplified Chinese. With Ares's rules on (`Ares=Auto` and
    `--mod RA2HD`) `campaign-sov1-loading-first-frame` presses the emblem
    slot Ares moves the Soviet campaign to (`campaign_slot`).

34. **Campaign mission browser** (phase 3, W2.3, 2026-12-09; laid out
    as the Electron browser 2026-12-09). The campaign page gains a Select
    Mission button (`GUI:SelectMission`, id `0x7A40`) above Back; New
    Campaign itself keeps the emblems. The button turns the page into the
    RA2 HD Electron browser (`CampaignMissionList.tsx`): a dark panel
    with a red rim (dialog pixels 24..608 x 24..550), its heading and one
    tab per side with missions (Allied `0x7A42`, Soviet `0x7A43`, training
    `0x7A44` under `-ra2`; the shown side's rim gold `#ffb137`) on the
    first row; on the left the side's missions, one row per map (the
    `DebugOnly` campaigns that start at each mission): `NN · <name>` with
    a check mark when it was won at the slider's difficulty, and the
    difficulty and slider under it; on the right the selected mission's
    picture (`hd_art/pack/missions/<map>.png`, 640x416, made from the
    composed HD loading pages by `phase3/tools/make_mission_thumbs.py`),
    its name and its briefing (`Brief:<map>`, lines trimmed, blank lines
    dropped). The browser opens on Allied with the first mission not won
    at the difficulty selected; a tab reopens it on that side, keeping
    the difficulty. Play Mission starts the selected mission; Back
    returns to the emblems. A mission counts as won when the game ends in
    victory on that campaign and the trainer never changed the match;
    the wins are saved per map as a difficulty mask in `[VERA]
    RA2HDCompleted=` (`MAP:mask,...`, bit 0 easy, 1 normal, 2 hard).
    A mission without a picture shows the panel's ground there.
    Code: `ui/campaign_shell/ra2hd_missions.rs` (rows, sides, labels,
    layout, the INI value), `app/shell_campaign/ra2hd_mission_browser.rs`
    (routes, the win note, test switches),
    `app/frontend/campaign_shell_render/ra2hd_browser.rs` (panel, tabs,
    picture, labels), `render/ra2hd_mission_preview.rs` (the picture).
    Hooks: `ui/campaign_shell/mod.rs` (the button, the tab nodes),
    `ui/campaign_shell/ares_list.rs` (`ra2hd` rows, first row selected,
    the browser's layout and its rects), `rules/ares_ui_settings.rs`
    (sixteen rows), `app/shell_campaign.rs` (button, tabs, Back, capture
    switch), `app/shell_driver.rs` (win note on leaving the score
    screen), `app/persistence/options_profile.rs` (the key),
    `app/frontend/campaign_shell_render.rs` (panel, rows, labels,
    picture), `render/main_menu_shell_chrome.rs` (panel texels, picture
    slot).
    Check: tests `ra2hd_missions`, `ui::campaign_shell`,
    `app::persistence`; `--shell-capture campaign-0x94-steady` at
    1920x1080 (cursor 960,540) with the test switches
    `VERA20K_RA2HD_BROWSER=1` (open the page on the browser),
    `VERA20K_RA2HD_BROWSER_SIDE=allied|soviet|training`,
    `VERA20K_RA2HD_BROWSER_ROW=<row>` and
    `VERA20K_RA2HD_BROWSER_COMPLETED=<MAP:mask,...>` (wins to show),
    `-ra2` (last) and YR, English and Simplified Chinese.

35. **HD movies** (phase 3, W3, 2026-12-09). The RA2 HD Electron build's
    HD movie pack (`hd-movie-pack-v1`: `manifest.json` and one H.264 MP4
    per movie, 136 movies, 5.2 GB) plays over the retail Bink movies. The
    pack is a folder named `RA2HD-Movies` next to the game program (any of
    its first five parent folders, so beside the macOS app bundle) or at
    `VERA20K_RA2HD_MOVIES`. A movie uses it when an entry's
    `original.member` stem is the Bink stem and its `original.sha256` is
    the SHA-256 of the Bink file read from the game's archives (149 ms for
    the 238-second RA2 intro); anything else keeps the Bink picture. Only
    entries whose timeline maps media time 1:1 are used (all 136 do).
    The Bink file still plays underneath: its sound, clock, subtitles,
    end, skip and pause are retail's; only the picture changes. A thread
    decodes the MP4 (`mac.rs`: AVFoundation's asset reader, hardware
    H.264; `win.rs`: a Media Foundation source reader with its video
    processor) into a two-picture queue, and each step uploads the picture
    due at the Bink clock's time, kept inside the shown Bink frame's period,
    so a 60 fps film shows its in-between pictures. Full-screen movies draw
    the HD texture in the Bink frame's place (same layout, linear
    filtering). A radar transmission's clip is still painted into the
    housing from Bink; the sidebar draws its HD picture over the housing at
    the clip's place, at the sidebar surface's pixels (the window's in a
    zoomed match). `[VERA] RA2HDMovies=` (Options: Display, and the main
    menu's Experimental page; default on) switches it off for movies that
    start next. The log names each movie the pack plays, its first ten
    seconds' and its whole count of pictures shown and skipped as late.
    A decoder that fails part-way gives the picture back to Bink.
    Code: `render/ra2hd_movies/{mod,mac,win}.rs`,
    `app/presentation/ra2hd_radar_movie.rs`. Hooks: `render/bink_movie.rs`
    (`ra2hd`, `batch_texture`, `ra2hd_show`), `app/movie_playback.rs` (a
    capture's pinned frame waits for its picture),
    `app/shell_movies_credits.rs` and `app/radar_movie.rs` (opening),
    `app/presentation/render/{build_instances,mod,draw_passes}.rs` and
    `app/presentation/sidebar_surface.rs` (the radar picture's stream),
    `app/persistence/options_profile.rs`, `ui/main_menu_dialogs/options.rs`,
    `ui/main_menu_dialogs/options/shell/launcher_pages.rs`,
    `i18n/ra2hd_trainer.*.ini`, `Cargo.toml` (objc2 AVFoundation, Core
    Media and Core Video on macOS; `Win32_Media_MediaFoundation` on
    Windows), `architecture_guards/client_owners.rs` (the two statics).
    Check: tests `render::ra2hd_movies`, `architecture_guards`;
    `--shell-capture sneak-peek-frame-200` at 800x600 with and without
    `VERA20K_RA2HD_MOVIES` (YR's `RENEGADE` from the pack); the RA2 intro
    and `ALL01T` played in a visible `-SPAWN` run (`run_mission.sh` with
    `VERA20K_SPAWN_SKIP_MOVIES=0 VERA20K_SPAWN_HIDDEN_WINDOW=0`): about 95%
    of the 60 fps pictures shown, the `A01_P03E` transmission in HD. The
    Windows decoder is compile-checked on its own against `windows` 0.62
    (`x86_64-pc-windows-msvc`); its first run is the owner's.

36. **Wide mission loading pages** (phase 3, 2026-12-09, owner item 3).
    Since v0.5.4 the fallback for windows topic 53 does not cover.
    A mission's 800x600 loading page stood between black bars in a wide
    window. As the Electron build does, with the HD menus on, the HD pack's
    band for the page (`hd_art/pack/shell/<hash>.wide.png`, named by the
    page's own hash like its HD picture; the world map and grid alone,
    1600x520 logical at 2x, its middle 800 columns the page's, from
    `phase3/tools/compose_loading_pages.py --wide`) draws beside the page,
    and the title strip, the progress housing and its fill stretch to the
    window's edges, the strip keeping 16 columns and the housing 172
    columns at each end. Text, briefing and page stay as they were; a 4:3
    window, the HD menus off or a page without a band are unchanged.
    Code: `render/ra2hd_loading_wide.rs`. Hooks:
    `render/loading_screen_chrome.rs` (the atlas's `ra2hd_wide`, opened
    from the campaign page piece), `app/loading/render.rs` (the band
    under the page, the chrome and fill stretched), `render/mod.rs`,
    `app/diagnostics/shell_capture.rs` (the campaign loading checkpoints
    at any size). Check: tests `ra2hd_loading_wide`; the bands' middles
    equal the page backdrops pixel for pixel (all 40); `--shell-capture
    campaign-all1-loading-first-frame` at 1920x1080 and 2560x1080 (band,
    strip and bar to the edges, no seam at the page's sides) and at
    800x600 (unchanged).

37. **Trainer All Technology on every side** (phase 3, 2026-12-09, owner).
    With the offline trainer's All Technology on, a factory also builds
    every side's types of its kind (the same `Factory=` and `Naval=` as a
    factory of that side): an Allied barracks trains Yuri infantry and an
    Allied yard builds Yuri structures, as the Electron trainer does. A
    type that no side's factory builds (a civilian building) is refused
    by the trainer's CanBuild: retail's 75-record strip otherwise filled
    with the hundreds of them before Yuri's buildings, last in the type
    list, could enter, and the strip later dropped the civilian ones,
    leaving the building tab without Yuri's (owner, 2026-12-09 night).
    While the switch is on the sidebar also leaves out the types without a
    cameo of their own, which would show the stock placeholder (the
    construction yards, `NAPSYB`, civilian types; owner, 2026-12-10):
    `render/ra2hd_cameo_names.rs` (`iconless_types`, noted on the atlas at
    load) and `app/ra2hd_trainer_strip.rs` (`without_iconless`); they stay
    buildable by command.
    Code: `sim/ra2hd_trainer.rs` (`tech_all_factory_mask`,
    `tech_all_reaches`). Hooks: `sim/production/can_build.rs` (the factory
    scan's owner test, CanBuild's All Technology branch),
    `render/sidebar_cameo_atlas.rs` (`ra2hd_set_iconless`,
    `ra2hd_iconless`), `app/loading/init_helpers.rs` (the atlas's load),
    `app/presentation/sidebar_render.rs` (the strip's candidates),
    `app/ra2hd_trainer_test.rs` (the test switch's Deploy also finds
    Yuri's MCV, `PCV`; the `Strip` step logs each tab's cameos, through
    `app/sidebar_projection.rs` `cameos_unseeded`). Check: an Allied
    skirmish with All Technology builds and places YAPOWR, YABRCK, YAGRND,
    YAPPET and trains INIT; its `Strip` lists 32 buildings, Yuri's among
    them (23 before), and no type whose cameo is the placeholder.

38. **Campaign page list scale from the first frame** (phase 3,
    2026-12-09, owner). The campaign page's dialog took its scale only on
    the first pointer message, so the mission browser's rows were drawn
    squeezed (unscaled 19 px rows) until the mouse moved. The page now sets
    the scale each time its tree is built. Hook:
    `app/frontend/menu_page_render.rs`. Check: `--shell-capture
    campaign-0x94-entry-tick-2` with the browser shows normal rows.

39. **Campaign default speed** (phase 3, 2026-12-09, owner). A campaign
    started from the emblems or the mission browser runs one notch below
    90 frames a second (stored speed 1) instead of retail's stored 2; a
    speed the player sets in the game still carries to the next mission
    of the run. Code: `app/shell_campaign/ra2hd_mission_browser.rs`
    (`campaign_options`). Hook: `app/shell_campaign.rs`
    (`commit_campaign_start`). Check: test
    `a_campaign_starts_one_notch_below_ninety`.

40. **Chinese HD text on Windows** (phase 4, P1, owner 2026-12-10). Where
    the system has no Hiragino Sans GB (Windows, Linux), HD text drew its
    Chinese in upstream's bundled Noto Sans CJK SC Regular, a monoline
    weight fitted to GAME.FNT's 1-pixel hanzi and much lighter than the W6
    the Mac draws. From a comparison at the game's sizes at 2560x1600
    (sidebar names, tooltips, dialogs, score page, result banner; Hiragino
    W6, Microsoft YaHei Bold, Noto Sans CJK SC Medium and Bold, Regular;
    `ra2hd/tools/phase4/p1_font_sheet.py`; the sheet itself stays in the
    owner's work tree) the owner picked Noto Sans CJK SC Medium. The fork
    bundles it (`render/fonts/ra2hd/NotoSansCJKsc-Medium.otf`, unmodified
    from github.com/notofonts/noto-cjk, SIL OFL 1.1, provenance and hash in
    that folder's README) and `render/ra2hd_cjk_face.rs` picks the face
    for HD text, the result banner, the edition page and the cameo names:
    the system's Hiragino W6, else the bundled Medium. HD text asks for
    weight 600, so Medium (500) is the nearest face its family holds; with
    HD text off, upstream's text still asks for 400 and draws Regular. The
    Medium's ink centres within 0.002 em of Hiragino's over the game's
    strings, so it takes Hiragino's baseline shift (1.2 native px). The
    same file draws zh-TW text (the language-specific OTF holds the
    Traditional glyphs; the text's locale picks its `locl` forms; a
    zh-TW skirmish capture with the switch shows it). Windows does not
    read Microsoft YaHei (owner's pick). Test
    switch: `VERA20K_RA2HD_BUNDLED_CJK=1` skips Hiragino, so a Mac draws
    what Windows draws. Hooks: `render/mod.rs` (the module),
    `render/text_engine/mod.rs` (registering `hd_text::hd_cjk`). Code:
    `render/ra2hd_cjk_face.rs`, `render/text_engine/hd_text.rs`,
    `render/ra2hd_result_banner.rs` (`face_for`). Check: tests
    `ra2hd_cjk_face` and `hd_text`; an HD menu capture in zh-CN with the
    switch logs "HD text: bundled Noto Sans CJK SC Medium".
41. **One repository: `ra2hd/`** (phase 4, P3, 2026-12-10). The tools,
    records and packaging scripts of phases 0-4, which lived beside the
    fork in the owner's work tree, are in the fork's own top-level folder
    `ra2hd/` (`ra2hd/README.md`): `tools/phase0`-`phase4` (the converters,
    art fixes, capture and mission scripts, as they were, with their
    machine paths replaced), `docs/` (the phase plans and records; its
    README maps the paths they name), and `packaging/`. Paths come from
    `ra2hd/tools/ra2hd_paths.py`: environment `RA2HD_<KEY>`, else
    `ra2hd/config.toml` (gitignored, from `config.example.toml`), else
    defaults inside the gitignored `ra2hd/work`. The tools are a record,
    not a build step (owner, 2026-12-10): the repository holds the code,
    the mod ships as release volumes, and `packaging/build_packages.sh`
    writes `RA2HD.app` and the Windows package from this source and that
    mod; `check_repo.py` refuses files over 50 MB and retail file
    names among the fork's files (`git diff --name-only v0.4.7`). Nothing
    under `ra2hd/` is engine code; `build_app.sh` now takes its default
    mod from the config.

42. **Movie subtitles in the chosen language** (phase 4, owner
    2026-12-10). A movie's cues come from the game's `subtitle.txt` /
    `subtitlemd.txt`, in the install's language (English has none of its
    own), so a Chinese install showed Chinese subtitles in the
    full-screen movies and in the radar transmissions (which the game
    posts as messages at the top left) whatever language was chosen. The
    install only proves the player owns the game: the mod carries whole
    subtitle files per language and edition,
    `languages/ra2hd.<tag>.<edition>.subtitle.txt` in the game's format,
    and when the chosen language has them they alone answer a movie's
    cues, whatever the install holds (`app/ra2hd_movie_subtitles.rs`,
    `i18n/ra2hd_movie_text.rs`; RA2 Mode reads the `ra2` file, then the
    `yr` one, as the game falls back from `subtitle.txt` to
    `subtitlemd.txt`). `ra2hd/tools/phase4/convert_movie_text.py` writes
    them from the game's files (times, places, colours) and the Electron
    build's `hd:movie:` labels in English, Simplified and Traditional
    Chinese, plus `ra2hd/tools/phase4/movie_subtitles_extra.json` (nine
    radar transmissions and the YR Renegade trailer the Electron files
    lack; their English and Traditional text written for the fork, and
    `S01_F00F/G/K` taking `S01_F00E`'s lines); it fails when a movie's
    lines do not match its cues one for one. Without files for the
    language the game's files answer as before.
    Hooks: `app/movie_subtitles.rs` (`cues_for_movie`), `app/mod.rs`,
    `i18n/mod.rs`. Check: tests `ra2hd_movie_subtitles_tests`,
    `ra2hd_movie_text_tests`; a mission run's log says
    `movie A01_f00e: 35 subtitle cues in the language in use, first
    Some("Good morning, Commander.")` with `--language en` on a Chinese
    install.

43. **The HD mod's retail-derived files from the player's game** (phase 4,
    P6, owner 2026-12-10: the public edition ships no retail bytes and
    reads the game folder in place). The mod's `art.ini` / `artmd.ini`
    were the retail INIs with `Picture=` / `PictureSize=` lines right
    after section headers; the mod now also holds those lines alone,
    `hd_art/ini/art.ini` and `hd_art/ini/artmd.ini`
    (`ra2hd/tools/phase4/make_art_additions.py`, which checks they give the
    mod's file back byte for byte), and when the mod does not ship the INI
    itself they go back after the same headers of the player's INI as it
    is read (`rules/ra2hd_art_additions.rs`, one hook in
    `retail_sources::select_physical_ini`). Only VERA's drawing keys are
    added, which no agreement compares. The HD pack's `reference.pal` was
    a copy of the game's `unittem.pal`: without it the pack reads the
    game's own, taken at the art load when its SHA-256 is the one the pack
    was made against (`render/ra2hd_reference_palette.rs`, hooks in
    `hd_art::load_reference_palette` and
    `init_helpers::bind_rules_art_metadata`). A mod without `art.ini`,
    `artmd.ini` and `reference.pal` reads the same bytes (271348 and 371889)
    and draws the same openings of ALL01T and ALL01UMD (differences at the
    level of two runs of the same mod).

44. **The public edition's layout and first run** (phase 4, P6, owner
    2026-12-10). The release carries no game files, and one set of mod
    volumes serves both platforms: `RA2HD.app` or `RA2HD-Windows` sits
    beside `RA2HD-Mod` (the packed mod) and `RA2HD-Movies`. The app links
    its data folder's mod to the bundle's copy, else to `RA2HD-Mod` beside
    the app, and gives a packed mod Red Alert 2 Mode's name of its 2x
    archive, `expand90.mix`, a hard link (`util/ra2hd_app.rs`; upstream's
    first launch then asks for the game folder). On Windows `RA2HD.cmd`
    runs `windows\playable.ps1` once, which finds the mod and the movies
    beside the package, and without `common\yr` or `-GameDir` looks for the
    game where EA App, Origin, Steam and the CD installs put it (registry
    keys, Steam libraries, common folders), offers what it finds, else
    opens a folder chooser; the folder is read in place. The Windows
    program is built by `.github/workflows/ra2hd-windows.yml`, started by
    hand; `ra2hd/packaging/build_release.sh` writes the release files
    (the app zip, the Windows zip, 1900 MiB 7z volumes of the mod and the
    movies, `SHA256SUMS.txt`) and refuses a mod that still holds a game
    file. `VERSION` in `util/ra2hd_app.rs` names them. A release whose
    art and movies did not change carries the two programs alone
    (`build_release.sh --programs-only`) and its notes link to the
    volumes of the release that has them: 1.1.0 plays 1.0.0's. An upgrade
    on Windows is the new package unpacked over the old one: `RA2HD.cmd`
    runs the setup again when the package's program differs in size or
    time from the play folder's, which replaces the program and keeps the
    rest; the workflow checks that step with stand-in programs before it
    builds, since only a Windows machine runs it.

45. **RA2 HD's name, version and icon** (phase 4, P6, owner 2026-12-10).
    `BUILD_STAMP` (the main menu's version line, the status screen,
    telemetry) is `RA2 HD <version> (VERA20K <engine version>)`
    (`util/ra2hd_app.rs`, `VERSION` and `BUILD_STAMP`; hook in
    `app/mod.rs`), and the edition page's line reads `Red Alert 2 HD <version>
    (VERA20K <engine version>)`. Both packages carry the Electron RA2 HD
    app's icon (`electron/desktop/icons`) instead of upstream's red star
    (macOS, `tools/ra2hd/build_app.sh`) and the retail game's icon
    (Windows, `build.rs`, which also names the program RA2 HD); the app's
    bundle identifier is `io.github.zhaoshuoxp.ra2hd` and its version
    `VERSION`.

46. **The owner's full edition** (phase 4, owner 2026-12-10; never
    published: it carries the retail game's files). Both programs unpack
    and play with no game folder question
    (`ra2hd/packaging/build_full.sh`). The macOS app carries the game in
    `Contents/Resources/Game`, which `util/ra2hd_app.rs` (`GAME`) names in
    VERA.INI's `[Paths] GameDir=` on every launch, a moved app too, before
    upstream's game folder question would run; the HD movies sit in
    `Contents/Resources/RA2HD-Movies`, which the movie pack lookup also
    reads (`render/ra2hd_movies`). The Windows folder needs no new code:
    `RA2HD.exe` with a VERA.INI whose `[Paths] GameDir=Game` is relative to
    it, the mod as a real `Mods\RA2HD` folder and `RA2HD-Movies` beside the
    program. Red Alert 2 Mode's `expand90.mix` is a link inside the app
    and a copy in the Windows folder (a zip keeps no links there).
    `build_full.sh` refuses a program of another `VERSION`. Every Windows
    package carries `dxcompiler.dll` and its license beside the program, as
    upstream's do; the workflow fetches the pinned release into the
    artifact, and both package scripts refuse an exe without them. Build the macOS
    program first (`cargo build --profile shipping --bin vera20k`), and
    pass `--mod`: `ra2hd/config.toml` may name an older mod.

47. **Campaign movie waits, the campfire, the trainer pop-up and HD unit
    gaps** (phase 4,
    owner 2026-12-10). `app/ra2hd_movie_waits.rs`, with one hook each in
    `match_runtime/sim_tick_driver.rs`:
    - A campaign mission's result waits for its radar movie and voice
      lines. The outcome router (`drive_local_player_outcome_exit`) leaves
      the published result alone while a radar movie is queued or playing,
      or a voice line plays or is queued, for at most 90 s; the original
      game's teardown cut them (RA2 Allied 3: the President's radar movie,
      20 s, was cut 14 s in; now the mission ends at 27.5 s, once it and
      the lines are done). Skirmish and network matches route as before.
    - A pausing radar movie stops a campaign world from its request. The
      original game takes the clip's scenario pause only when the clip
      starts (`0x00657C24`), after the radar has opened for it, so the
      world ran on for a few seconds and a trigger timer could end first
      (YR Allied 1: the time shift and the new map came while "the time
      machine has enough power" still played). The runtime pass takes no
      world frame while such a clip heads the queue unstarted
      (`RadarMovies::ra2hd_pausing_head_waits`, at most 10 s); the radar
      keeps opening, as it does under the scenario pause.
    - The trainer's pop-up buttons draw with no depth test
      (`presentation/render/draw_passes.rs`), as the rest of the screen
      chrome does: the battlefield's buildings left their depth under them.
    - HD voxel pictures of two guns `presentation/instances/hd_units.rs`
      kept on their voxels. Upstream draws both since v0.5.0 (#5645,
      #5660: its own `gun_pictures`, frame by frame along the HVA), so
      the fork's hook (`ModelFacts::ra2hd_gun_pictures`) is gone; what it
      did:
      the Soviet Flak Track `HTK`, an offset turret (`TurretOffset=-80`)
      with a barrel, draws its picture while the barrel rests (Unlimbo
      pitches a unit's barrel by `FireAngle=`, default 8: one of the 32
      steps, and no unit turns it again; a pitched barrel moves off the
      offset turret, which no picture shows); the Gattling Tank's turret
      `YTNKTUR`, whose HVA spins it over two frames, draws its picture
      too (the spin stops, owner's choice).
    - The RA2 art INI (mod data, `hd_art/ini/art.ini`) takes the Yuri's
      Revenge pictures of 22 sections whose RA2 frames differ a little
      (the conversion skipped them): the Psychic Sensor `NAPSIS`, the
      Cloning Vats `NACLON` (with their active anims), the ammo crates
      `AMMO01` and the civilian landmarks `CAWASH01` (White House),
      `CAWASH14`, `CAWASH15`, `CAWASH19`, `CACHIG05`, `CACHIG06`,
      `CACOLO01`, `CAMEX01`, `CAMIAM08`, `CAPARS11`, `CARUS03`, `CASTL04`.
      Frame counts match; `make_art_additions.py` rebuilt the additions.
    - The RA2 campfire `CAMSC06A` (and its theater letters `CT`, `CU`,
      `CN`) is mod data only: HD re-rendered its stones and logs on every
      frame, which flickered. `ra2hd/tools/phase2/fix_anim_wobble.py
      --one-state --min 99 --retail <SHP> <palette>` copies frame 0's still
      pixels (2195 at 2x, 8739 at 4x) into frames 1-3 of each picture.
    - `ra2hd/tools/phase3/run_trainer.sh` takes `SKIP_MOVIES=0` to play
      movies in a hidden run (by default every movie still ends at once).
48. **HD helicopters with turning rotors** (phase 4, owner 2026-12-11).
    `render/ra2hd_rotors.rs` and `instances/ra2hd_hd_units.rs`
    (`rotor_sections`, `push_rotors`), with hooks in `instances/units.rs`
    (`ModelFacts::ra2hd_rotors`, the composite and turret arms),
    `instances/unit_shadows.rs` and `render/unit_atlas{,_frames}.rs` (the
    rotor keys and their single-limb raster).
    - The Siege Chopper `SCHP` and the Nighthawk `SHAD` draw their HD
      airframe picture, as the Electron edition did; `hd_units::still`
      refused them because their HVA animates. The limbs the HVA moves
      (the rotors: every non-empty limb whose transform differs from
      frame 0 in some frame) are drawn as voxels over the picture, one
      atlas sprite per limb and frame (`VxlRenderParams::section`), keyed
      by a turret index below `KEY_BASE` so they never meet a real turret.
    - The rotors take the body's animation frame, so they turn exactly as
      the voxel model did: every frame in flight (`WalkRate=1`) and not
      while the helicopter hovers idle (`IdleRate=0`, the original game's
      rule). The deployed Siege Chopper `SCHD` already had its picture.
49. **HD pictures painted in another finish, and the Navy SEAL** (phase 4,
    owner 2026-12-11), mod data only.
    - Some RA2 HD voxel pictures were painted in a different finish from
      the retail voxel: the Gattling Tank body `YTNK` off-white where the
      retail one is dark olive (it showed once topic 47 let the turret draw
      its picture; the body had fallen back to the voxel with it). A
      side-by-side of all 103 voxel pictures against `asset render` of
      their VXL found the same in the Lasher `LTNK` and the civilian
      `JEEP`. `ra2hd/tools/phase4/match_voxel_tone.py --picture
      <png> --reference <asset render folder>` maps a picture's own
      (non-owner) pixels through per-channel histogram matching onto the
      retail render's colours, keeping the HD detail and the owner colour;
      the three pictures were rewritten with it. The Tesla Tank `TTNK`
      and the Floating Disc `DISK` came out too grey and keep their RA2 HD
      colours (owner's choice); the Rhino and the Apocalypse stay too.
    - RA2 HD has no picture of the Navy SEAL (`GHOST`, image `SEAL`), only
      of its arctic variant `SEALA`, which the game draws on snow maps
      (`AlternateArcticArt`). Both retail SHPs share their 1238 frames and
      outlines, so `ra2hd/tools/phase4/recolor_shp_picture.py` makes
      `SEAL.png` (2x and `4x/`) from `SEALA.png` by adding, at each HD
      pixel, the retail colour change of the pixel under it (blurred and
      filled a little past the outline); the art INIs give `[SEAL]` the
      picture.
50. **HD art folders packed into archives** (phase 4, owner 2026-12-11).
    - The mod's HD art came as about 20,000 loose files: the 2x and 4x SHP
      pictures were already packed by `repack_mod.py`, but the terrain,
      sidebar, voxel, shell, mission, result and UI folders were not.
      `ra2hd/tools/phase3/repack_mod.py` now also packs each of
      `hd_art/pack/{terrain,sidebar,voxels,shell,missions,result}` and
      `hd_art/ui/{edition,menu,splash,trainer/allied,trainer/soviet,trainer/yuri}`
      into `<folder>.mix` beside it (same MIX layout as `pack_mix.py`, files
      keyed by the CRC of their upper-cased name) and drops the folder. The
      packed mod has 54 files; the INIs, reports, languages and widescreen
      files stay loose. Every packaging script already runs `repack_mod.py`.
    - `src/assets/ra2hd_packed_files.rs`: `read(path)` returns a loose file
      if there is one, otherwise the entry of that name in its folder's
      archive (index cached per archive); `is_file` and `is_dir` answer
      the same way. `src/render/ra2hd_packed_image.rs` decodes a picture
      from it. The HD readers (`hd_loader`, `hd_voxel`, `hd_terrain`,
      `hd_menu_scene`, `sidebar_smoothing`, the startup splash, the edition
      page and the `ra2hd_*` shell, loading, mission preview, result banner
      and trainer art) go through these, behind marked hooks.
    - Checked: every entry of the 12 archives equals its loose file (11,268
      files); the main menu, wide main menu, campaign page and the first
      loading frame capture the same from both mods (the wide menu differs
      only in its animated glow), and a skirmish draws its terrain, sidebar
      and voxels from the archives.
51. **The splash's source line without the commit** (phase 4, owner
    2026-12-11). `build.rs` (`source_location`, marked hook): a release
    build made with `VERA20K_COMMIT` (the Windows workflow sets it) named
    `github.com/YuriPlanet/vera20k/tree/<40-hex commit>` in the startup
    splash's licence line, which ran long; the line now names the
    repository alone. `--version` still reports the commit
    (`VERA20K_BUILD_COMMIT`). Since upstream v0.5.0 the splash is in
    vera20k-app-leaf, so `src/app_leaf_build.rs` (`source_location`, marked
    hook) names the repository alone too (RA2 HD 1.1.1).
    `ra2hd/packaging/check_windows_exe.sh`, which `build_full.sh` and
    `build_release.sh` run, refuses a Windows program that still carries
    the commit link, so an older workflow download cannot go into a new
    package.
52. **HD pictures of the numbered turrets** (2026-12-21), mod data only.
    The Prism Tank `SREF` (`IsChargeTurret=`, `TurretCount=4`) turned to
    its voxels from each shot until it had recharged, and the IFV `FV` with
    a passenger that changes its turret: `convert_voxels.py` converted
    `<stem>tur.vxl` alone, and `hd_units::turret_pictures` draws the whole
    unit from voxels while its current turret has no picture. It now
    converts `SREFTUR1`-`3` and `FVTUR1`-`3` too, which RA2 HD had drawn
    (`hd-packs/allied-{sref,fv}-vxl/owner-r3`): 12 files, put into the packed
    mod's `hd_art/pack/voxels.mix` with `pack_mix.py --base`. v1.0.0's mod
    volumes `.001` and `.004` were replaced with them (2026-12-21; `.002` and
    `.003` came out byte-identical), and v1.1.1 carries that
    archive as `RA2HD-1.1.1-HD-Hotfix.zip` for a mod already installed. In both editions no other type with
    `TechLevel` 0 or more lacks a picture of its body, guns or
    `NoSpawnAlt` body.
    Check: a match where a Prism Tank fires logs no
    "HD art: no picture of SREFTUR"; a capture right after the shot.

53. **The wide campaign loading page in HD** (v0.5.4 sync, owner's ToDo
    item 1). Upstream's wide mission page (`CampaignWideLayout`: briefing on
    the left, picture on the right, VERA's progress bar along the bottom,
    in its own colours) is on by default here, and drawn from the HD
    pack's page, progress housing and fill at up to 4x where upstream
    composes it from the 800x600 originals. It covers windows from 3:2 to
    16:9 (upstream 16:9 alone), so 16:10 too: the page keeps its 1067
    columns and grows from 600 to 720 rows, half the extra rows above and
    half below, where only the grid shows. A window outside that range, or
    a page the layout cannot place, falls back to topic 36's page.
    Code: `render/loading_screen_chrome/ra2hd_wide_hd.rs`. Hooks:
    `render/loading_screen_chrome.rs`, `.../wide_campaign.rs` (the rows),
    `render/chrome_atlas.rs` (`pack_chrome_pieces`),
    `app/loading/{pump,render}.rs`, `app/loading/render/widescreen.rs`,
    `app/persistence/options_profile.rs` (the default).
    Check: tests `ra2hd_wide_hd`, `wide_campaign`; a campaign loading
    capture at 1920x1080 and 1920x1200.

54. **HD text or the original font** (v0.5.4 sync, owner's ToDo item 2).
    With HD art on, HD text (topic 12) covered upstream's `Font=` choice.
    `[VERA] RA2HDText=` (Options: General, and the main menu's Experimental
    page; on by default) turns it off, and the HD interface then draws in
    `Font=`: GAME.FNT's pixels, or Noto. Installs from before keep HD text.
    The build icons' names (topic 21) and the result banner (topic 18) are
    lettered into their pictures and do not change.
    Hooks: `app/frame.rs`, `app/renderer_state.rs`, `render/bit_font.rs`,
    `app/persistence/options_profile.rs`, `ui/main_menu_dialogs/options.rs`,
    `options/shell/launcher_pages.rs`, `i18n/ra2hd_trainer.*.ini`.
    Check: test `ra2hd_text_is_on_by_default_and_round_trips`.

55. **Vehicles stay HD on slopes and in crowds** (owner 2026-12-30).
    Upstream draws a vehicle on a slope from a picture made tilted for it
    (`render/hd_tilt.rs`) and, until that is made, the level picture leaned.
    Two things kept units on their level pictures or on voxels:
    - `render/hd_voxel.rs` `look_for_demand`: tilts asked for in the match's
      opening, when no reader thread runs yet, were marked as asked and
      dropped for the whole match. The reader now starts for them. A leaned
      level picture also lost its lower edge on some slopes.
    - `render/picture_stream.rs`: a body's file is read whole, 32 headings,
      so some 40 models on screen filled the 512 MiB of vehicle pages
      (`PAGE_BUDGET`, now 1024 MiB, taken as it is needed) and the rest
      found no room while the crowd stood there. A drawn frame that finds
      every page in use now takes the place of one undrawn for 120 hooks
      (`undrawn`), and for the next 600 only drawn frames are read.
    A vehicle without a picture in the mod (HOWI, not in play) stays a
    voxel. A new model or turret shows as a voxel for one or two frames the
    first time it is drawn after the opening, as upstream's does.
    Check: tests `picture_stream`; a map with every ground vehicle on slope
    cells: 49 of 51 bodies tilted (before, none), the others being HOWI and
    a Mirage Tank standing as a tree.

56. **Aircraft keep their HD picture while they bank and pitch** (owner
    2026-12-31; idea from jhaizhou-ops/ra2-hd, GPL-3.0, which draws the
    level picture unleaned). An airframe tilted by its flight fell back to
    the voxel. `presentation/instances/units.rs` now leans the level picture
    by the flight's tilt (`hd_units.rs` `flight_affine`), as a vehicle's
    leans until its slope picture is made (topic 55); a helicopter's rotors
    lean with it. Stock YR rules give
    every `Fly` aircraft `PitchAngle=0` and no bank, so nothing changes
    there; it shows with rules that set them.
    Check: test `a_banking_aircraft_leans_its_level_picture`; a map giving
    ORCA `PitchAngle=20`, `RollAngle=30`.
57. **Smooth shadows** (owner 2026-12-31; from jhaizhou-ops/ra2-hd,
    GPL-3.0). Zoomed in with HD art on, a shadow's stencil is drawn along
    the outline marching squares gives its pixels (`marching_cover` in
    `sprite_source.wgsl`, `voxel_marching_cover` in
    `sprite_voxel_shader.wgsl`) instead of in whole game pixels.
    `update_match_camera` passes the switch as camera flag 2, from
    `hd_art::twins_on`; off, every shader draws as upstream's.
    Check: test `smooth_shadows_run_between_their_pixels_centres` (GPU).
58. **Smooth shroud and fog** (owner 2026-12-31; from jhaizhou-ops/ra2-hd,
    GPL-3.0). Under the same switch (`ShroudBuffer::set_smooth_a`) the world
    shaders read the shroud's plane interpolated between its pixels'
    centres. A pixel's light is then its neighbours' too, so kept ground
    (`KeptPlane`, `terrain_picture.rs`) is compared one pixel wider and
    redrawn when the switch changes.
    Check: the `shroud` tests; a capture at zoom 250 of a start's edge.

59. **Smooth lines** (owner 2026-12-31; from jhaizhou-ops/ra2-hd,
    GPL-3.0). Under the same switch
    (`TerrainDrawRenderer::set_smooth_surface_lines`) lasers, bolts and line
    trails are drawn along their ideal line, and particle points as discs,
    at the window's pixels: each store carries its line, and the shader takes the
    share of a target pixel it covers (`coverage` in
    `terrain_surface_lines.wgsl`). Off, each store fills its block as
    upstream's. A whole zoom (topic 4) draws at 1 or above
    also when the view is zoomed out, so lines are softened there too.
    A store goes under the block its ideal line passes through
    (`ideal_pixel`), since a walk clipped at the view's edge can start a
    pixel off it.
    Order, rally and range lines are another shader
    (`surface_strokes.wgsl`) and stay in whole game pixels, as in the
    source.
    Check: tests `smooth_line`; a capture at zoom 200 of prism tanks
    firing. With HD art off, captures are the same bytes as before.

    Tried from the same source and not taken: refreshing fog and radar only
    when the viewer's own plane changed. Comparing the planes made the
    world copy cost about 100 us in place of 18, to save a cell walk of
    25 us that most pictures still needed (dense map, 2560x1600; match
    digests identical). Upstream already skips the redraw when the walk
    finds nothing new.

## Syncing with upstream

`tools/ra2hd/sync_upstream.sh` does the routine part. The fork takes
upstream's release tags only (`vX.Y.Z`, about every two to three days),
never `upstream/main` between them (owner decision, 2026-12-04): sync when a
new release is out. The last sync before this rule brought v0.4.5+51
(untagged); the first under it (2026-12-05) took v0.4.7, which had come
out the same day as v0.4.6 and contains it. v0.4.7 needed
`texture_binding_view_dimension` in the fork's `TextureDescriptor`s and a
three-axis building turret offset in `hd_building_guns.rs`. Known upstream
fault at v0.4.7, not the fork's: a single-player scenario in RA2 Mode
panics in `rules/native_processing/ra2_base_defense.rs` (the map pass has
no Projectile family); RA2 skirmish is unaffected, so RA2 Mode checks use
a skirmish spawn until upstream fixes it.

The v0.5.0 sync (2026-12-13) was done on `main` itself, by the script's
steps run by hand (owner's choice that day), and was far larger than a
routine one: v0.4.8 and v0.4.9 had been skipped, upstream had split its
one crate into 47 (`src/app/*_layer`, `src/app/leaf`, the `sim` crates),
moved the simulation to a hot entity store and dropped config.toml for
`[Paths]` in VERA.INI. See "History". What a sync after a split like
that needs beyond the conflicts:

- A fork file compiles in the crate whose `lib.rs` declares it, and a
  crate calls only crates below it (leaf, match, services, input,
  presentation, menus, frontend, online, the client root). A fork file
  whose hooks sit in two layers is split by layer (topic 29).
- What another crate calls is `pub`, not `pub(crate)`.
- Test modules carry their crate's group: `python -m tools.group_tests
  tag`, then `check`.
- The fork's tests are in many crates now: `--check` runs them with
  `--workspace --no-fail-fast`. The whole suite (`python -m
  tools.cargo_run -- test --workspace --lib --no-fail-fast`, about two
  minutes) is worth running too: at this sync it found what the fork's
  list could not, upstream's pooled-plan tests failing under the
  `debug-tools` feature the trainer used to turn on.
- Read what upstream's features mean again: one the fork turns on may
  have gained a cost (topic 29's `debug-tools`).

1. `tools/ra2hd/sync_upstream.sh` checks the tree is clean, enables
   `git rerere` (git then replays a conflict resolution it has seen
   before), fetches `upstream` with its tags, picks the newest release tag on
   `upstream/main` (stopping if the fork already has it), lists the upstream
   PRs that touch fork files, and merges that tag into a new branch
   `ra2hd/sync-<date>` cut from the current branch (`RA2HD_FORK` to pick
   another); the merge message names the tag. The fork's `README.md`
   (Simplified Chinese, the front page) and `README.en.md` (English) are
   kept as they are and upstream's translated READMEs, `README.zh-CN.md`
   and (since v0.5.4) `docs/readme/` among them, stay deleted, whatever upstream changed in them (owner,
   2026-12-10). We merge rather than rebase: one resolution per sync
   instead of one per fork commit per sync, and the fork's commits keep
   their hashes.
2. If it stops on conflicts, resolve them (below), `git add` the files and
   `git commit` (keep the generated merge message).
3. `tools/ra2hd/sync_upstream.sh --check` builds, runs the fork's tests and
   the fidelity check, and writes captures to compare with the last sync's.
4. When the check passes and the captures look right, fast-forward:
   `git switch <branch> && git merge --ff-only ra2hd/sync-<date>`. Then
   rebuild the bench package if it is to be shipped.

### Resolving a conflict

- **Upstream's structure wins.** Take upstream's side of the hunk first,
  then re-apply our intent (this file's topic entry) to the new code. Do
  not keep our old version of upstream code: it reverts upstream's fix.
- **Simulation files: upstream only.** If a conflict is in simulation code,
  our side is a mistake; take upstream's.
- **Counts and lists** (architecture guards, option arrays, i18n keys):
  take upstream's list and add our entries again; rerun the guard test,
  which prints the count it expects.
- **Renames and moves**: git follows most (upstream moved `docs/*.md` to
  `docs/en/`); when it does not, apply our hunk to the new path.
- When a resolution is not obvious, look at the upstream PR that changed
  the lines (`git log upstream/main -L<start>,<end>:<file>`) to learn what it
  was for before choosing.

### Same fix on both sides

Upstream may fix what we fixed (an atlas hitch, a memory peak, a pacing
problem), often differently.

- `sync_upstream.sh` lists upstream PRs whose titles or files overlap a
  topic. Read those before resolving.
- If upstream's fix covers ours: take upstream's, delete our code for it
  (revert that part of our topic), and run our topic's check. If the check
  passes, the fork just got smaller. Note it under "History" below.
- If it covers part: take upstream's, keep only the part it lacks, as a
  smaller hook.
- If both fixes would apply (a double fix): keep upstream's, drop ours,
  measure. Never stack two fixes for one problem.
- Examples from the first sync (2026-12-04):
  - `mip_chain`: upstream allocated the chain once (memory), topic 1 had
    made its rows parallel (time). Both apply to one function, so the
    merge keeps upstream's allocation with our parallel rows.
  - Picture decoding: upstream decodes an atlas refresh's picture files in
    groups (`PICTURE_DECODE_CHUNK_BYTES`), but the bound is set only on
    Android; on desktop it is one group, as before. Topic 1 moves that
    decoding to the raster job off the main thread, so the fork keeps its
    raster job and upstream's grouping is unused here. If the fork ever
    ships on Android, the raster job must take the groups.
  - `pack_picture_pages` became a lazy iterator upstream (one page's
    texels at a time). The upload chains our packed pages before it
    without collecting; the raster job, which needs all pages for their
    mips, collects it.

### Checks after each sync

- `cargo build --release` and the fork's tests (the script's list). A
  failing test may be upstream's own: run it on a clean `upstream/main`
  worktree (`git worktree add --detach <dir> upstream/main`). Only failures
  upstream does not have, or failure lists that name fork files, are ours.
  At the first sync upstream itself failed five `architecture_guards`
  ratchets (in LAN/WOL services, room INIs, sim and rules files), and the
  fork's run listed exactly the same entries.
- Fidelity: the dense scene (seed 1700) to frame 3100 with and without
  the HD mod, `VERA20K_PARITY_DIGEST` written each tick; the two digests
  must be byte-identical. A difference means the fork touched the
  simulation, or the mod changes the game.
- Captures: the sign-off views at the same frames, HD and retail, compared
  with the previous sync's. Upstream's own rendering changes show here
  too: read them, do not just accept them.

## History

- 2026-12-02: fork base `66332f619` (upstream PR #5582).
- 2026-12-04: phase-1 work committed as topics 1-6 and 8 above (three
  formatting-only file changes dropped first); first sync with upstream
  (`c2491ea98`, PR #5666, 68 merges since the base): 8 conflicting files,
  about 220 lines, plus two build fixes (the profile's array length and
  the lazy page iterator). Fidelity held (HD and no-HD digests identical
  over 3100 ticks; they differ from before the sync because upstream
  changed the AI and rules).
- 2026-12-04 (second sync, start of phase 2): upstream `e73167f97` (PR
  #5676, 20 merges since the first sync) merged cleanly, no conflicts. The
  upstream PRs that touched fork files were about replays, library checks
  and online INI caching; none overlaps a topic. Fork tests passed;
  fidelity held over 3100 ticks. Captures differ from the phase-1 sign-off
  by about as much in retail as in HD (upstream changed the AI, so the
  battle differs); the HD views were read and look right. From this sync
  on, `--check` keeps its captures in the runs folder for the next compare.
- 2026-12-13 (v0.5.0, `main` itself; v0.4.8 and v0.4.9 skipped): 1315
  upstream commits, the workspace split into 47 crates, the hot entity
  store, config.toml dropped for VERA.INI's `[Paths]`. 97 conflicting
  code files (192 hunks) plus the READMEs; then the port to the new
  crates (visibility, the trainer's client split by layer, the trainer's
  simulation code on the hot store, the first settings and the packaging
  scripts on VERA.INI, test groups, guard pins).
  - Upstream covers, fork code deleted: the HD glyph raster and pen
    (topic 12, #5762), the gun pictures of topic 47 (#5645, #5660), the
    gunless helicopter arm and the fork's airframe lookup of topic 48
    (#5660, #5661; the rotors stay), topic 26's box cutting the text
    under it (#5725), the whole-page doubling and render-thread
    composing in `hd_terrain.rs` (#5729).
  - Lost: topic 10's first-frame ease to the 900-pixel view (#5730
    removed what it hooked). Changed: HD art turned on in a match no
    longer waits on the first zoomed frame (topic 27); Game Options'
    link to the trainer's page draws as an on-page button and only in a
    solo match's pause menu; the trainer no longer turns `debug-tools`
    on (topic 29).
  - The critic's findings, fixed in the merge: the trainer and VERA's
    Cheat Panel service both wrote the debug context, so every sustained
    switch, protection and a loaded save's trainer state were cleared the
    next frame (a hidden run showed it: Invincible on at frame 150, off at
    the probe of frame 400); the full edition over a 1.0.0 data folder
    lost the HD mod, because naming the bundled game folder first stopped
    upstream's config.toml import (`use_bundled_game` now goes through
    upstream's `select_game_folder` while that import is pending); the
    first trainer command dropped the game's replay; the master switch
    off reset VERA's own cheats.
  - Checked on a Mac: `cargo check` of the workspace, `tools.group_tests
    check`, and the whole library suite, 11940 passed, 0 failed, 956
    ignored (those need the retail game or a GPU). With the 1.0.0 full
    edition's game folder and mod (hidden runs of the `fast` build):
    fidelity identical over 3100 ticks, HD mod on and off; the six
    captures (three bases, HD and retail, 178%) read and look right; a
    scripted trainer run in a skirmish (credits, invincible, full power,
    fast units, minimum credits, protect, reset: each holds until Reset)
    and in ALL01UMD (refused while the mission's opening locks input,
    then credits and invincible hold); `--replay-verify` of the trainer
    skirmish's replay (seven trainer commands, 1101 ticks; played without
    the mod, whose art.ini the standalone check does not load); a save
    and its load put the trainer's state back; the main menu's shell
    captures, 4:3 and wide. The full edition's app (`build_app.sh
    --no-build --no-mod` with the `fast` program, then the game, the
    packed mod and the movies as `build_full.sh` places them), started on
    a copy of a 1.0.0 data folder: config.toml imported, `[Paths]` names
    the bundled game and the mod, the mod link follows the app, the
    picker starts, and the game copy plays the opening movies and reaches
    the main menu with the mod, its zh-CN text and the 136 HD movies
    found. The owner then played a campaign mission and a skirmish game
    by hand in that app: both fine, and no difference seen from topic
    10's lost ease. Not run: the 1.0.0 program for a speed comparison,
    the trainer with VERA's cheats on, a 1.0.0 save in this build, the
    Windows scripts and package.
  - After that play, in the same merge: VERA's own cheats hidden (topic
    29), and the version 1.1.0 (topic 45: `ra2hd_app::VERSION` and the
    splash's `BUILD_STAMP`). The whole library suite again, 11940
    passed, 0 failed, 956 ignored; shell captures of the Options pages
    and the skirmish Game Options box show no cheat box and no gap.
  - The 1.1.0 release (2026-12-13): programs only. The v1.0.0 release's
    mod and movie volumes were downloaded and their hashes checked; the
    mod is byte for byte the full edition's without the three files taken
    from the game (art.ini, artmd.ini, the reference palette), the movie
    pack the same files. With them unpacked beside the 1.1.0 app as the
    public edition lays them out, on a copy of a 1.0.0 data folder: the
    config.toml import, the mod link moved to `RA2HD-Mod`, the art
    additions over the game's own art.ini (665 sections in Red Alert 2
    Mode, 888 in Yuri's Revenge), the 136 HD movies and the zh-CN text
    found, the main menu reached, no error in the log; a hidden skirmish
    with that mod draws HD art, and fidelity is identical over 3100
    ticks with it on and off. So the release notes
    (`ra2hd/docs/release-notes-v1.1.0.md`) and the READMEs link to
    v1.0.0's volumes. New with it: `--programs-only`, `RA2HD.cmd`'s
    upgrade step and its check in the Windows workflow (topic 44), and
    `build_app.sh --no-mod` no longer reads the mod's path.
  - 1.1.0's programs are built with upstream's `shipping` profile, no
    longer `--release` (owner's question, 2026-12-13): `build_app.sh`
    with fat LTO, the Windows workflow with thin LTO, as upstream's
    Release workflow builds for Windows. Measured on the Mac, the dense
    scene to frame 4500, hidden at 2560x1600, HD art on, three runs
    each, medians: `fast` 0.456 ms a tick and 4.36 ms a frame,
    `--release` 0.417 and 4.16, `shipping` 0.385 and 3.84 (8% under
    `--release`); the three runs of each do not overlap the others'.
    The per-tick digests of the `shipping`, `--release` and `fast`
    programs are the same over 3100 ticks. Not measured on Windows.
  - The 1.1.1 release (2026-12-17): fixes from a code review (the
    trainer's replay ending, the 4x canvas rule, the zoom refit on the
    HD switch, the uncapped loop's gaps, near-4:3 skirmish pages, the
    Windows C runtime linked statically, the Windows scripts' moved
    package and paths, the browser build), the splash's source line
    without the commit (topic 51), and `VERSION` 1.1.1. Programs only,
    as 1.1.0: the notes (`ra2hd/docs/release-notes-v1.1.1.md`) link to
    v1.0.0's volumes. The whole library suite, 11953 passed, 0 failed,
    956 ignored; the owner tested the Windows full edition with the
    workflow's program before the release.
- 2026-12-31 (v0.5.4, on `claude/zealous-johnson-04jadg`; v0.5.1 to
  v0.5.3 skipped): 1009 upstream commits, 59 conflicting code files (136
  hunks) plus the READMEs.
  - Upstream covers, fork code deleted: health bars scaled with the zoom,
    the camera's sub-pixel shift (topic 5), building guns' pictures
    (topic 7), HD units on slopes (#6734, #6853). `OriginalAI` is gone
    upstream (#6706, the opponent is picked per player), so the first
    settings no longer write it (topic 44).
  - New with it: topics 53 and 54, the "Allow cheat codes" box kept out of
    the play profiles, and VERA's cheats and the trainer made one tool
    under the trainer's switch (topic 29).
  - Compiled and checked on the owner's Mac (Rust 1.101): the trainer's
    recording made upstream's (topic 29), topic 55, and `VERSION` 1.2.0.
    The whole library suite, 15596 passed, 0 failed, 1068 ignored. The
    parity digests of 3100 ticks are the same with HD art on and off.
    Looked at in captures: three bases, building guns, vehicles on slopes,
    the campaign loading page at 16:9 and 16:10, the bar's Cheat Panel
    button and the panel's RA2 HD tab in both languages, HD Font off, zooms
    0.8 and 0.25. `run_trainer.sh` with `MasterSwitch:0`: every effect
    ends, a save's load brings its own back; `--replay-verify` passes on
    the log the first cheat closed. Helicopters in flight: HD, the
    rotor at another angle each frame. `campaign-sov1-loading-first-frame`
    still fails as in topic 33.
  - A review of the whole fork diff before packaging found and fixed: far
    zoom-outs composed at up to eleven times the window (`WholeZoom`, now
    at most twice), HD art flashing to 1x while the wheel eased below 1
    (`hd_art::note_whole_zoom`), no HD copy at sidebar scales 5 and 7,
    cameo names and the skirmish menu not following the HD switch, a
    refused or idle trainer command ending the recording, the panel's money
    target cut to 10 million, motion smoothing off after a pause with VSync
    off, Kratos numbers and radar coverage at the frame's scale under a
    whole zoom, campaign movie waits in a network campaign, and
    `Terrain` missing from every package (topic 9).
- 2026-12-31: the Cheat Panel's switch on the bar in place of its button
  on the battlefield (topic 29).
- 2026-12-31: topics 56 to 59, ideas and code from jhaizhou-ops/ra2-hd
  (also based on v0.5.4, GPL-3.0; its art is not under the GPL and none of
  it is used here).
- 2026-12-31: `VERSION` 1.2.1, for full packages with topics 56 to 59 and
  the bar's Cheat Panel switch.
- 2026-12-31: a second full scan before 1.2.1. Fixed: main menu buttons at
  1x until after a match (topic 17), build icons' names in the old language
  after a change in a match (topic 21), HD banner and icon names with a
  letter the font lacks, a map drag ended over a trainer button holding the
  mouse, trainer buttons under the per-factory queues and the unit panel,
  healed buildings that kept their damaged look, a failed HD movie decoder
  freezing the picture, a new map's picture not made next, thin line pieces
  at the view's edge, slow grouping of many lines, rotors beside a leaned
  body, the shader compiler missing from the Windows packages, the RA2
  logo's top cut on a 32:9 screen, and Yuri's scene after a `-ra2` start.
  Also upstream's map picture run, which drew nothing on macOS 27: AppKit
  has no arrow cursor in a process without an application, and the run
  panicked on it (`app/input/mac_pointer.rs`, `set_system_arrow`).
- 2026-12-31: a new macOS data folder starts with `Ares=Off`, as the Windows
  packages do (`util/ra2hd_app.rs`, `FIRST_SETTINGS`; owner): `Auto` turned
  Ares on where the game folder holds ares.mix, as the full edition's does,
  so the two systems played by different rules. A settings file already
  there is left as it is.
- The 1.2.1 release (2026-12-31): programs only, as 1.1.1; the notes are
  `ra2hd/docs/release-notes-v1.2.1.md`. v1.0.0's mod volumes `.001` and
  `.004` were replaced again (owner): `hd_art/pack/sidebar.mix` and
  `hd_art/ui/trainer/*.mix` gained the Cheat Panel's icon and lost nothing;
  `.002` and `.003` came out byte-identical. A campaign and a skirmish save
  of 1.1.1, converted, play on in 1.2.1. 1.2.0 was a full package for the
  owner only.
