# W4 training missions: TRN01T and TRN02T (2026-12-08)

Build: `ra2hd/phase1` at `ffae94a7d` (fast profile, the hidden-run binary
`phase3/work/vera20k-trainer`). Every run: `phase3/tools/run_mission.sh`,
Normal, seed 1, hidden window, movies skipped, the trigger log on, the
launch ending at the outcome. Runs live in `runs.noindex/`.

The routes play with mouse orders only, through the match's own mouse
path (topic 29's `Select:`, `Click:`, `ForceClick:`, `ClickCell:` steps);
no trainer function is used. Scripts: `w4/routes/<MISSION>.{win,lose}`.

## TRN01T (Allied boot camp 1)

| Check | Result |
| --- | --- |
| Start | 1 GI, 0 credits, 72 triggers; Drill Sergeant speech and objective text |
| Win route | tents sighted 867, broken bridge 1714, engineer lands 2220 and repairs the hut 2615, target range 3819, near and far targets destroyed 4758 / 5235, tank sighted 6603 and destroyed 7808, "Mission Complete" 8484 (the map's 45 s delay), won 8574, exit 10 |
| Loss | GIs force-fire the friendly power plant: "Friendly Destroyed" 1867, lost 1957, exit 11 |
| Left alone | waits; the objective reminder repeats every 3300 frames |
| Unhandled actions | none |
| Movies | none: Intro, Brief, Win, Lose, Action and PostScore are `<none>`; no movie action |
| Briefing | `Brief:TRN01`; SkipScore=yes, so no score page |
| Parity | win route with and without HD art: `trigger_log.jsonl` byte-identical (69 lines) |

Runs: win `mission-TRN01T-normal-20261208-204000` (HD) and `-204235`
(no HD), loss `-203913`.

Not covered: the "Friendly Fire" loss (`07CAA20C`, a GI shot by the
player); "Friendly Destroyed" is the one the route reaches.

## TRN02T (Allied boot camp 2, base building)

| Check | Result |
| --- | --- |
| Start | MCV reinforcement, 5000 credits, 45 triggers |
| Win route | MCV out to the open ground 1027, deployed by a click on it 1624, power plant 2904, refinery 4504 (miner hint 4594), barracks 5704, first GI 5912, Red attack team A 7037 destroyed by ten GIs 9245, "Destroy Red Base" 9320, 28 GIs clear the guards then the buildings, "PlayerWin" 24032, won 24122, exit 10 |
| Loss | one GI sent into the Red base; Red teams A and B destroy the base: "PlayerLose" 13536, lost 13626, exit 11 |
| Unhandled actions | none (after topic 31, below) |
| Movies | none (all movie keys `<none>`) |
| Parity | win route with and without HD art: `trigger_log.jsonl` byte-identical |

Runs: win `mission-TRN02T-normal-20261208-214313` (HD) and `-215004` (no
HD), loss `-215643`, cameo capture `-220443`.

Note for the player: the cells the tutorial marks as open ground
(40,26 / 41,26) have trees on the yard's footprint (39,25 and 41,25), so
the MCV cannot deploy on them (the cursor says so; the log says `MCV
deploy blocked`). A few cells east (for example 44,27) it deploys.
`DeployScan` lists the cells; the check is VERA's port of the native one.

## Fixes found

1. **The launch ended twice** (topic 30, `8b16a511f`): the sim goes on
   under the quit cascade and reported the outcome again a second later,
   writing a second outcome line and starting the cascade again. The exit
   code was right. Now once; every run above has one outcome line.
2. **RA2 cameo flashes** (topic 31, `ffae94a7d`): retail RA2 maps give
   FlashCameo (TAction 115) its type as a number, the slot in the global
   TechnoType array; VERA follows Yuri's Revenge, which names the type, so
   the action failed and no cameo flashed. 22 actions in 12 RA2 maps
   (TRN02T's four hints, ALL01T, ALL07T, ALL12S and eight Soviet
   missions). The number now takes its slot: TRN02T logs GAPOWR, GAREFN,
   GAPILE and E1, matching the speech, and
   `captures/w4-flash-cameo/trn02t-power-flash-sheet.png` (frames 1766,
   1772, 1778, 1784) shows the power plant cameo lit at 1772. Every RA2
   number resolves to the type its trigger talks about (Ivan hint: IVAN,
   Squid intro: SQD, sub tab: SUB), except ALL01T's "Hint: Production 2"
   (V3ROCKET, the map's own number; the Electron app reads it the same).
3. **Trainer test steps** (topic 29, `47a01938f`): the mouse-path steps
   and `DeployScan` the routes need.

## Log warnings checked

Every run, skirmish included and before the trainer, logs
`TMP draw dimensions unavailable` for a few `mslop*.tem` and `MWater*.tem`
tiles and three `sell.shp` / `repair.shp` frames. The tile loader reports
`0 missing files ... of 905 needed`: the maps use none of those tiles.
Not a mission fault.

## Left for the owner

- Play TRN01T and TRN02T from the campaign page (trainer switch on to
  list single missions) or New Campaign.
- The first mission's screens: HD campaign page and HD loading pages are
  in the mod's shell pack (`W2-screens.md`); they need a repackage to
  reach the Desktop app and the Windows zip.
