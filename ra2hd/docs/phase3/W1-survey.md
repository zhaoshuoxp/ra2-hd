# W1 survey: what VERA20K already has (2026-12-08)

Paths are relative to `~/RA2HD/vera20k`.

## Direct mission launch

- `-SPAWN` with `[Settings] IsSinglePlayer=Yes` starts a campaign mission
  (`src/app/frontend/cncnet_spawn.rs:429-567`, `src/app/cncnet.rs:567-589`)
  through the same `start_campaign_scenario` the menu uses.
  - Keys: `Scenario`, `Seed`, `GameSpeed`, `DifficultyModeHuman` 0..2 and
    `DifficultyModeComputer`, which must be `2 - human`; `Side` and
    `CampaignID` are metadata only (range-checked and logged).
  - The player house comes from the map's `[Basic] Player=`.
  - `Ra2Mode` in spawn.ini is refused: use VERA.INI `RA2Mode=`.
  - The scenario is found beside spawn.ini first, then mod, game folder
    and MIX archives.
- No `--campaign`/`--scenario` flag. `--probe` lists campaigns and their
  mission chains (`spawn_probe.rs:476-575`).
- Menu: `src/app/shell_campaign.rs` (`select_campaign`,
  `commit_campaign_start`). Ares's campaign list (`ui/campaign_shell/ares_list.rs`,
  uimd.ini `CampaignList=yes`) lists every battle; there is no debug picker.

## Hidden runs and outcome

- `VERA20K_SPAWN_*` switches are in `tools/spawn/README.md`:
  - `HIDDEN_WINDOW`, `HIDDEN_SIZE`, `SKIP_MOVIES`, `LEAVE_AT_FRAME`,
    `SHOT_FRAMES`, `CAMERA_PAN` and `FRAME_COST`.
- Every desktop `-SPAWN` writes `spawn_result.json` (result won/lost/...,
  frames, reason) and exits with code 10 for won and 11 for lost
  (`cncnet.rs:23-108, 746-761`; `external_launch.rs:40-48`).
  - The first decided outcome is the one recorded.
- After a win the desktop shows the score and loads the next mission in
  the same process.
- After a loss the replay prompt waits for input; `LEAVE_AT_FRAME` cannot
  answer it.
- No switch exits as soon as the outcome is decided.

## Trigger log

- `src/sim/trigger_runtime/trace.rs` (dev-overlays, which the RA2HD build
  has): `Simulation::record_trigger_springs(true)`, then
  `take_trigger_trace()`.
  - Spring records: frame, trigger ID, tag, forced, actor, cell, and the
    actions with handled flags.
  - Trace events: Poll, HouseRaise, Variable, Dispatch, Predicate and
    similar.
  - The only consumer is the shell capture
    `campaign-trigger-trace-<MAP>-tick-<N>`, which takes 14 maps.
- Team scripts: warn logs only, such as "stays on unported script
  action".

## Outcome path

- TActions 1/2/67/68/69 lead to `request_player_outcome`
  (`world/house_defeat.rs`), then `drive_local_player_outcome_exit`
  (`sim_tick.rs`), then `scenario_exit.rs` `campaign_outcome_route`.
  - On a win: the Win movie, then the score page (or SkipScore), then
    `take_campaign_victory` with MapSelect, NextScenario or
    AltNextScenario.
  - On a loss: the Lose movie, then the replay prompt.

## Progress

- No completed-mission store exists, per difficulty or otherwise.
  Persisted:
  - movie progress;
  - Options `Difficulty`;
  - the initial campaign save at mission start;
  - the carry-over (globals, money), only in memory or in a save.
