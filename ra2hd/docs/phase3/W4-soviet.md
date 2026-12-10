# W4: the RA2 Soviet campaign (started 2026-12-09)

Played as in `W4-allied.md`: mouse-order routes (`w4/routes/<MAP>.win`,
`.lose`) through `phase3/tools/run_mission.sh` on Normal; a route says
when it uses a trainer function; the mission's own triggers fire by
themselves. Parity: the same route with and without HD art gives
byte-identical trigger logs.

## SOV01T (Washington: the Pentagon)

- Route `SOV01T.win` (from `SOV01T.route`). The MCV deploys by itself
  at the start (`Con Yard Exists` 776). The Pentagon (four pieces
  CAWA2A-D, Civie1 House, 56-60/36-40; each sets a local) stands on the
  Allied plateau, which ground units from the south cannot reach (Rhinos
  stop at 76-89/101-106, and a force-fire on the far Pentagon is
  ignored). So a base with a Radar and a Battle Lab, eight protected
  Kirovs (TechLevel 10 against the house's 2, hence Tech Boost) that
  force-fire the four pieces: `Pentagon 2/3/4/1` 7928-9104, `Win
  Condition 1` 9105, `VICTORY!` 9255, won at 9345.
- Trainer functions (logged): Reveal at 1399 (at 950 the trainer is not
  yet available: the opening input lock); Add Credits x3, Instant Build,
  Fast Units, Tech Boost at 1400-1405; Protect on the Kirovs.
- Loss: `SOV01T.lose`. `Enable Mission Fail` needs every Player unit and
  building destroyed (events 9 and 10). The conscripts force-fire the
  Construction Yard; infantry cannot climb to the Allied plateau and
  nothing attacks the player below it, so the conscripts force-fire the
  engineers that arrive and each other, and the last ones walk at
  BadGuy2's three GIs (98-100/104): `Enable Mission Fail` 9560, `Mission
  Fail` 9620, lost at 9710.
- Movies: none in the run (the opening briefing only).
- Notes: NAWEAP has `TechLevel=-1` in the map; it is buildable in the
  run, so a trigger re-enables it.
- Unhandled actions: none.
- Parity: HD and no-HD trigger logs identical (won at 9345 both).

## SOV02T

- Route `SOV02T.win` (from `SOV02T.route`). The protected Rhinos destroy
  the pillbox GAPILL 72/53 (`Attack:Americans/GAPILL/5`, census order):
  `Land the MCV` 1269, `MCV Landed Hint` 1951; the MCV deploys at 75/58
  (`Objective 2`, `Player has Built` 2032). A base and a shipyard, then
  protected Rhino waves at the Germans' refinery and miner and every
  Americans building, and submarine waves at the destroyers (offset by
  150 frames from the Rhino waves): `Fleet Destroyed` 9906, `Player
  Wins` (event 11 for Americans and Germans) 14840, `Player Win - Final`
  14915, won at 15005.
- Trainer functions (logged): Reveal at 1000; Protect on the Rhinos, the
  MCV, the submarines and each wave; Add Credits x3, Instant Build and
  Fast Units at 2700-2704.
- Loss: `SOV02T.lose`. The player starts with eight Rhinos, fourteen
  conscripts and a Radar (82/13); the MCV lands only after the pillbox
  72/53 falls, which this route never attacks. Rhinos and conscripts
  force-fire the Radar, the Rhinos force-fire each other down to one,
  the conscripts force-fire the last Rhino and walk into the southern
  Allied base: `Player Loses` (event 11 for Confederation) 9565, lost
  at 9655.
- Movies: 77 (`Vladimir's Attack`), 78 (`Destroyer Attack`), 76 (`Build
  a Fleet - Catch All`).
- Unhandled actions: none.
- Parity: HD and no-HD trigger logs identical (won at 15005 both).

## SOV03U (Chicago: the Psychic Beacon)

- Route `SOV03U.win` (from `SOV03U.route`). A base (the Barracks and the
  War Factory placed ten cells out: placed next to the others, a first
  try boxed the Rhinos in and blocked the factory door), eight Rhinos
  that shell the gate GAGATE_A 100/47 of the walled Allied base, and
  three engineers sent into the Battle Lab GATECH 101/27: `Entered
  Battle Lab` 6740, `Sell Lab` 6770, `Beacon Placed` 6785; Other3
  builds the Psychic Beacon on the lab's node (`Beacon Built` 6840,
  the 300-second timer) and it turns to the player (`Change Beacon
  House` 6860). Invincible keeps the beacon up through `Beacon Attack
  Teams` and `Final Attack Teams`: `Beacon Deployed` (timer out)
  11340, `Allied Conversion` 11415, `Allies Yuried` 11535, `Player
  Wins` 11700, won at 11790.
- Trainer functions (logged): Reveal at 1000; Add Credits x3, Instant
  Build, Fast Units, Full Power at 1400-1405; Invincible at 1710.
- Loss: `SOV03U.lose`. The same base and Rhinos (protected, no
  engineers, no Invincible) shell the Battle Lab: `Lab Damaged` 5965,
  `Lab Destroyed` 6101, `Player Loses` 6146, lost at 6236.
- Movies: 79 (`_Radar Movie`), 75 (`Yuri Movie`).
- Unhandled actions: `Allied Conversion` reports action 16 (reveal the
  map) as not done; the trainer's Reveal had already revealed it.
- Parity: HD and no-HD trigger logs identical (won at 11790 both; the
  pair ran with 91dc23053, which anchors `Place:` on the Construction
  Yard).

## SOV04S (the lighthouse island)

- Route `SOV04S.win` (from `SOV04S.route`). The MCV deploys; a base with
  three Tesla coils and two flak cannons, twelve Rhinos and six
  submarines, Invincible on, hold the island through the Allied timer
  (`Begin Allied Timer` 300, 600 seconds): `_Allied Feint Attack` 9300,
  `Allied Fleet Arrival` 12300, `MCV Landed` 13381, `BG1 Production
  Begin` 13648 (enables `Win Timer`). From 12500 the Rhinos and the
  submarines are sent at BadGuy1's first live object every 400 frames:
  `BG1 All to Hunt` 19424, `Win Timer` (event 11, BadGuy1) 21536, `Win`
  21611, won at 21701.
- Trainer functions (logged): Reveal at 1000; Add Credits x3, Instant
  Build, Fast Units, Full Power at 1400-1405; Invincible at 2110.
- Loss: `SOV04S.lose` (`1000:Probe`, censuses only) leaves the player
  alone; the landed Allies destroy every Player object, the lighthouse
  lamp included: `Loss` (event 11) 15816, lost at 15906.
- Movies: 101 (`Zofia RE Terror Drones`), 90 (`Korean Taunt`).
- Notes: the map's first Player structure is the lighthouse lamp
  INYELWLAMP 68/62, far from the base; `Place:` anchored on it found no
  cell, hence 91dc23053 (anchor on the Construction Yard).
- Unhandled actions: `_Allied MCV Arrival` action 32 (destroy the
  attached objects) reports not done: nothing is attached; `BG1 All to
  Hunt` action 16 (reveal the map) reports not done after the trainer's
  Reveal.
- Parity: HD and no-HD trigger logs identical (won at 21701 both).

## SOV05U (Paris: the Eiffel Tower)

- Route `SOV05U.win` (from `SOV05U.route`). Tesla Troopers built at the
  Barracks turn to Other3 (`Tesla Built By Player`, `Tesla To Other3`:
  the team script changes the house; Other3 has PlayerControl=yes). Sent
  at the Eiffel Tower CAPARS01 46/32, protected, they walk into its
  cell-tag ring and charge it: `Player Near Tower` (event 1 for Other3)
  3122, `Tower Energized` 3137 (the tower to Other3), `Final Rush` 3272;
  the conscripts and the tower kill every BadGuy1 unit: `Win Timer`
  (event 9) 4728, `Win Delay` 4953, `Win` 5103, won at 5193.
- Trainer functions (logged): Reveal, Add Credits x2, Instant Build,
  Fast Units, Invincible, Damage Boost at 1000-1006; Protect on the Tesla
  Troopers.
- Loss: `SOV05U.lose`. The Crazy Ivans and the conscripts force-fire the
  tower, protected (unprotected, a first try, they died on the way):
  `Tower Destroyed` (event 48) 7965, lost at 8055. Damage Boost and
  Protect on the Ivans and the conscripts (logged).
- Movies: 91 (`_Radar Movie 1`), 92 (`_Radar Movie 2`); 116 (`Ivan Hint`,
  when the Ivans are selected) in the loss run.
- Notes: `Tesla Built By Player` (event 21, the last infantry type
  built) and `Tesla To Other3` re-enable each other, so the pair fires
  every 32 frames once a Tesla Trooper was built; the team has Max=1.
- Unhandled actions: none.
- Parity: HD and no-HD trigger logs identical (won at 5193 both).

## SOV06T (Pearl Harbor)

- Route `SOV06T.win` (from `SOV06T.route`). The MCV does not deploy
  where it lands (198/70): it moves to 198/66 and deploys (the
  Construction Yard: `StartAsianFleetTimer` 1928, the 900-second
  `AsianFleetTimer` 2228). A base with a shipyard (placed ten cells
  out), ten submarines and six Sea Scorpions, Invincible on; from 3600
  the submarines and the Sea Scorpions are sent at BadGuy1's destroyers,
  Aegis cruisers and carriers in turn every 400 frames:
  `AllNavyDestroyed` (event 55: no BadGuy1 and no KoreanFleet ships)
  11960, `PlayerWin2` 12095, won at 12185.
- Trainer functions (logged): Reveal at 1000; Add Credits x3, Instant
  Build, Fast Units, Full Power, Invincible, Damage Boost at 2400-2407.
- Loss: `SOV06T.lose`. Left alone the landed forces die by 24000 but the
  ships live on (a probe), so the submarines and Sea Scorpions attack
  the Allied fleet unprotected and the conscripts attack BadGuy1:
  `PlayerLoss` (event 11) 9960, lost at 10050.
- Movies: none in either run.
- Notes: the win comes before the Korean fleet arrives (the timer would
  run out at about 15700); the KoreanFleet house has no ships then, so
  its half of `AllNavyDestroyed` holds. The Electron app's test pins the
  case where the fleet arrives first: the win then waits for it.
- Unhandled actions: none.
- Parity: HD and no-HD trigger logs identical (won at 12185 both).

## SOV07S (Moscow: the Battle Lab)

- Route `SOV07S.win` (from `SOV07S.route`). The Battle Lab NATECH 76/65
  must not be destroyed, captured or spied on. Tesla coils and attack
  dogs by the lab catch the spies and the engineers; protected Rhinos
  hunt BadGuy1 at the end and flak tracks shoot down the last
  Rocketeers (a first try ended with three JUMPJET hovering out of the
  Rhinos' reach): `Massive Last Attempt` (elapsed 2550) 38250,
  `PlayerWin1` (event 9: no BadGuy1 units) 40624, `PlayerWin2` 40699,
  won at 40789.
- Trainer functions (logged): Reveal at 1000; Add Credits x3, Instant
  Build, Fast Units, Full Power, Invincible, Damage Boost at 1001-1008.
- Loss: `SOV07S.lose` (`1000:Probe`, censuses only) leaves the lab
  undefended: `LabDestroyed` (event 48) 8173, lost at 8263.
- Movies: 109 (`Hint-Spies(Movie)`), 94 (`PropTruckWarn`), in both runs.
- Unhandled actions: none.
- Parity: HD and no-HD trigger logs identical (won at 40789 both).

## SOV08U (Washington: the White House)

- Route `SOV08U.win` (from `SOV08U.route`). The White House CAWASH01
  98/14 (Civilian1 House) carries `WHCaptured` (entered by the player)
  and `WHDestroyed` (event 48); either enables `WhiteHouseTaken2`. The
  two Apocalypse tanks and the Rhino force-fire it and the conscripts
  are sent into it, every 400 frames: `WHDestroyed` 2834,
  `WhiteHouseTaken2` 2969, won at 3059.
- Trainer functions (logged): Reveal, Invincible, Damage Boost at
  1000-1002.
- Loss: `SOV08U.lose`. The tanks force-fire the MCV, the Desolators, the
  conscripts and each other; the last two Apocalypse tanks drive,
  unprotected, into Vlad2's base by its Construction Yard: `PlayerLoss`
  (event 11) 3960, lost at 4050.
- Movies: 110 (`VladTaunt`).
- Unhandled actions: none.
- Parity: HD and no-HD trigger logs identical (won at 3059 both).

## SOV09U (the President)

- Route `SOV09U.win` (from `SOV09U.route`). The player (Confederation)
  also commands the Africans' two Yuris and IFV (34-37/64-68); a
  protected Yuri is sent at the President PRES 63/60 in the American
  base every 300 frames and mind-controls him: `Pres is Captured`
  (event 44 for the Africans) 2156, won at 2246.
- Trainer functions (logged): Reveal at 1100; Protect on the Yuris and
  the IFV.
- Loss: `SOV09U.lose`. The protected IFV force-fires the President:
  `Pres is Dead` 1714, lost at 1804.
- Movies: 115 (`President Movie`).
- Unhandled actions: `Switch Power House` (action 14, change the house
  of the attached objects) reports not done; its tag is attached to no
  object in the map.
- Parity: HD and no-HD trigger logs identical (won at 2246 both).

## SOV10T (the Battle Lab and the Weather Control Device)

- Route `SOV10T.win` (from `SOV10T.route`). The landing island is cut
  off by water and every coast of the lab's island is cliff except the
  bay beach at 146-150/125-129 (found from `[IsoMapPack5]` and the
  theater's tile sets). The MCV lands at 145/174, not a deploy cell, so
  it moves to 139/170 and deploys; the engineer and the conscripts board
  the two amphibious transports SAPC, which land on the beach at
  148/127; the protected engineer captures the Battle Lab GATECH 163/97
  (`Attack:BadGuy1 House/GATECH`: BadGuy3 has another at 15/89): `BL
  Captured` 3907 widens the map (action 40, 1,7,84,131). The conscripts
  re-board transport 1, land at 40/89 below the Weather Control Device's
  plateau and force-fire GAWEAT 17/95: `WCD Destroyed` (event 48 on its
  tag) 11139, `Winner` 11214, won at 11304.
- Trainer functions (logged): Reveal, Invincible, Add Credits x3,
  Instant Build, Fast Units, Full Power at 1000-1007; Protect on the
  engineer, the transports and the conscripts.
- Loss: `SOV10T.lose`: the same landing, then the conscripts attack the
  lab (Damage Boost on): `BL Destroyed` 3755, `Loser` 3800, lost at 3890.
- Movies: 117 (`Weather Control Device`) in the win; none in the loss.
- Notes: `WCD Captured` (the bonus win) cannot fire: GAWEAT has
  Capturable=false in rules.ini and the map overrides only Strength and
  Armor, so it is the same in retail. `Turn On` gives the WCD to BadGuy3
  at 8723; force-fire works for either owner. `Winner` sits on a
  repeating tag (persistence 2) and fires again at 11289, during the
  outcome wait.
- Unhandled actions: none.
- Parity: HD and no-HD trigger logs identical (won at 11304 both).

## SOV11S (Moscow: Yuri's base)

- Route `SOV11S.win` (from `SOV11S.route`). The Kirovs, the Apocalypse
  tank and the Rhinos force-fire Yuri's CARUS03 46/43 (BadGuy3):
  `Play IC Movie` 2700, `Yuri Defeated` (event 7 on its tag) 7003,
  `MISSION VICTORY` 7153, won at 7243.
- Trainer functions (logged): Reveal, Invincible, Damage Boost.
- Loss: `SOV11S.lose`. The MCV deploys by itself by 3700, so the tanks
  force-fire the Construction Yard (`ForceClick:NACNST/3`: the three
  enemy yards count first) from 3800; the ground forces then attack
  Yuri's base unprotected, and the yard's survivor engineer walks into
  it from 5100: `Lose Condition 1` (event 11) 8368, `MISSION FAIL`
  8428, lost at 8518. Trainer: Reveal only.
- Movies: 119 (`Play IC Movie`) in the win.
- Unhandled actions: none.
- Parity: HD and no-HD trigger logs identical (won at 7243 both).

## SOV12S (the Chronosphere)

- Route `SOV12S.win` (from `SOV12S.route`). A base with a War Factory
  (placed ten cells out) and a Battle Lab, Invincible on, eight Kirovs
  sent at the Chronosphere GACSPH 68/129 (BadGuy3) with force-fire
  every 400 frames: `Win Condition_Timer` (event 48 on its tag) 7200,
  `Ending Movie 1` 7230, `Win` 7335, won at 7425.
- Trainer functions (logged): Reveal, Invincible, Add Credits x3,
  Instant Build, Fast Units, Full Power, Tech Boost at 1000-1008.
- Loss: `SOV12S.lose` (`1000:Probe`, censuses only) leaves the player
  alone; the Allied attacks destroy the base (the Barracks and the
  power plant by 6000): `Lose Condition` (event 11) 6392, lost at 6482.
- Movies: 121 (`Text Trigger 1`), 141 (`Ending Movie 1`).
- Unhandled actions: none.
- Parity: HD and no-HD trigger logs identical (won at 7425 both).

## Owner checks (2026-12-09)

- SOV06T: the early win is the map's condition (event 55 needs no
  BadGuy1 and no KoreanFleet ships; the fleet's house has none before it
  arrives). Kept.
- SOV10T: GAWEAT is not capturable in retail rules; kept (owner).
