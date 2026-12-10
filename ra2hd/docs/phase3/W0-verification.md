# W0 trainer: verification record (2026-12-08)

Build: `ra2hd/phase1` working tree (uncommitted), fast profile for the
hidden runs, release for RA2HD.app. Runs live in `runs.noindex/`; each run
directory keeps `logs/ra2.log` with its `Trainer test:` lines.

## Skirmish (p1_dense, 7 AIs)

`sk-all2-20261208-140353`: every function by script, each logged with the
local house's state (credits, objects, health, elite, protection,
superweapons, buildable count, power, queue).

| Function | Evidence |
| --- | --- |
| Add / Set credits, Keep minimum | 10k -> 20k, -> 100k, refilled to 100k |
| Instant build | GAPOWR, GAWEAP done within 2 frames |
| All technology | buildable 3 -> 65 |
| Distant placement | PlaceFar finds no cell before, places after |
| Fast units | MTNK done at once (400+ frames without) |
| Powers ready, No recharge wait, Launch | GAWEAT ready 0 -> 1, fired |
| Elite all | elite 0 -> 46 of 49 |
| Protect / Unprotect / Clear | 49 protected, 43 -> 5, -> 0 |
| Heal all / selected | health +130..+224 |
| Capture | +1 object |
| Reset | all off, buildable back to 8 |
| Win | spawn_result `won` |

Bar clicks through the bar's own mouse handler (`ClickTrainer`): tab and
page changes and Add Credits (`pages-1-200-*`, `cells-*`).

## Campaign

- `camp-full-20261208-151829` (ALL01UMD, after its opening input lock
  ends at about frame 1500): credits, keep minimum, full power (power 0 ->
  736), all technology (7 -> 127), protect (57), elite all (33), heal,
  invincible, damage boost, capture (CAPARK03 -> Americans, 58 -> 59
  objects), save, then Win: "You are Victorious", score, Continue, and
  ALL02UMD loads with its initial campaign save `saves/ALL02UMD.sav`.
- `camp2-build-20261208-152204` (ALL02UMD; ALL01UMD has no yard): deploy
  the MCV, instant build (GAPOWR done in under 20 frames), distant
  placement, GAWEAT placed, powers ready 0 -> 1, no recharge wait, launch.
- `camp-build-20261208-152023`: fast units (two GIs in about 20 frames).
- `camp2-tech-*` (last run): lift tech level 17 -> 19 buildable, Reset back
  to 17.

Found and fixed while testing: capture of an empty map garrison (a
`CanBeOccupied`, `TechLevel=-1` civilian building) was accepted, but the
building went straight back to the civilians (CheckAutoSellOrCivilian);
capture now refuses such a target (test
`capture_refuses_an_empty_map_garrison`).

## Saves, replays, refusal

- Save: the name reads "Trainer test [Trainer]"; two loads of
  `saves/trainer-tick1000.bin` gave identical digests and the trainer
  state saved (credits, objects, protection, flags).
- Replay: `replay-src-20261208-143504` passed `--replay-verify` (2101
  ticks, 8 hashes checked); the same replay without its trainer inputs
  fails at tick 300.
- LAN: `lan-20261208-143755`, two clients over `spawn-e2e.mjs direct` with
  the master switch on: every command answered "The trainer works in
  offline skirmish and campaign games only.", context `Network`, credits
  unchanged, Win refused.
- Replay playback and network: test
  `replay_playback_and_network_games_refuse_the_trainer` (client) and
  `replay_admits_only_recorded_playback` (core).

## Parity

`fid-trainer/digest-{hd,nohd}.jsonl` (master switch off, 3100 ticks)
are byte-identical to `fid-pretrainer/` (the build before the trainer).

## Captures

- Bar: `captures/trainer-bar/{retail-100,retail-200,hd-200}-{en,zh-CN,zh-TW}-{economy,capture}.png`
  (lit toggles, the selected tab, the tooltip of Keep Minimum (on) and of
  Capture (on), the capture cursor mode armed).
- Options page: `captures/trainer-options/{hd,retail}-{en,zh-CN,zh-TW}.png`;
  Keyboard Options with the RA2 HD Trainer category:
  `captures/trainer-options/keyboard-list-hd-{en,zh-CN}.png`.
- Not captured: HD art at a fixed 100% zoom. The retail screenshot path
  keeps the frame before the HD sidebar and bar are drawn at the window's
  scale (phase 2 display scale), so that screenshot shows them garbled;
  the game itself draws them. A player's own screenshot key hits the
  same.

## Known limits (VERA, not the trainer)

- Instant removals bypass Protect and Invincible: a falling or jumpjet
  crash (`falling_damage`) and infantry boarding a transport.
- Save and load in one run differ from the run without the load, with or
  without the trainer.

## Follow-up 2026-12-08: full power

The owner found full power had no visible effect: VERA's override only
lifted the output to the drain. It now adds the Electron trainer's 100,000
(commit `e7d10631f`). ALL01UMD probe: power (0, 736), then FullPower on
(100000, 736), then off (0, 736) (`runs.noindex/power-fix-20261208-181011`).
The same holds with the release binary in RA2HD.app (`power-release-*`).
Captures `captures/power-fix/all01umd-power-{off,on}-hd-200.png` show the
bar red (low power), then all green. The bar's height follows the buildings'
theoretical power as retail does, so only its colours change.
