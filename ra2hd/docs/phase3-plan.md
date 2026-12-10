# Phase 3: campaigns on the VERA20K fork

Status: planned 2026-12-08, after phase 2 was accepted
(`docs/phase2-plan.md`, "Phase 2 result"). First step: the trainer (W0),
then the campaign work, mission by mission, each step tested by the owner
before the next.

W0 done 2026-12-08: the trainer is committed on `ra2hd/phase1`
(`7df9e2f6e`, README topic 29); evidence in
`phase3/work/W0-verification.md`. The owner kept it and moved on to W1.
Owner follow-ups the same day: Full Power adds 100,000 power as the
Electron trainer (`e7d10631f`); a group's buttons pop up above its tab and
the tab closes them again (`07e1e4bc4`).

W1 done 2026-12-08 (`5cd2d1642`, README topic 30): with the trainer on, the
campaign page lists every campaign and single mission; hidden runs write a
trigger log and end at the outcome. Tools: `phase3/tools/run_mission.sh`
(one mission by name, difficulty, trainer steps), `sweep_missions.sh` (all
40), `mission_checklists.py` (the checklists in
`phase3/work/W1-checklists.md`, with the Electron app's notes from
`phase3/work/electron-mission-notes.md`). The trainer switch is also on the
main menu's Options > Experimental page (`164ca3d7d`). The W1 sweep won
all 40 missions through the trainer (`phase3/work/sweep-w1-normal.txt`).
Package: `~/Desktop/RA2HD.app` and `~/Desktop/RA2HD-Phase3-20261208.zip`
(the Windows source package) at `164ca3d7d`. Next: W4 from TRN01T, after
the owner's test of the trainer pop-up and the mission list.

W4 started 2026-12-08: TRN01T and TRN02T play to a win and to their main
loss by mouse-order routes (`phase3/work/w4/routes/`), with no unhandled
action, no movies (none in either map) and HD/no-HD trigger logs
byte-identical; record in `phase3/work/W4-training.md`. Fixes: the launch
ends once (`8b16a511f`, topic 30), retail RA2 maps flash their cameos
(`ffae94a7d`, topic 31), route test steps (`47a01938f`, topic 29). W2 first
pass (art only, mod shell pack): HD loading pages for all 40 missions,
HD title strip and progress bar, HD campaign page and emblems
(`phase3/work/W2-screens.md`). Not packaged yet. Next: the owner plays
both training missions; then ALL01T with the score screen.

W4 RA2 campaigns 2026-12-09: all 12 Allied missions
(`phase3/work/W4-allied.md`) and all 12 Soviet missions
(`phase3/work/W4-soviet.md`) play to a win and to their main loss by
routes, with the movies listed and HD/no-HD trigger logs identical; no
unhandled action. Fixes on the way: fast unit production waits at a busy
exit (`dab3934eb`), the trainer reaches every house the player commands
(`1465dc502`), protection spares crushed victims (`7727bd0a1`), route
steps for a house's objects, indexed selection and clicks that land on
the target (`81395f2b6`, `563ffcba0`, `64fb70d3e`, `a7f359b1f`), finished
buildings placed by the Construction Yard (`91dc23053`). Open for the
owner: ALL11T's Harriers are not built after the Chronosphere; ALL06U's
Pentagon loss trigger is disabled in the map; SOV06T can be won before
the Korean fleet arrives; SOV10T's `WCD Captured` bonus cannot fire
(GAWEAT is not capturable in rules.ini). Next: the YR
missions from ALL01UMD. Not packaged since `164ca3d7d`.

W4 YR campaign 2026-12-09: all 14 missions (`phase3/work/W4-yr.md`) play
to a win and to their main loss by routes, with the movies listed; every
checklist row in `phase3/work/W1-checklists.md` is ticked (owner play
pending). HD/no-HD trigger logs are identical on 12; on ALL06UMD and
ALL07SMD both runs win through the same chain and movies, but an attack
click on a moving unit finds it under the pointer in one run and not in
the other (the picker tests the drawn art, HD or retail), so the fights
run differently from there. Unhandled actions: mostly ones with nothing
to act on (a tag on no object, a house with no objects, a reinforcement on
a cell a route building covers, a reveal after the trainer's); on SOV03UMD
eleven of twelve initiate reinforcements next to Bio Reactors are refused
by the engine's leave-through-a-building path (not checked against
retail). Fixes on
the way, all in the route harness: route steps for a house's nearest
building, object or unit, force-fire, `PlaceAt`, attack kinds anchored on
a cell, clicks outside the tactical view skipped, no selection of objects
in limbo (`2c208ad76`, `ac2ce8b26`, `99ecc8472`, `b7a7d8014`, `a09c6ccac`,
`4acb344e3`, `0b7e6c77e`, `95ab12d94`, `67e3c2bf4`, `ea6abd4ee`,
`53a740d8f`, `a832add50`, `a86940776`). Engine findings for the owner,
not changed: in SOV01UMD the units the given Naval Yard finishes stay
"done" in the yard (no placement is tried); naval and hover units given
an attack order on a far target stay where they are (a plain move
works); the picker difference above.

W5 campaign-only art 2026-12-09 (`phase3/work/W5-campaign-art.md`):
RA2 HD's campaign folders (the Golden Gate, time machines, Einstein's
lab, Yuri's castle, the Hollywood Bowl, mission fences, flags and
scenery) are converted into the mod by `convert_theaters.py --campaign`
(158 pictures at 2x, 160 at 4x, 65 new `Picture=` sections), and the 15
voxel families RA2 HD tagged with another theater than temperate
(campaign ships, the cargo plane, civilian cars) by `convert_voxels.py
--append`. Inventory tool: `phase3/tools/inventory_campaigns.py`. Left
retail: 18 rows RA2 HD has no art for. Checked in fresh 2x captures;
4x not captured. Not packaged since `164ca3d7d`.

W2 rest and W3 done 2026-12-09: the HD difficulty slider (`3fb791e07`,
topic 32), YR briefings around the projection (`8acf296b8`, topic 33),
the mission browser with per-difficulty completion (`ae4ec572d`, topic
34; record `phase3/work/W2-screens.md`), and the HD movie pack over the
Bink movies (`381c18b80`, `38d4c420a`, topic 35): full-screen films and
radar transmissions, AVFoundation on macOS and Media Foundation on
Windows (compile-checked only), the original sound, subtitles and timing,
an Options switch, the pack found in `RA2HD-Movies` beside the program.
The Electron app's subtitle tracks were not needed: VERA plays the
retail movies' own subtitles. Captures in `phase3/work/captures/w3-movies/`.
Left: the 4:3 score page's HD backdrop, W6 saves. Guard pins for topics
32-34 came late (`19e0b51cf`).

Owner round 2026-12-09 evening: banner (`b8081bd01`), lunar/snow bunker
buildups (`4d44544eb`), wide loading pages (`53cbe76af`, topic 36), New
Campaign back to the emblems and the Electron-style browser (`e0cfbd1be`);
art: fountain basin and Grinder shadows; W6 mid-mission save and load
checked through to the next mission. Records `phase3/work/W2-screens.md`,
`W5-campaign-art.md`. Left: the 4:3 score page's HD backdrop.

Owner round 2026-12-09 night (three videos): trainer All Technology on
every side (`952801900`, topic 37), browser rows scaled from the first
frame (`042287f50`, 38), campaign speed one notch below 90
(`a40c9c640`, 39), shared cameos named by their buildable type
(`4ced59a11`, topic 21); art: the Grinder's temperate file, a shadow pass
over every animated building, the fountain's frames 8-9, the Yuri bust's
HD head. Mission questions kept retail (ALL06U, SOV05UMD Dreadnoughts,
SOV06T, SOV10T; SOV03UMD noted): `W4-allied.md`, `W4-yr.md`,
`W4-soviet.md`, "Owner checks". Left: the 4:3 score page's HD backdrop.

Owner round 2026-12-09 late night: the Grinder and the names confirmed
fixed. All Technology's building tab lacked Yuri's buildings: civilian
types filled retail's 75-record strip first; the trainer's CanBuild now
refuses types no side's factory builds (`34148ab80`, topic 37). The
White House fountain still wobbled (ALL02UMD): `steady_fountain.py` v3
holds frame 0's basin, pedestal and shadow in every frame and levels the
water (W5-campaign-art.md). Packaged at `34148ab80`.

Owner round 2026-12-10: the fountain's base fixed; one water frame still
jumped (frames 8-9 cross-faded now). All Technology hides types without a
cameo of their own (`dc0affed3`, topic 37).

2026-12-10 afternoon: the 4:3 skirmish score page draws HD backdrops
(Allied, Soviet, Yuri; RA2 and YR): eight topic-17 shell pictures from
RA2 HD's widescreen score pictures, cropped to 612x548, retail's frame at
2x, the dimmed copies at retail's per-channel ratio
(`phase3/tools/compose_score_43.py`, W2-screens.md). The campaign score
backdrop needed nothing (RA2 HD's is retail's). The 4x campaign art was
checked in captures and file by file (W5-campaign-art.md). The owner
confirmed Windows play and a full campaign run. No plan item is left.

## Goal

The Red Alert 2 and Yuri's Revenge campaigns playable start to finish in
the finished HD game: 12 Allied, 12 Soviet and 2 training missions in RA2,
7 Allied and 7 Soviet in YR (40 maps). Each mission keeps the original
behaviour and HD art. Mission selection, difficulty, loading, briefing,
score, saves and movies come up to RA2 HD's level: its HD screens and
backgrounds, KingsZNHONE's HD movies, and the HD radar transmissions.

Before the campaigns, a built-in trainer (owner, 2026-12-08), so each
mission can be tested quickly.

## Owner decisions (2026-12-08)

- **Trainer first**: the union of RA2 HD's Electron trainer and VERA20K's
  own debug trainer (`src/sim/cheats.rs`), plus an instant win, reusing
  VERA20K's code and functions wherever they fit. A mission won with the
  trainer still unlocks the next one. Its buttons sit in the bottom command bar, drawn in
  that bar's style with matching icons, instead of the Electron app's
  HTML toolbar. The trainer changes the game state; this is the fork's one
  allowed change to the simulation (phase 2 had moved the trainer to phase
  4 on the presentation-only rule). With the trainer off, the game must
  stay exactly as it was.
- **Reference: the Electron app** (`/Users/Aone/RA2remaster/ra2-hd`). Use
  it for the trainer, the mission selection, loading and score screens,
  HD backgrounds, KingsZNHONE's HD movies, the HD radar transmissions,
  and its mission scripts. Every RA2 and YR mission there has been played
  to a win.
- **Work order**: trainer, owner's test, then the campaign step by step.

## What we know

### VERA20K today

- **Skirmish cheat codes** (every build): VERA.INI `[VERA]
  SkirmishCheats=`, Skirmish → Game Options "Allow cheat codes". Enter
  opens chat, then `/money N`, `/spysat`, `/spawn ID N`, `/rhino N`,
  `/help` (`src/app/input/chat.rs`, sim `src/sim/skirmish_cheats.rs`,
  `docs/en/skirmish-cheats.md`).
  - Applied between frames and recorded in the replay as
    `RecordedServiceInput::Cheat` (`src/sim/replay.rs`). So they are
    deterministic and play back, but they are not lockstep commands.
  - Refused in lockstep sessions, on campaign rules, and for observers,
    defeated or computer houses.
- **Debug trainer** (`debug-tools` Cargo feature, off in shipping builds;
  sim side `src/sim/cheats.rs`).
  - Toggles: infinite money and money target, infinite power, instant
    build, invincible, damage scale, reveal map, all technology, tech
    boost, build anywhere.
  - One-shots: heal all, veteran all, superweapons ready.
  - Applied at the master frame. It is driven only from the telemetry web
    dashboard, mutates the sim directly and stops the replay recording.
    Allowed in campaign and skirmish.
- **Win and lose**:
  - Trigger actions 1/2, 67/68 (Announce Win/Lose) and 69.
  - Dev helper `Simulation::dev_trigger_current_house_outcome`
    (`src/sim/world/house_defeat.rs`, `dev-overlays`) fires 67/68 for the
    current house. Only shell captures call it today.
- **Ctrl+Shift dev chord** (`dev-overlays`, a default feature, so in
  RA2HD.app): quicksave/load, reveal (presentation-only fog off without
  `debug-tools`), debug pause and frame step, debug speed `=`/`-`,
  overlays.
- **Bottom command bar**:
  - Code: `src/ui/sidebar/command_bar.rs`,
    `src/render/sidebar_chrome_command_bar.rs`,
    `src/app/presentation/sidebar_command_bar.rs`,
    `src/app/input/command_bar_input.rs`.
  - It has 11 fixed retail commands from `UIMD.INI [AdvancedCommandBar]`,
    with art `Button00`-`10.SHP` from the side archives; HD art replaces
    each piece at 4x through the sidebar pack.
  - The 11 slots are fixed-size arrays across upstream files. Trainer
    buttons therefore belong in a fork-owned part of the bar, not in
    those arrays. `veraui.ini` `Type=Button`/`Row` parts and new
    `HotkeyCommand`s are a way in.
- **Campaign launch**:
  - From the menu: Single Player → New Campaign.
  - Direct: `-SPAWN` with `IsSinglePlayer=Yes`, `Scenario=`, `Side=`,
    `CampaignID=`, difficulty (`src/app/frontend/cncnet_spawn.rs`).
- **Campaign status**: phase 0 loaded all 40 missions and ran each about
  50 s with no crash. Upstream lists the campaigns as unfinished and RA2
  mode as experimental; ALL02 has a known bug. Since v0.4.7, a
  single-player scenario in RA2 mode panics in `ra2_base_defense.rs`.

### RA2 HD's Electron app (reference)

- **Trainer** (`src/game/trainer/TrainerRuntime.ts`,
  `src/gui/trainer/TrainerController.ts`, `TrainerToolbar.tsx`).
  - Functions, local human player only (and houses it controls in a
    campaign):
    - add credits; set credits; keep minimum credits;
    - extra power (0-100,000);
    - heal selected; protect selected from damage; unprotect; clear
      protection;
    - capture target (click an enemy or neutral object; passengers and
      occupants come along);
    - reveal map;
    - instant buildings (still paid);
    - fast units (build time at most N seconds, 1-120);
    - all technology (no prerequisites, still needs a factory);
    - distant placement;
    - owned superweapons ready; fast recharge;
    - reset.
    - Limits: credits 10M, power 100k, 512 targets.
  - Gates:
    - offline only (skirmish and campaign), never LAN, online, replay
      playback or observer;
    - an Options switch, off by default;
    - commands apply at the next tick (queued while paused);
    - a campaign input lock blocks them.
  - Saves and replays:
    - a used trainer marks the game modified: no campaign progress, no
      replay;
    - skirmish saves keep trainer events and re-apply them on load.
  - Shortcuts Ctrl+Shift+digit, configurable.
  - Tests: `scripts/offline-trainer/`; docs:
    `docs/offline-trainer-acceptance-and-integration.md`,
    `docs/offline-trainer-lessons.md`.
  - It has no win, kill-all, objective skip, veterancy, spawn or speed
    functions.
- **Campaign screens**: mission selection
  (`src/gui/screen/mainMenu/campaign/CampaignScreen.ts`,
  `src/gui/campaign/CampaignSelection.tsx`, `CampaignMissionList.tsx`).
  - Faction arrows and a difficulty slider over a 2x HD frame (generated
    with built-in imagegen) and a topography backdrop.
  - A mission browser: list, preview, briefing, per-difficulty ticks.
  - Loading (`CampaignLoadingScreenApi.tsx`, `CampaignLoadingProgress.tsx`):
    - per-mission HD pages (`.local/campaign/{ra2,yr}/<mission>/`: 81 SVGs
      at 2x/4x, 243 MB, with embedded photos; 41 world backdrops);
    - a metal housing;
    - YR briefing text flowing around the projection.
  - Score (`ScoreScreen.ts`, `CampaignResult.tsx`): HD Allied and Soviet
    score backdrops, a typewriter tally, par times from `[Ranking]`.
  - HD backgrounds: `public/res/presentation/` (18 PNGs),
    `public/res/ui/` (12), manifest `src/gui/hd/nativeUiBackdrops.json`.
    Victory/defeat banners at 2x/4x.
- **HD movies** (`.local/media/hd-movies/downloaded-1080p-r1/`, 136 MP4,
  5.5 GB, manifest `hd-movie-pack-v1`, keyed by edition and retail Bink
  name with its sha256):
  - 51 full-screen films from KingsZNHONE: H.264, 1440x1080 at 60 fps,
    AAC; original audio and timing kept, short downloads padded to the
    original length.
  - 83 radar transmissions (`*_pNNe`): retail BIK upscaled locally
    (RealBasicVSR x4) to 560x440 at 15 fps.
  - 2 library-only exceptions.
  - Subtitle timings for 124 tracks; text keys `hd:movie:<id>:NN` in three
    languages.
  - Trigger mapping: action 10 full screen; 100 radar; 117 radar paused;
    script opcode 26 radar; `Basic.Intro/Brief` before the mission;
    Win/Lose/PostScore/PreMapSelect after.
  - Retail BIK fallback.
  - The raw downloads are in `/Users/Aone/RA2remaster/KingsZNHONE的红警2分享`.
- **Mission scripts**: the original maps run unmodified through an
  interpreter, with no hand-written mission code.
  - Trigger machine: `src/game/campaign/CampaignTriggerMachine.ts`.
  - About 70 RA2 actions plus YR's, and 45 team-script opcodes:
    `CampaignRuntime.ts`, `CampaignYrRuntime.ts`, `CampaignTeams.ts`.
  - AI and base building: `CampaignAi.ts`, `CampaignBaseBuilder.ts`.
  - Fixes are versioned per mission (`campaignMissionSemantics`, about 190
    checks, many citing gamemd addresses).
  - Explicit per-map flags: all10s, all12s, all03u, sov05u, sov09u,
    sov01t.
  - Exact-source quirks: `CampaignDormantRecords.ts`.
  - Status:
    - All 26 RA2 maps have at least one verified win (2026-11-04).
    - All 14 YR maps are accepted (2026-11-09; most on easy, a few on
      every difficulty).
  - Evidence:
    - host tests: `scripts/campaign-completion/*.test.ts`,
      `scripts/yr-campaign/*.test.ts`;
    - Playwright playthroughs with ordinary player commands and no
      cheats: `native-*.mjs`, 113 RA2 and 131 YR.
  - These say what each mission must do and which retail behaviours
    mattered. VERA20K's own trigger runtime runs the missions; the
    interpreter is not ported.

## Workstreams

### W0. Trainer (first; owner tests before W1)

1. **Functions**: the union of the Electron trainer and VERA20K's debug
   trainer, with the Electron limits and its "local player and the houses
   it controls" scope:
   - from the Electron trainer: every function listed above;
   - from VERA20K's debug trainer, what the Electron one lacks:
     infinite power, invincible (all own objects), damage scale, heal
     all, veteran all, tech boost;
   - where both have a function (money, instant build, reveal, all
     technology, build anywhere, superweapons ready), one function,
     on VERA20K's implementation.
   Plus an instant **win** for the local player:
   - in a campaign, the mission ends as a win through the normal path
     (Announce Win, win movie, score, next mission);
   - in skirmish, the match ends as a win.
   Reuse VERA20K's own code wherever it fits: `src/sim/cheats.rs` (made
   available in the RA2HD build without the dashboard), the skirmish
   cheat path and its replay recording,
   `dev_trigger_current_house_outcome`. Keep the
   fork's code in fork-owned files with thin hooks.
2. **Determinism**:
   - trainer actions apply at a frame boundary and are recorded, so saves
     and replays of a trainer game play back the same;
   - offline only: skirmish and campaign, never LAN, online, replay
     playback or observers;
   - with the trainer off, HD and no-HD parity digests are unchanged
     against the pre-trainer build.
3. **UI in the bottom command bar**:
   - trainer buttons (toggles show their state) in the bar's own look:
     button frames, pressed frames, spacing, tooltips;
   - icons drawn to match the bar's HD buttons, at 4x through the
     sidebar pack, plus retail-size art for HD off;
   - groups or a fold-out where the bar has no room;
   - capture target as a cursor mode (left click takes, right click
     cancels);
   - parameters (credits, power, seconds) and the master switch on an
     Options page;
   - configurable shortcuts (Electron defaults: Ctrl+Shift+digit);
   - three languages.
4. **Campaign marking**: a game the trainer changed shows that it did. In
   a campaign, a trainer win still unlocks the next mission (owner,
   2026-12-08; the Electron app records no progress for such games).
5. **Checks**:
   - every function in a skirmish and a campaign mission (hidden runs
     with captures, unit tests for the sim side);
   - save/load and replay of a trainer game;
   - refusal in LAN and replay;
   - parity with the trainer off;
   - captures of the bar in HD and retail art at 100% and 200%, in three
     languages.
   - RA2HD.app rebuilt for the owner's test.

### W1. Campaign run and test mode

1. Launch any mission directly, by map, side and difficulty, from the
   command line (`-SPAWN` single-player keys) and from a fork menu entry
   for testing.
2. A hidden run that plays a mission with a fixed seed, writes the trigger
   log and the outcome, and can apply trainer actions, for unattended
   checks and recorded replays.
3. Per-mission checklists from the retail map data and the Electron app's
   tests and playthroughs:
   - the start state;
   - the triggers that must fire;
   - how the mission is won and lost;
   - the Electron app's interpreter-version notes for that map (the
     retail behaviours it had to get right).

### W2. Campaign screens and HD backgrounds

1. **Mission selection**:
   - faction choice, difficulty slider and a mission browser (list,
     preview, briefing, per-difficulty completion) as in the Electron app;
   - drawn in VERA's shell with its HD frame and backdrop (the PNGs
     converted into the mod's HD UI art; vector chrome rasterized at 2x/4x).
2. **Loading**:
   - per-mission HD loading pages (the Electron SVGs rasterized at 2x and
     4x, about 81 pages);
   - the world backdrops and the metal housing;
   - briefing text and progress bar placed as the Electron app lays them
     out (YR text around the projection).
3. **Score**:
   - the HD Allied and Soviet score backdrops, the animated tally, par
     times;
   - victory and defeat banners at 2x/4x.
4. **Backgrounds**: the remaining HD dialog, save-file and faction
   backgrounds of `nativeUiBackdrops.json` that phase 2 did not take, if
   any.
5. **Briefing and EVA**: briefing playback, speech queue and music, as
   retail.

### W3. HD movies and radar transmissions

1. Play the 51 KingsZNHONE full-screen films (H.264 1440x1080 60 fps)
   and the 83 HD radar transmissions (560x440), chosen by edition, retail
   Bink name and sha256 from the pack manifest, with retail Bink as
   fallback.
2. Decode on the platform (AVFoundation on macOS, Media Foundation on
   Windows) or through a bundled decoder; audio and timing as the original.
3. Radar transmissions:
   - played in the radar panel;
   - full-screen films and paused transmissions stop the game, plain
     transmissions do not;
   - music ducks during playback.
4. Subtitles from the Electron app's 124 tracks and `hd:movie:*` text, in
   three languages.
5. An Options switch for HD movies.
6. Packaging: the movies are not shipped inside the program. The app and
   the Windows build find the pack in a folder next to them.

### W4. Missions, in campaign order

For each of the 40 maps: RA2 training, then Allied and Soviet 01-12, then
YR Allied and Soviet 01-07.

- **Start and play**: the mission starts as retail does and can be played
  to a win on Normal. It is won by the owner or by a recorded replay; the
  trainer may speed up the parts that are not under test.
- **Outcomes**: the main loss conditions end the mission.
- **Retail behaviour**: movies, transmissions and briefing play where
  retail plays them.
- **Faults**: deviations found are fixed in VERA's trigger, team-script
  and AI code, or listed for the owner.
  - The Electron app's notes on that map come first, as do upstream's
    known faults (ALL02, the RA2-mode `ra2_base_defense.rs` panic).
  - Fixes to the simulation are bug fixes toward retail. Where they belong
    in upstream code they are marked hunks, offered to upstream when the
    owner wants.
- **Parity**: HD and no-HD parity digests identical on each mission.

### W5. Campaign-only art

Heroes, mission buildings and objects, task NPCs and landmarks (Golden
Gate, pyramids, castle and the like):

- inventory against the mod, so everything RA2 HD drew is HD;
- converted with the phase-1/2 tools;
- art fixes as found;
- the rest listed.

### W6. Saves, progress and continuity

- Campaign saves and loads mid-mission.
- Progress per side and difficulty.
- Cross-mission globals as retail.
- Continue to the next mission from the score screen.

## Order

1. W0 trainer, then the owner's test.
2. W1 run mode and the checklists.
3. Then W4 mission by mission in campaign order. Each mission brings what
   it needs from W2, W3, W5 and W6 when it first does; for example, the
   first mission brings the mission selection, loading and score screens
   and its movies. The owner plays each step before the next.

## Acceptance

1. **Trainer**: every function works in skirmish and campaign as listed,
   with saves and replays playing back the same, and no effect with the
   trainer off. Owner's test passed.
2. **Campaigns**:
   - every mission completable from start to win on Normal, by the owner
     or a recorded replay;
   - main loss conditions end the mission;
   - no crash;
   - deviations listed and accepted by the owner.
3. **Screens and movies**: mission selection, loading, score and the HD
   movies and transmissions as in the Electron app; owner sign-off.
4. **Art**: campaign objects HD where RA2 HD drew them; owner sign-off.
5. **Fidelity**: HD and no-HD parity digests identical per mission.

## Working rules carried over

- Fork rules (`vera20k/tools/ra2hd/README.md`):
  - every hunk marked;
  - code in fork-owned files;
  - one topic, one commit;
  - never push.
- Exceptions to presentation-only: the trainer, which must be off without
  effect, and W4's fixes toward retail.
- Commits and packages only when the owner asks.
- No building, testing or packaging on the Mac while the owner tests on
  it.
- Upstream syncs on release tags only.
- Bench runs only on the owner's request.
