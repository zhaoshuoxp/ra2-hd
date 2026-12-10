# W4: the Yuri's Revenge campaign (started 2026-12-09)

Played as in `W4-allied.md`: mouse-order routes (`w4/routes/<MAP>.win`,
`.lose`) through `phase3/tools/run_mission.sh` on Normal; a route says
when it uses a trainer function; the mission's own triggers fire by
themselves. Parity: the same route with and without HD art gives
byte-identical trigger logs.

## ALL01UMD (Time Shift)

- Route `ALL01UMD.win` (from `ALL01UMD.route`). Input unlocks at 1470
  (`Return_Control`); the engineer starts inside the IFV, which unloads
  at 1520. Engineers capture the power plants CAPOWR03/04 and then
  CAPOWR07/08 (`Power_Online` 5120, `Really_Play_Movie` 5646); the
  IFVs stand under the Kirov so their attack hits it (an attack on it
  from afar lands on the ground cell), the Apocalypse tanks fall
  (`Apocs_Gone` 9344, `Enter_Tanya` 9419). Tanya plants C4 on the
  reactor NANRCT first, then on the Psychic Dominator YAPPPT (a click
  on YAPPPT is dropped while the reactor and its guards stand; noted as
  an open question): `Check_New_Dom` 14813, `WeWin` 14963, won at
  15053.
- Trainer functions (logged): Reveal, Invincible, Add Credits x2,
  Instant Build, Fast Units at 1500-1505.
- Loss: `ALL01UMD.lose`. Reveal and Damage Boost at 1500-1501; from
  1600 the tanks force-fire the time machine CATIME01:
  `Time_Machine_Hit` 1627, `Time_Machine_Attacked` 1672,
  `Time_Machine_Boom` 1688, lost at 1688.
- Movies: 2 (`Camera_Player_Base`), 4 (`Really_Play_Movie`).
- Unhandled actions: `Change_House_Yuri` (frame 15, action 14, change
  the house of the attached objects) reports not done; its tag is
  attached to no object in the map. `Power_Online` action 16 (reveal
  the map) reports not done after the trainer's Reveal.
- Parity: HD and no-HD trigger logs identical (won at 15053 both).

## ALL02UMD (Hollywood)

- Route `ALL02UMD.win` (from `ALL02UMD.route`). Input unlocks at 1725.
  The MCV deploys at 1812, a base (power, refinery, barracks, War
  Factory) goes up by 2280, and Grizzly tanks MTNK queue from 2400 (the
  first batch gives 8). Every 300 frames the tanks attack the nearest
  building of Yuri3 (the four grinders YAGRND), else of YuriCountry,
  else of Yuri2 (`Attack:<house>/@building`; the last click that finds
  a building wins): `Grinders_Gone` 7475, `New_Mission` 7700,
  `Main_Yuri_gone` 14840, `Yuri2_Gone` 20612, `Base_Gone` 20672,
  `Win_Check` 20673, `Mission_Over` 20823, won at 20913.
- Trainer functions (logged): Reveal, Invincible, Add Credits x3,
  Instant Build, Fast Units, Full Power, Damage Boost at 1800-1808.
- Loss: `ALL02UMD.lose`. `PlayerLose` needs every Americans unit and
  building destroyed (event 11). Reveal and Damage Boost at 1800-1801;
  the MCV deploys, the riflemen force-fire the yard, the GIs and then
  the whole force walk into the YuriCountry base (90/120):
  `PlayerLose` 4974, lost at 5064.
- Movies: 7 (`Start_Briefing`), 8 (`Grinder_Movie`), 9
  (`Carville_Comment`).
- Unhandled actions: `Easy_Money2` (repeats every 15 frames from 60)
  reports action 14 (change the house of the attached flak cannon
  NAFLAK to house 4) and action 60 as not done. `Grinder4_SnowFat` and
  `Grinder4_GreenMale` (loss run) report action 14 not done: their
  attached civilians were already gone.
- Parity: HD and no-HD trigger logs identical (won at 20913 both).

## ALL03UMD

- Route `ALL03UMD.win` (from `ALL03UMD.route`). The player has no
  Construction Yard but a War Factory, a barracks and 46 units.
  `Nuke_Gone` (event 48 on the YuriCountry nuclear silo NAMISL 48,89)
  enables `WeWin` 10 s later. The whole force and ten fresh Grizzly
  tanks attack the silo every 300 frames over the road (west along
  y 130, north along x 52): `Reshroud` 1365, `Main_Objective` 1800,
  `Alliance_Reinforcements` 3112, `Nuke_Gone` 4453, `WeWin` 4603, won
  at 4693.
- Trainer functions (logged): Reveal, Invincible, Add Credits x2,
  Instant Build, Fast Units, Damage Boost at 2000-2006.
- Loss: `ALL03UMD.lose`. `PlayerLose` needs every Americans unit and
  building destroyed (event 11). Reveal at 2000, Damage Boost on at
  2001; the force force-fires the eight player buildings in turn, then
  the units force-fire each other; Damage Boost off at 12000 and the
  survivors walk into the Yuri base (45/95): `PlayerLose` 13306, lost
  at 13396.
- Movies: 11 (`Nuke_Briefing`).
- Unhandled actions: none.
- Parity: HD and no-HD trigger logs identical (won at 4693 both).

## ALL05UMD

- Route `ALL05UMD.win` (from `ALL05UMD.route`). The opening input lock
  ends near 1455 (`__Welcome 2` 1395, `Intro Chaos Drone` 1455); at
  300 the trainer is not yet available. `It's Over Part 1/2` (event 11:
  every BadGuy1 / BadGuy2 object destroyed, units too) set locals 12
  and 13, and `Player Wins` waits for both. A War Factory goes up
  (45,85) and Grizzly tanks MTNK queue in batches; every 300 frames the
  tanks attack the nearest BadGuy1 object, else the nearest BadGuy2
  object (`Attack:<house>/@object`), and the destroyers and dolphins
  hunt the boomer submarine BSUB and BadGuy2's buildings: `Dead Cloning
  Vats` 18021, `Factories Gone BG1a-c` 28138-29083, `It's Over Part 1`
  29400, `Factories Gone BG2a-c` 33328-34273, `It's Over Part 2` 35896,
  `Player Wins` 35897, won at 35987.
- Trainer functions (logged): Reveal, Invincible, Add Credits x3,
  Instant Build, Fast Units, Full Power, Damage Boost at 1500-1508.
- Loss: `ALL05UMD.lose`. `It's Over : (` needs every Player House
  building destroyed (event 10). Reveal and Damage Boost at 1500-1501;
  the whole force force-fires the fourteen player buildings in turn
  (the destroyers take the shipyard GAYARD): `It's Over : (` 8968, lost
  at 9058.
- Movies: 20 (`__Welcome`), 22 (`Subs Are Coming`).
- Unhandled actions: none.
- Parity: HD and no-HD trigger logs identical (won at 35987 both).

## ALL04DMD

- Route `ALL04DMD.win` (from `ALL04DMD.route`). `Einstein Rescued
  (O)` (event 48 on the eight Arabs power plants YAPOWR 74-92/90-102)
  fires `EinsRescue1` (local 3). With the Yuri base still standing at
  that moment the win goes through `It's OVER!` (event 11: every
  YuriCountry object gone, Yuri himself included, and local 3 set) ->
  `It's Over! 2`. The MCV deploys and a base with a Robot Control Center
  GAROBO builds robot tanks ROBO (a first route with Grizzly tanks lost
  them to the psychic towers YAPSYT and the Psychic Dominator in the
  Yuri base). Every 300 frames the robot tanks attack the first live
  Arabs YAPOWR, else the nearest YuriCountry object: `Einstein Rescued
  (O)` 6807, `EinsRescue1` 6808, `PsyDomiV0` 6808, `Bye Bye PD` 12128,
  `Yuri's Gone` 22544 (event 10), `It's OVER!` 22573, `It's Over! 2`
  22603, won at 22693. A run that attacked only Yuri buildings stalled
  with Yuri himself (YURI 129,121) the last YuriCountry object.
- Trainer functions (logged): Reveal, Invincible, Add Credits x3,
  Instant Build, Fast Units, Full Power, Damage Boost at 2000-2008.
- Loss: `ALL04DMD.lose`. `It's Over : (` (event 11: every Americans
  unit and building destroyed; action 68). Reveal at 2000; the MCV and
  the start force walk unprotected into the YuriCountry base:
  `It's Over : (` 5320, lost at 5321.
- Movies: 16 (`START!`), 18 (`Tanya's Coming! 1`).
- Unhandled actions: none.
- Parity: HD and no-HD trigger logs identical (won at 22693 both).

## SOV02SMD

- Route `SOV02SMD.win` (from `SOV02SMD.route`). The player has three
  groups of Rhino tanks HTNK and V3 launchers and three flak tracks
  with infantry; the game is enabled at 976 (`_Briefing 7 (Enable
  Game)`). `_Win (Einstein Lab KIA)` (event 48 on Einstein's lab CALAB
  99,173) sets local 7 and `_Win (Einstein Chronosphere KIA)` (the
  Chronosphere GACSPH 98,177) local 8; `_Win (Check)` waits for both.
  Every 300 frames the whole force attacks the Chronosphere, then the
  lab (the last click that finds a target wins): `_Win (Einstein Lab
  KIA)` 2954, `_Win (Einstein Chronosphere KIA)` 3296, `_Win (Check)`
  3297, `_Win (Mission Over)` 3447, won at 3537.
- Trainer functions (logged): Reveal, Invincible, Damage Boost at
  1200-1202.
- Loss: `SOV02SMD.lose`. `_Lose` (event 11: every Player House unit and
  building destroyed). Reveal and Damage Boost at 1200-1201; the force
  force-fires its own tanks, launchers and flak tracks in turn, and
  from 8000 the survivors attack the nearest BadGuy1 building
  unprotected: `Chronosphere Transfer` 9359, `_Lose` 9872, lost at
  9962.
- Movies: none in the run (the opening briefing only).
- Unhandled actions: none.
- Parity: HD and no-HD trigger logs identical (won at 3537 both).

## SOV03UMD

- Route `SOV03UMD.win` (from `SOV03UMD.route`). The player has Rhino
  tanks HTNK, flak tracks HTK, terror drones DRON, conscripts E2, Boris
  and a SAPC; the input lock ends at 1965 (`SP1.5_Unlock Input`).
  `SP2.1_Destroyed_Beacon` (event 48 on BadGuy1's psychic beacon NAPSYB
  47,94) frees the Allies; `Destroyed_PsyDom` (event 48 on the Yuri
  Psychic Dominator YAPPET 61,20) sells the Yuri base off and sends
  every Yuri unit in; `Complete_Objective 3` (event 9: no YuriCountry
  unit left) enables `Player Wins`. Every 300 frames each unit type
  attacks the nearest YuriCountry unit, then the Dominator, then the
  beacon (the last click that finds a target wins):
  `SP2.1_Destroyed_Beacon` 3089, `Destroyed_PsyDom` 7407,
  `Complete_Objective 3` 8856, `Player Wins` 8901, won at 8991.
- Trainer functions (logged): Reveal, Invincible, Damage Boost at
  2000-2002.
- Loss: `SOV03UMD.lose`. `Player Loses` (events 10 and 9: no Soviets
  building and no Soviets unit left). Reveal and Damage Boost at
  2000-2001; the force force-fires the three player buildings in turn,
  then walks unprotected to the psychic beacon (its mind control takes
  the units): `Player Loses` 8776, lost at 8866.
- Movies: 40 (`SP1.1_Movie_Zofia Brief`), 41 (`SP1.2_Movie_Yuri
  Threat`) in both runs; 42 (`SP2.7_Movie_Tanya Intro`) in the win.
- Unhandled actions: `_Setup_Yuri Inits 2 Bio` (frame 1) runs action 80
  (reinforce team `TM_BG2_6 Initiates into Bio`, 5 INIT, at waypoints
  AI-AT) twelve times; one reinforcement is placed and eleven report
  not done. Each waypoint is next to a BadGuy2 Bio Reactor YAPOWR, so
  the all-infantry team takes the engine's leave-through-a-nearby-building
  path (the port of 65D9E6) and the reactor refuses the members. Not
  checked against the retail game; an owner question, not a route issue. `Destroyed_PsyDom` action 16 (reveal the map) reports not
  done after the trainer's Reveal.
- Parity: HD and no-HD trigger logs identical (won at 8991 both).

## ALL06UMD (London)

- Route `ALL06UMD.win` (from `ALL06UMD.route`). The Yuri base lies
  outside the playable area until the Parliament CALOND04 (91,114)
  outlives five Yuri waves (`Yuri Wave Attack 5 Dead` -> `Setpiece
  2_Treaty Movie` -> `Setpiece2_Unlock Ready`, action 40 widens the
  map); the Parliament falls at 25% health and the player's own fire
  counts, so Damage Boost waits until 30000. The MCV deploys; robot
  tanks ROBO (immune to mind control) attack the YuriCountry ground unit
  nearest the Parliament, six Patriot batteries NASAM ring it, and
  eight IFVs FV shoot down the floating discs. From 30000 the robots
  take the Yuri base: `Detect_Yuri Facts Dead` (event 17: no
  YuriCountry factory) 40536, `All to Hunt_Yuri` 40581,
  `Conditions_Win` 40592, `Player Wins` 40667, won at 40757.
- Trainer functions (logged): Reveal, Invincible, Add Credits x3,
  Instant Build, Fast Units, Full Power, Build Anywhere at 2000-2008;
  Damage Boost at 30000.
- Loss: `ALL06UMD.lose`. Reveal and Damage Boost at 2000-2001; the
  whole force force-fires the Parliament (`Parliament Attacked by
  Player` 2092, `Parliament @ 25% Health` 2250, `Parliament Destroyed`
  2265): `Player Loses` 2295, lost at 2385.
- Movies: 24 (`Movie1_Briefing`) in both runs; 25 (`Yuri Taunt_Med`)
  and 26 (`Setpiece 2_Treaty Movie`) in the win.
- Unhandled actions: none.
- Parity: not byte-identical. Both runs win (HD at 40757, no-HD at
  41237) through the same win chain with the same movies; four
  fight-driven triggers (`Wave Attack Prod`, `Parliament Attacked 2/3`,
  `5 Minute Tolls`) fire at other frames or not at all. The robots'
  attack clicks aim at moving Yuri units, and the match's picker finds
  a unit under the pointer from its drawn art, which differs between
  the HD and retail sprites, so a click that attacks in one run moves
  in the other (first at 22045). An earlier difference, a click on a
  cell the view cannot scroll onto, is fixed in the route harness
  (`a832add50`: such a click is skipped and logged).

## SOV04DMD

- Route `SOV04DMD.win` (from `SOV04DMD.route`). The input lock ends at
  2175 (`Hey! Intro UNLOCK`). The conscripts walk into the bar
  (`Romanov Found!` 4867); Romanov appears with a Yuri clone after him
  (`Romanov Rescue Movie 2` 5662, `Romanov Captured` 6448, `Romanov
  Slave` 6449); the base's defences kill each clone and free him
  (`Romanov Free` 7031; the clone respawns every 20 and is killed
  again). A base builds up to a Battle Lab and Boris; from 8400
  Romanov, invincible, walks to the airport cell 103,20 (103,18 lies
  under the airport's foundation, where a click finds the building):
  `It's Safe?` 9046, `It's Over!` 10004, `Romanov Flies Away!` 10005,
  `Romanov Flies Away 2` 10292, won at 10382.
- Trainer functions (logged): All Tech (the map sets Boris's
  TechLevel to 11), Reveal, Invincible, Damage Boost, Add Credits x3,
  Instant Build, Full Power, Build Anywhere at 2199-2208.
- Loss: `SOV04DMD.lose`. The same base and conscripts without Boris;
  Invincible goes off at 5790 and from 5800 the conscripts and the
  Rhinos force-fire on Romanov: `Romanov Killed` (event 61) 5845, lost
  at 5935.
- Movies: 45 (`Hey! Intro here! 1b`), 46 (`MV Yuri Calling Rom`), 47
  (`Romanov Rescue Movie`) in both runs.
- Unhandled actions: none.
- Parity: HD and no-HD trigger logs identical (won at 10382 both).

## SOV07TMD (Yuri's castle)

- Route `SOV07TMD.win` (from `SOV07TMD.route`). `Castle Attacked` (on
  Yuri's Castle CATRAN03 65,67) is linked to `_Win (Bldgs KIA)`
  (event 48: the castle destroyed). The MCV deploys where it lands
  (`Player Deployed MCV` 1048). With All Tech the Soviet Construction
  Yard builds an Allied War Factory and a Robot Control Center, and
  robot tanks ROBO (immune to the psychic towers' mind control, range
  7, which would take tanks or V3s) attack the nearest BadGuy1 object,
  then the castle: `Castle Attacked` 5311, `_Win (Bldgs KIA)` 5654,
  `_Win (Cheer)`, `_Win (Free Allies)` and `_Win (Free Soviets)` 5699,
  `_Win (Game Over)` 5834, won at 5924.
- Trainer functions (logged): Reveal, Invincible, Damage Boost, Add
  Credits x3, Instant Build, Fast Units, Full Power, Build Anywhere,
  All Tech at 1000-1010.
- Loss: `SOV07TMD.lose`. Reveal at 1000; the MCV stays undeployed and
  the whole force walks unprotected into Yuri's base, where the psychic
  towers take it: `_Lose` (event 11) 3104, lost at 3194.
- Movies: 55 (`Briefing Begin`) in both runs.
- Unhandled actions: none.
- Parity: HD and no-HD trigger logs identical (won at 5924 both).

## SOV06LMD (the Moon)

- Route `SOV06LMD.win` (from `SOV06LMD.route`). `Fire Sale A`, `B` and
  `C` (event 57: no building of a type left) set locals 1-3 once the
  Americans have no YABRCK, YACNST, YAWEAP or YAPOWR, the Alliance no
  YABRCK, YAWEAP or YAPOWR, and YuriCountry no YABRCK, YACOMD, YACNST,
  YAWEAP or YAPOWR; `Fire Sale` then runs `Fire Sale Countdown` and
  `It's Over!`, which enables `It's Over! 2` (win). The input lock ends
  at 1785 (`_welcome! unlock`). The MCV lands at 118,145, where it
  cannot deploy (`Place to Build`); it deploys at 134,132 (`Soviet MCV
  Exists` 2523). The base builds up to a Battle Lab and Apocalypse
  tanks APOC, which attack the Americans' targets, then the Alliance's,
  then YuriCountry's: `Fire Sale A` 9176, `Fire Sale B` 12240, `Lunar
  Destroyed` 15346, `Fire Sale C` 20672, `Fire Sale` 20673, `Fire Sale
  Countdown` 21573, `It's Over!` 21574, `It's Over! 2` 21694, won at
  21784.
- Trainer functions (logged): Reveal, Invincible, Damage Boost, Add
  Credits x3, Instant Build, Fast Units, Full Power, Build Anywhere,
  All Tech at 1790-1800.
- Loss: `SOV06LMD.lose`. Reveal at 1790; the MCV stays undeployed and
  the force walks unprotected into the Americans' base (72,100): `It's
  Over : (` (event 11) 4688, lost at 4778.
- Movies: 52 (`_welcome!`) in both runs.
- Unhandled actions: none.
- Parity: HD and no-HD trigger logs identical (won at 21784 both).

## SOV05UMD

- Route `SOV05UMD.win` (from `SOV05UMD.route`). On Normal,
  `Destroyed_Sub Pen` (event 48 on the Yuri Sub Pen YAYARD 136,149)
  enables `_Win Conditions_Ez/Med`, `Completed_Obj 2_Ez/Med`, the camera
  to Iris, Zofia's movie and `_Winner`. The player has a fleet
  (Dreadnoughts DRED, subs SUB, giant squids SQD, hydrofoils HYD) and
  three amphibious transports; the input lock ends at 1590
  (`SP1.37_End/Unlock`). The subs and squids attack the nearest
  YuriCountry unit; the Dreadnoughts sail to 122,150 (open water 14
  cells from the Sub Pen: an attack order on the far Sub Pen leaves
  them guarding where they are) and from 16000 attack it:
  `Destroyed_Sub Pen` 16314, `_Win Conditions_Ez/Med` 16359,
  `Completed_Obj 2_Ez/Med` 16389, `SP2.2_Movie_Zof RE Iris` 16674,
  `_Winner` 17199, won at 17289.
- Trainer functions (logged): Reveal, Invincible, Damage Boost at
  1600-1602.
- Loss: `SOV05UMD.lose`. Reveal at 1600; the whole force, the
  transports with their passengers too, sails unprotected to the water
  by the Sub Pen: `Detect_MCV Trans Dead` 4117, `_Loser` (event 11)
  8368, lost at 8458.
- Movies: 49 (`SP1.1_Movie_Zof Intro`) in both runs; 50
  (`SP2.2_Movie_Zof RE Iris`) in the win.
- Unhandled actions: none.
- Parity: HD and no-HD trigger logs identical (won at 17289 both).

## SOV01UMD (Time machine)

- Route `SOV01UMD.win` (from `SOV01UMD.route`), four stages. Stage 1:
  the fleet sinks the Allied carriers and destroyers and the Grand
  Cannons GTGCAN (`Complete_Objective 1` 1857, Zofia's time machine
  movie 2381). Stage 2 (input back at 4296): Full Power, an engineer
  takes the power plant GAPOWRF, the force destroys the pillboxes round
  the time machine and an engineer enters CATIME01 (`Complete_Objective
  2` 5619, `3` 5770); the time machine jumps (the Cretaceous, movie
  6205, then San Francisco, movie 9340). Stage 4 (input back at 10210):
  engineers enter Soviet2's Construction Yard NACNST, the base builds a
  Radar and a Battle Lab and the War Factory an amphibious transport
  SAPC; the SAPC drives to Boris at 141,101, Boris boards it (in limbo
  by 15550), it sails to the shore at 50,66 under the Psychic Dominator
  YAPPPT 39,69 and unloads, and Boris attacks YAPPPT every 150 frames;
  his MiGs destroy it: `SP3.6c_Psy Dom 2 Dead` 20608, `Complete_Objective
  4` 20623, `_End_Win` 20683, won at 20773.
- Trainer functions (logged): Reveal, Invincible, Damage Boost at
  1010-1012; Full Power at 4300; Reveal (the map is reshrouded at 9295),
  Add Credits x3, Instant Build, Build Anywhere at 10400-10405.
- Loss: `SOV01UMD.lose`. Stage 1 as in the win; from 4330 the Rhino
  tanks and conscripts force-fire the neutral time machine: Zofia's
  warning (`Audio_Don't Attack Time` 5956), `Time Machine Neutral` 6112,
  `_End_Lose` 6337, lost at 6427.
- Movies: 34 (`SP2.9_Movie_ZofTimeMach`) in both runs; 35
  (`SP3.7_Movie_ZofiaDino`) and 36 (`SP4.7_Movie_ZofSanFra`) in the win.
- Unhandled actions: `SP3.6d_House 2 Allies` (5936, action 14, change
  the house of the attached objects) reports not done; its tag is
  attached to no object in the map (as `Change_House_Yuri` in ALL01UMD).
  `SP4.6d_Place Civilians` (9251) places nine of its ten civilian teams;
  the eighth (waypoint EL, 78,116) reports not done: the route's
  refinery stands on that cell.
- Engine finding: the units the given Naval Yard NAYARD finishes stay
  "done" in the yard and never come out (no placement is ever tried), so
  the route builds no ships there; the War Factory's SAPC comes out.
- Parity: HD and no-HD trigger logs identical (won at 20773 both).

## ALL07SMD (Antarctica)

- Route `ALL07SMD.win` (from `ALL07SMD.route`). `Win_Check` (event 9
  for Yuri2 and for YuriCountry: no unit left) enables `PlayerWin`. The
  player arrives with five engineers on the western peninsula; the Yuri
  bases lie on ice plateaus ringed by cliffs that no ground or hover
  path reaches. Engineers take the Construction Yard (`Conyard_Fixed`
  1078) and the reactor (`Reactor_Fixed` 1149); with All Tech the yard
  builds power plants, barracks, a refinery and four Air Force Commands
  on the plateau round it (`PlaceAt`). Twelve Harriers ORCA attack
  Yuri2's nearest unit every 600 frames, then YuriCountry's barracks,
  War Factory, Construction Yard, nearest unit or object; Rocketeers
  JUMPJET (flying over the cliffs and out of the psychic weapons' reach;
  twelve, then six every 1500 frames, 73 alive at the end) attack
  Yuri2's nearest unit, then YuriCountry's, every 300 frames.
  `Yuri_ConYard_Gone` 59400, `Win_Check` 61144, `PlayerWin` 61294, won
  at 61384. The initiates inside the Bio Reactors (30 YuriCountry, 8
  Yuri2) are in limbo and do not count for event 9.
- Earlier tries: robots could not reach the plateaus; Harriers alone
  kill about one unit per 1000 frames (their missiles are poor against
  infantry, and sent between the two bases they turn round before they
  get to either).
- Trainer functions (logged): Reveal, Invincible, Add Credits x3,
  Instant Build, Fast Units, Full Power, Damage Boost, Build Anywhere,
  All Tech at 1000-1012.
- Loss: `ALL07SMD.lose`. The win route's opening without Invincible;
  ten GIs force-fire the captured Construction Yard from 3400:
  `Player_Lose_Tierra` 4170 (event 61, the player has no NACNST),
  `Announce_Tierra_Lose` 4245, lost at 4335.
- Movies: 28 (`Camera_Start`) in both runs.
- Unhandled actions: `Change_to_USSR` (frame 0, action 36, change every
  object of the trigger's house to house 13) reports not done: the
  map places no Americans object, so there is nothing to change.
- Parity: not byte-identical, as in ALL06UMD. Both runs win (HD at
  61384, no-HD at 43352) through the same win chain (`Yuri_ConYard_Gone`,
  `Win_Check`, `PlayerWin`) with the same movie; the route's steps and
  the trigger logs agree until 29622, where a Rocketeer attack click on
  a moving Yuri2 slave SLAV finds it under the pointer without HD and
  not with HD (the picker tests the drawn art), so the HD Rocketeers
  move instead of attacking and the fight runs on differently.

## Owner checks (2026-12-09)

- SOV01UMD: no shipyard is visible at the start; fine (owner).
- SOV03UMD: the only trigger sending Yuri's initiates into the reactors
  is `_Setup_Yuri Inits 2 Bio` (event 47, scenario time 0): it runs once,
  at the start, not after the map grows, and no later trigger sends any.
  11 of its 12 teams are refused by the reactor beside their waypoint
  (the port of 65D9E6); not checked against retail.
- SOV05UMD: Dreadnoughts given an attack on the far Sub Pen (about 130
  cells) drop it: their range is 25 (MinimumRange 8), so FootClass's
  approach search (the port of 4D5690) rings the Sub Pen 25-8 cells out
  and every ring cell fails the zone-cost tests (the water route there is
  far longer than the straight line); the exhausted arm drops the target
  and sends them to a fallback cell. Submarines (short range) find a cell
  next to the Sub Pen and go. The retail algorithm; kept. From open water
  14 cells off (122,150) the attack order works.
- SOV05UMD Yuri bust head: fixed in art (W5-campaign-art.md).
