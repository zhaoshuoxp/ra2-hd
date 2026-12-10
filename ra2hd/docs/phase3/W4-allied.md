# W4: the RA2 Allied campaign (started 2026-12-08)

Each mission is played by a mouse-order route (`w4/routes/<MAP>.win`,
`.lose`) through `phase3/tools/run_mission.sh` on Normal: the trainer
test steps select by type and click objects and cells through the
match's own mouse path (`Click:`, `ClickCell:`, `CommandBar:` for the
bar's buttons). A route says when it uses a trainer function; the
mission's own triggers always fire by themselves. Parity: the same route
with and without HD art gives byte-identical trigger logs.

## ALL01T (Lone Guardian: New York)

- Route `ALL01T.win`, no trainer functions, after the Electron app's
  replay `all01-source-commands-v15.json`: Tanya C4s the four
  dreadnought transports (Objective 1 at 2616), the GI paratroopers land
  deployed and are undeployed (`CommandBar:4`), everyone walks to Fort
  Bradley (the base changes hands at 8169, Objective 3 at 8949), a
  barracks, an engineer and 16 GIs; the GIs attack-move onto the V3
  salvo west of the fort; the engineer repairs the bridge at the hut
  80/48 (`Disable Bridge Destroyed`, 11469); the GIs take the two sentry
  guns; Tanya C4s the base. `Enable Victory` 17960, `Mission Victory`
  18110, won at 18200.
- Loss: `ALL01T.lose` sends Tanya at the sentry guns alone; she dies,
  `Enable Failure` 13269, `Mission Failed` 13344, lost at 13434.
- Movies: the three radar movies A01_p01e..p03e play (TAction 100).
- Unhandled actions: none. The log's `TMP draw dimensions unavailable`
  tiles are ones the map does not use (0 of 858 missing).
- Parity: HD and no-HD trigger logs identical (won at 18200 both).
- Score: VERA's retail score page; the Electron app has no HD score art
  either (it draws the retail SHPs). In a wide window the page now has
  the Electron backdrop widened (`W2-screens.md`).

## ALL02S (Colorado Springs)

- Route `ALL02S.win` (written as `ALL02S.route`, one step a line, turned
  into the script by `phase3/tools/route_steps.py`, which sorts by
  frame: the test switch runs steps in the written order). As the
  mission's hint says, Tanya (the Germans', a house the map puts in the
  player's control) C4s the two Nod flak cannons from inside the base's
  east wall gap (71/85..89); the three engineers walk to a safe spot
  east of the lake, two die on the way, which drops six more (`Drop More
  Engies` 2184); one enters the chapel through the gap (`American
  Captures 1st` 3158, Objective 1, the win check `0913BE4C` armed), and
  others take the Construction Yard, War Factory, Refinery and Barracks.
  22 Grizzlies take the four Confederation sentry guns, the gate, the
  guard post and the Russian base; the late clean-up attacks whatever
  either house still has (`Attack:<house>`; the AI's two refineries
  were the last). `Player Wins` 20488, `Player Wins - End` 20638, won
  at 20728.
- Trainer functions (logged): Protect on Tanya at 3400 (the Russian
  hunt reached her at 12760 in an unprotected run and ended the game),
  Fast Units (3 s) and Add Credits (10,000) at 5000 for the 22 tanks.
- Loss: `ALL02S.lose` walks Tanya straight at the flak past the sentry
  gun; `Tanya Dead` 1280, lost at 1370.
- Movies: radar movie A02_p01e plays. The Harrier / Tanya air movie
  branch (`Airplanes are US`) is disabled by `Airplanes Destroyed` at
  5281, as the map's own timer does when the British planes are gone.
- Unhandled actions: none.
- Parity: HD and no-HD trigger logs identical (won at 20728 both).
- Found and fixed on the way (topic 29, 1465dc502): the trainer's heal,
  protect, invincible, damage boost, heal all and veteran all took only
  the local house's objects, so Tanya (the Germans') could not be
  protected; they now take every house the player commands. The test
  switch's `Select:` does the same, and gains `CommandBar:`, `Census:`
  and `Attack:`.

## ALL03U (Hail to the Chief: Washington)

- Route `ALL03U.win` (from `ALL03U.route`). The opening locks input
  until about frame 600 (`!!Lock/Reveal`, `UnlockInput`). The route
  builds three power plants, a barracks, a refinery and a war factory
  next to the Construction Yard, then 25 Grizzlies; they take the
  Russian2 base south of the river (`Attack:Russian2 House`, its last
  refinery at 6801, `Russia2Hunt` 6960), then drive at the psychic
  beacon NAPSYB 75/34 (`RevealBeacon` 7666, `BeaconDestroyed` 8507).
  The President's exit follows on its own: `MoveCam2WhiteHouse` 8522,
  `SSExit-CopterFliesOn` 8597, `PresExits` 8702, `PlayMovie` 8703,
  `Dugan&SSBoardHeli` 9213, `GameEnds` 9363, won at 9453.
- Trainer functions (logged): Add Credits twice (to 30,000), Instant
  Build and Fast Units (3 s) at 900. The mission starts with 100
  credits; the Electron app's replay built the same base by hand.
- Loss: `ALL03U.lose` sends the same tanks to force-fire on the White
  House (CAWASH01 77/13, tag `PlayerLoss2`): `WhiteHouseDestroyed`
  8620, lost at 8710.
- Movies: radar movie A03_p01e plays at the President's exit.
- Unhandled actions: none. The 369 `TMP draw dimensions unavailable`
  lines are the same urban tile set entries as ALL01T's.
- Parity: HD and no-HD trigger logs identical (won at 9453 both).

## ALL04U (Chicago)

- Route `ALL04U.win` (from `ALL04U.route`). The five (of six)
  surviving destroyers sink both grand cannons on the piers (by 1800)
  and shoot at the beach sentry guns 91/97 and 86/113; the landing
  craft carrying the MCV lands on the ore beach at 92/92 and unloads it
  (`CommandBar:4`, `Hint-MCV` 5208, which also disarms the MCV-sunk
  loss). The beach is all ore, so the MCV drives to 82/94, the nearest
  cell its deploy takes (`DeployScan`), and deploys:
  `ConYdBuilt-Obj2Movie` 6016 (Objective 1, the landing reinforcements:
  Grizzlies, GIs, rocketeers), `CountdownBegins` 6467. A base and 25
  Grizzlies follow; the psychic amplifier NAPSYA 43/82 stands on an
  island in the river, so the tanks stop at the south bank while the
  destroyers and the rocketeers reach it: `AmplifierDestroyed` 10967,
  the siren 76 s later (`PlayerWin3 (Siren)` 12107), `PlayerWin4
  (DeclareWin)` 12122, won at 12212 (the delayed ending the Electron
  notes describe).
- Trainer functions (logged): Add Credits twice (to 30,000), Instant
  Build and Fast Units (3 s) at 6500, after the Construction Yard.
- Loss: `ALL04U.lose` sails the landing craft with the MCV at the
  grand cannons before the shore is clear: `PlayerLoss3` (MCV sunk)
  1270, lost at 1360.
- Movies: radar movies A04_p01e and A04_p02e play.
- Notes: `GrabMCV` springs every 5 s until the MCV is unloaded (a
  repeating trigger whose team cannot recruit the MCV inside the
  landing craft); `Hint-MCV2` then ends it.
- Unhandled actions: none.
- Parity: HD and no-HD trigger logs identical (won at 12212 both).

## ALL05S (Siberia)

- Route `ALL05S.win` (from `ALL05S.route`). Tanya walks ahead into the
  Red base (104/106, then 102/98) and the three spies follow to the
  battle lab NATECH 100/94: `BattleLab Entered` 3314 (all three go in,
  so `Spies Dead 1` 3336 calls the next spy helicopter), `Objective 1
  Complete` 3794, `Resize Player View` 3929, `Objective 2 Given` 4184
  with the Orange and Yellow patrols. Tanya then C4s the Orange silo
  NAMISL 56/63 (its ring is open on the west): `Nuke 2 Destroyed`
  6255. The Yellow silo 65/40 stands inside a closed wall ring
  (64-68/39-43), so infantry cannot reach it; Tanya shoots the barrels
  CAMISC01 45/86 (`Prisoners 1` 8043), which free the Allied prisoners
  (a Grizzly and four GIs, `Prisoners 1b` 8073). The Grizzly drives in
  legs (79/47, 79/41 through the east gap 77/40-41, 70/42) and shells
  the silo over the wall: `Nuke 1 Destroyed` 11704, `Victory 1` 11705,
  `Victory 2` 11855 (the map's 10 s delay), won at 11945.
- Trainer functions (logged): Reveal at 500 and again at 6450 (after the
  map grows); Protect on Tanya and the spies at 511/516 and on the
  freed Grizzly at 8201.
- Loss: `ALL05S.lose` walks Tanya, unprotected, at the battle lab past
  the Tesla coils: `Tanya Dies` 2096, `Mission Failed` 2246, lost at
  2336.
- Movies: radar movies A05_p03e and A05_p01e play.
- Notes: one long move order to a far cell stops at the nearest
  reachable cell short of it (Tanya at 67/62 below the Yellow plateau);
  the same trip in legs works. After the lab, each spy helicopter's
  three spies stand at the landing zone 111/140 and die there within
  ~100 frames, so the `Spies Dead` chain repeats every ~500 frames
  (EVA "need spies" lines); no trigger in the map turns that chain off
  after Objective 1, so this reads as map behaviour (not checked
  against retail).
- Unhandled actions: the W1 sweep's "80 x2" are `Red Patrol 7`
  (team 0A55D54C) and `Red Patrol 5` (team 08AF15E0) at frames 1-2:
  both are all-infantry Reinforcement-at-waypoint actions at waypoint
  X 95/106, next to the Red refinery; VERA takes the native
  building-exit path (65D9E6) there, the exit refuses and the action
  returns false, so those two patrols never appear. No effect on the
  route.
- Parity: HD and no-HD trigger logs identical (won at 11945 both).

## ALL06U (Washington DC: the Pentagon)

- Route `ALL06U.win` (from `ALL06U.route`). The MCV lands in a landing
  craft (`LCRF` reaches the beach at 1579); it is still aboard at 1700,
  so it is moved off at 2700 (92/155) and deployed at 2951 by the
  Pentagon. A base (power, barracks, refinery, war factory) and 25
  protected Grizzlies follow; the tanks are sent at the south Soviet
  base (BadGuy2, 110-126/111-132) in legs, then at the north and west
  bases (BadGuy1) building by building, then at both houses' last
  objects: `_Win Occurs` (event 11 for both houses) 33896,
  `_Win Game Over` 33971, won at 34061.
- Trainer functions (logged): Reveal at 500; Add Credits x2, Instant
  Build and Fast Units after the Construction Yard (3400-3403); Protect
  on each Grizzly wave.
- Loss: `ALL06U.lose` (from `ALL06U.lose.route`). `_Loss (Pentagon)`
  (event 48 on the tag of the Pentagon and every Player defense) is
  disabled by `Player Takes Command` at 1579, before any Player unit
  exists, and the untouched base holds to 54000; so the loss is
  `_Loss (Player Only)` (event 11). Five Grizzlies force-fire every
  Player object type in turn, then drive at BadGuy2: `_Loss (Player
  Only)` 16112, `_Loss Game Over` 16187, lost at 16277.
- Movies: radar movie A06_p02e plays.
- Notes: BadGuy2 engineers captured the player's Construction Yard and
  War Factory once in an early try (before the Grizzlies were
  protected); the final route keeps the tanks by the base until the
  south base falls. Unprotected Grizzlies are wiped out on the way.
- Unhandled actions: action 32 (destroy attached objects, frame 0) and
  action 36 (in `0A1FBADC`, the landing craft trigger, 1579) return
  false; neither has anything left to act on and the route is not
  affected.
- Parity: HD and no-HD trigger logs identical (won at 34061 both).

## ALL07T (Hawaii)

- Route `ALL07T.win` (from `ALL07T.route`): an early win. At the start
  BadGuy1 owns a single building, the sentry gun NALASR 92/206 on
  Niihau (the garrisoned civilian CAMSC08 beside it, also BadGuy1's,
  does not count for event 10). From 900 the destroyers, Aegis cruisers
  and carriers are sent at it every 300 frames; the carriers' Hornets
  destroy it: `_Win Occurred` (event 10, all BadGuy1 buildings) 3360,
  `_Win Game Over` 3435, won at 3525, before `Niihau Captured` (3480)
  and the Soviet MCV.
- The designed flow was seen in an untouched probe: `Niihau Defenders`
  1763, `Niihau Captured`/`Niihau Lost` 3496, `Niihau Invaders MCV Go`
  4174, `BG1 Production Start` 4560; by 15000 BadGuy1 has a full base
  on Niihau (NACNST 71/191, NAYARD, 8 Dreadnoughts, 5 subs).
- Trainer functions: none.
- Loss: `ALL07T.lose` plays untouched; the Soviet raids grind Pearl
  Harbor down: `_Loss Occured` (all Player objects) 32944, lost at
  33109.
- Movies: radar movie A07_p01e plays.
- Unhandled actions: `Niihau - Just Die Already` (3788) action 32
  (destroy attached objects) returns false: nothing attached is left.
- Parity: HD and no-HD trigger logs identical (won at 3525 both).

## ALL08U (St. Louis)

- Route `ALL08U.win` (from `ALL08U.route`). Tanya (protected) walks
  round the east side in legs (92/60, 90/95, 62/92, 50/89) and C4s the
  psychic beacon NAPSYB 47/100: `Psychic Beacon KIA` 4738; the GIs,
  engineers and tanks come back to the player (`Evil Redeemed 4`,
  `Cons & Techs Redeemed`, 5066-5363) and reinforcements land (5682-
  5835, the prism tank movie at 5736). The MCV is still on its landing
  craft at 6600, so it is moved off to 106/86 and deployed at 7002. A
  base and 25 Grizzlies follow; every wave is protected before its
  order, and the tanks are sent at BadGuy2's and then BadGuy1's
  buildings type by type, then at each house's last objects:
  `BG2 Bldgs KIA` 24520, `BG1 Bldgs KIA` 29720, `_Win Occurred`
  (event 11 for both houses) 29784, `_Win Game Over` 29859, won at
  29949.
- Trainer functions (logged): Reveal at 500; Protect on Tanya at 511;
  Add Credits x2, Instant Build and Fast Units after the Construction
  Yard (7500-7503); Protect on each Grizzly wave from 9800.
- Loss: `ALL08U.lose` sends Tanya, unprotected, straight at the beacon
  (50/89): `_Loss (Tanya KIA)` 3296, `_Loss Game Over` 3371, lost at
  3461.
- Movies: radar movie A08_p02e plays.
- Notes: a first try protected the tanks only once; the ones finished
  after that order were not protected and died. The MCV deploy also
  failed while the MCV was aboard (the same as ALL06U).
- Unhandled actions: `Engineers Back to Player` (5066) and `Engineerland
  Revert to Player` (5103) action 36 (change all of a house's objects)
  return false, and the first `Cons & Techs Redeemed` (5253) action 14
  (change house of attached objects) returns false; the trigger repeats
  and succeeds at 5267. The route is not affected.
- Parity: HD and no-HD trigger logs identical (won at 29949 both).

## ALL10S (Poland: Einstein)

- Route `ALL10S.win` (from `ALL10S.route`). The Soviet invasion
  (`_6 Begin Sov Invasion` 2589) destroys the three German camps
  (`German1-3 KIA` 2944-3184, `Objective Statements` 3184); the three
  Soviet houses then build bases where the camps were and storm the
  Allied base. With the trainer the base holds; 25 Grizzlies built from
  1000 are sent at BadGuy3 (east, 145/70), BadGuy2 (north, 109/38) and
  BadGuy1 (west, 79/56) building type by type, then at each house's last
  objects in turn: `Win` (event 11 for BadGuy1-3) 28280,
  `_Win (Game Over)` 28355, won at 28445. Einstein's lab GACSPH 98/177
  survives.
- Trainer functions (logged): Reveal at 900; Invincible at 910 (the
  base and the tanks; a base-building mission, so allowed); Add Credits
  x3, Instant Build and Fast Units at 911-915.
- Loss: `ALL10S.lose` plays untouched: the Soviet waves destroy the
  base, then Einstein's lab: `Einstein Audio 1 Play` 10443, `Player
  Loss Einstein KIA` 10449, `_Loss (Game Over)` 10524, lost at 10614.
- Movies: radar movie A10_p01e plays.
- Unhandled actions: `Chrono Power Off` (Einstein, frame 0) action 61
  (take the tag's buildings offline) returns false: no building carries
  that trigger's tag, so nothing is switched off. No effect on the route.
- Parity: HD and no-HD trigger logs identical (won at 28445 both).

## ALL09T (Yucatan)

- Route `ALL09T.win` (from `ALL09T.route`). The five Navy SEALs land
  (`Seals have Landed` 776), are protected and walk south into the
  Soviet base, sent at each BadGuy1 building type in turn every 300
  frames; they C4 the buildings and the two Mayan prism pyramids (House
  Balabos): `1 Captured (Player)` 8822 (a SEAL entering pyramid 1),
  `Destroyed Barracks` 9456, `Destroyed War Factory` 12821, `POW
  Vehicles Freed` 14493 and `POW GI Freed` 14645 (two Grizzlies and ten
  GIs join), `2 Captured (Player)` 16644, `Balabos KIA` (event 10)
  16672. The last BadGuy1 buildings are three flak cannons NAFLAK
  (70/120, 96/140, 90/112), which the route names type by type (a
  generic `Attack:BadGuy1 House` picks a moving harvester first):
  `_Win` and `BG1 KIA` 26104, `_Win Text` 26179, won at 26269.
- Trainer functions (logged): Reveal at 900; Protect on the SEALs at
  911.
- Loss: `ALL09T.lose` sends the SEALs, unprotected, at the Construction
  Yard: `_Loss` (event 11, all Player objects) 2616, lost at 2706.
- Movies: radar movie A09_p01e plays.
- Notes: before topic 29's crush fix (2026-12-09) the protected SEALs
  died under Rhinos: a crush kills outside the damage filter. The
  trainer now spares protected and invincible victims of a crush.
- Unhandled actions: `Change Pyramid 1` (8852) and `Change Pyramid 2`
  (16674) action 14 (give the attached pyramid to the player) return
  false: the SEAL that entered the pyramid set C4, and the pyramid is
  gone 2 s later when the action runs (the map sets `Capturable=true`
  on MAYAN, so an engineer capture is probably the designed way; not
  checked). Either way `Balabos KIA` follows.
- Parity: HD and no-HD trigger logs identical (won at 26269 both).

## ALL12S (Moscow)

- Route `ALL12S.win` (from `ALL12S.route`). The three SEALs (protected)
  C4 BadGuy2's only Tesla reactor NAPOWR 64/64 inside the Tesla
  fortress: `Generators Destroyed` (event 57: BadGuy2 has no NAPOWR)
  1248, `Prepare to Chrono` 1533, `Chrono 1`/`Chrono 2` 1683-1743 (the
  chronoshifted MCV, IFVs and eight Grizzlies; more come with `Chrono
  3` 5283 and `Chrono 4` 9198). The MCV lands at 63/61, which is not a
  deploy cell, so it is moved to 59/58 and deployed at 2702: `Enable
  Objective 2` (event 32: a Construction Yard) 2728. A base and 25
  more Grizzlies follow; protected waves are sent at BadGuy3's four
  Apocalypse tanks by the Kremlin (`MammothDead3/4/2/1` 10653-11076)
  and its sentry guns, flak cannons and Tesla coil: `Kremlin Secured 1`
  (locals 1-4 and event 57 for NALASR, NAFLAK and TESLA) 13611, the
  Kremlin chain 13626-14016, `Mission Victory` 14061, won at 14151.
- Trainer functions (logged): Reveal at 1000; Protect on the SEALs at
  1011 and on each tank wave; Add Credits x2, Instant Build and Fast
  Units at 7100-7103.
- Loss: `ALL12S.lose` walks the SEALs, unprotected, at the Tesla coils:
  `Player Dead` (all Player objects) 1427, `Mission Failed` 1457, lost
  at 1547.
- Movies: radar movie A12_p01e plays.
- Notes: a first try left the MCV undeployed; the eight chronoshifted
  Grizzlies won alone (14271), and `Enable Objective 2` never fired.
- Unhandled actions: none.
- Parity: HD and no-HD trigger logs identical (won at 14151 both).

## ALL11T (the Chronosphere and the nuclear silos)

- Route `ALL11T.win` (from `ALL11T.route`). The visible map ends short of
  the Soviet base (`LocalSize` 10,5,75,95) until a Chronosphere stands:
  `Heeeere's Cuuuba (CSphere Up)` (event 19, GACSPH built) sets local 0
  and `Reveal BG Base` grows the map to 10,5,75,155, hands BadGuy1's
  three nuclear silos to BadGuy2 (`Nuke Silos to BG2`, action 36) and
  starts the silo countdown. The route builds a second Air Force
  Command, queues eight Harriers, then three power plants, a War
  Factory, a Battle Lab and the Chronosphere (2301); from 3000 the
  Harriers are sent at the first silo NAMISL every 600 frames:
  `Win (Nukes KIA)` (event 48 on the silos' tag) 7455, `Win (Play
  Movie)` 7485, `Win (Game Over)` 7681, won at 7771.
- Trainer functions (logged): Reveal at 1000 (and after each order, as
  the map grows); Invincible; Add Credits x3, Instant Build, Fast Units,
  Full Power and Damage Boost at 1001-1008.
- Loss: `ALL11T.lose` (`1000:Probe`) leaves the player alone. Without a
  Chronosphere the timed `Heeeere's Cuuuba (Med)` reveals the Soviet base
  at 18900 (the same chain: `Reveal BG Base`, `Nuke Silos to BG2`), and
  the Soviet attacks destroy every Player object: `_Loss (Occurs)`
  (event 11) 37360, `_Loss (Game Over)` 37435, lost at 37525.
- Movies: radar movies A11_p03e, A11_p01e and A11_p02e play.
- Notes: with the Harriers queued after the Chronosphere none were built
  (the queue stood, credits unspent, to 9000 frames), even with Full
  Power; not looked into further. Without Damage Boost the four
  Harriers that were built flew one sortie each per ~1600 frames and the
  silos still stood at 24000.
- Unhandled actions: none.
- Parity: HD and no-HD trigger logs identical (won at 7771 both, run with the
  `a7f359b1f` test switch; the first win, before it, also at 7771).

## Owner checks (2026-12-09)

- ALL06U: the owner destroyed the Pentagon after taking command and did
  not lose. Map data: objective 1 (`Mission:All06a1/a2`, reinforce and
  command the Allied forces by the Pentagon) completes in `Player Takes
  Command` (`Mission:All06d2`, "objective 1 complete"), which also
  disables `_Loss (Pentagon)` (action 54) and states objective 2 (destroy
  the Soviets). The Pentagon guards only phase 1, by the map's design;
  VERA's action 54 follows TActionClass. Kept.
- ALL11T: the owner built Harriers without trouble; the stall seen only
  in the route (queued after the Chronosphere) is not looked into.
- ALL01UMD: the dropped Tanya order is the railings round the Psychic
  Dominator (owner). Fine.
