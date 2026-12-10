# Electron app notes per mission (survey 2026-12-08)

Source: read-only survey of /Users/Aone/RA2remaster/ra2-hd. Plain INI maps:
`.local/campaign/{ra2,yr}/<map>/<map>.map` (extracted by
`scripts/campaign-completion/prepare.ts`). Interpreter versions:
`src/data/campaign/CampaignMission.ts:52-77` (sov01-03 = 5 ... sov12 = 14,
all01 = 15 ... all12 = 26, all05 and trn01/02 = 27, YR = 48); dormant
records: `src/data/campaign/CampaignDormantRecords.ts`; map quirks:
`src/game/campaign/CampaignRuntime.ts:106-600` (`sourceQuirks`).
Win drivers: RA2 Soviet `native-sovietNN-mission.mjs`; RA2 Allied
`scripts/campaign-completion/fixtures/` (all01, all03, all12 win; all09,
all11 feedback only); YR `scripts/yr-campaign/` (`docs/yr-campaign-current.json`).
No full-win driver: all02s, all04-08u, all10s, sov10t, sov11s.
Chains are the surveyor's own read of the maps; event words are its reading
of the opcodes.

| Map | Win method / chain | Notes (file:line) |
|---|---|---|
| trn01t | Tank "Destroyed" 07CFFD8C → 07B72F3C → win 07B729DC (+45) | training.test.ts:123 empty trigger/orphan script; :149 score suppressed; :165 tank chain |
| trn02t | Win 09E02BF0 = all buildings of house 14 destroyed | training.test.ts:28,52 wave routes and SkipScore |
| all01t | 07506C5C AllBldgs(14) → 075F22EC; replay `all01-source-commands-v15.json` (sabotage dreadnoughts → Tanya → Fort Bradley → bridge repair → supply-base demolition) | allied01.test.ts:47 Sticky hold-ground (v15); :67 point sounds |
| all02s | Chapel captured (0A1A33BC) → 0913BE4C AllDestroyed(7)&(8) → 0874619C | allied02.test.ts:93 chapel entry tag; :69 one-way hostility; :121 Destroy Team still lands engineers |
| all03u | President exits → board heli 0865FC3C → 0AC2BA3C; replay `all03-source-commands-v17.json` | allied03.test.ts:54 bridge event 31; :73 repair hut; :219 evac priority; :248 face/ROT 0 |
| all04u | Amplifier Destroyed 099353FC → siren 09AA188C (+76) → 0883C03C | allied04.test.ts:120 delayed ending, not instant win; :57 damage thresholds; :163 MCV morph counts as Build19 |
| all05s | Two nukes destroyed or entered (locals 0/1/5/6) → 09F98660 (+10) | allied05.test.ts:55 any mix of destroy/capture; :121 helicopter unload; :138 veteran 100/200 |
| all06u | 0AFEB7FC AllDestroyed(15)&(14) → 0AD1A66C (+5); Pentagon loss 0AD1988C | allied06.test.ts:96 separate 5 s delays; :57,:116 No Factories event 17; :71 Evict |
| all07t | 07A173AC AllBldgs(14) → 09C9877C | allied07.test.ts:138 naval goal; :46-92 zone/crusher reveal |
| all08u | 0963903C AllDestroyed(14)&(15) → 0A0661FC; hard-stage script checks 09AB895C/087966DC/0844203C | allied08.test.ts:46 +600 s timer bonus; :114 Tanya conversion; :175 conversion loss |
| all09t | 07C90810 AllBldgs(21)&(14) → 0D2B6F3C (units may survive) | allied09.test.ts:85; :55 Harmless POWs; :158 paradrop CellTags |
| all10s | 0924EB00 AllDestroyed(15,16,17) → 09F864EC | allied10.test.ts:223 lab-loss vs goal; :48 random timers; :244 240 s fallback |
| all11t | Silo play-movie → 0B3EA4FC → local 34 → 0AD71F3C → 0CD424DC; feedback replay v25 | allied11.test.ts:43 silos must be really destroyed/captured/infiltrated; :102 loss rule |
| all12s | Tanya enters Kremlin 07F38664, or "Kremlin Secured" (4 Apocalypse locals + 3 bldg-not-exist) → 09726B10 | allied12.test.ts:39; :60 Kremlin destroyed = fail 3+2 s; :76 duplicate ending disabled |
| sov01t | Pentagon 1-4 BldgNotExist → 08691C50 → 0A301C50; `native-first-production.mjs` checks 0A0FF90C + variable 7 | m3-1 scripts drive it |
| sov02t | 0719EA80 AllDestroyed(0)&(3) → 0CBCDB0C | m3-2/native-mission.mjs |
| sov03u | Allies Yuried → Sofia 4 → 0D0211D0 → 03D95F40; beacon defense with save/restart | soviet03.test.ts:68 beacon is a base node; :76 countdown; :176 lab sale timing |
| sov04s | Allied Fleet Arrival → Win Timer 09506090 AllDestroyed(15) → 0A6E825C | soviet04.test.ts:25 build events; :39 IFV boarding; :74 blocked defense node |
| sov05u | Player Near Tower 0897D490 (+ 0AD6A15C energized) → 08AB8750 AllUnits(14) → 0CB2164C → 0A67AC6C | soviet05-charging.test.ts:20-98 Tesla charging; CampaignTeams.ts:119 CAPARS01 hack |
| sov06t | 07A8FCA0 AllNaval(14)&(15) → 0B0B04AC | soviet06.test.ts:63 counts passengers; :78 future fleet blocks the empty-house win |
| sov07s | Massive Last Attempt (E47 2550) → 0A7F7830 AllUnits(14) → 0C11377C | soviet07.test.ts:31 spied lab; :41 chrono IFV preload |
| sov08u | WhiteHouse captured 0C214B00 or destroyed 0965C050 → 08012920 | soviet08.test.ts:59 building-loss counter; :100 null Create Team |
| sov09u | 0873BB5C AttackedByHouse(5) = mind-control the President; also 086A4CCC, 07A7507C, 092CBF3C | soviet09.test.ts:102 psychic capture, not damage; :34 first-damaged |
| sov10t | Weather Control Device destroyed 09AB4D30 or captured 09AB47E0 (bonus) → 09AB6CC0 | soviet10.test.ts:186 Timer Set; :245-316 lightning; :38 dormant records |
| sov11s | 089FDF3C "Yuri Defeated" Destroyed → 092D6E5C | soviet11.test.ts:39 hostile blast only |
| sov12s | Chronosphere Destroyed 0AC68F60 → ending movie 0D10EF3C → 0CDA750C | soviet12.test.ts:15; :46 defeat skips win movie |
| sov01umd | Psychic Dominator 2 dead 0C47F71C → 06B600EC; stage script waits 0B752F3C | yr runtime.test.ts:129,142,182 |
| sov02smd | Einstein lab + chronosphere killed (locals 7/8) → 07B14C3C → 0A3C3B8C | — |
| sov03umd | Destroyed_PsyDom 0995432C → 092C8A9C AllUnits(9) → 0BF382DC | runtime.test.ts:199 reactor reinforcements |
| sov04dmd | Romanov airport: local 29 → 0CA0ABDC (recorded win trigger); 0438156C → 0CA09E0C | capture-tag-renewal.test.ts:29 (YR38); global-type-existence.test.ts:12 |
| sov05umd | Completed_Objective 3 → camera/movie → 094429EC (+35) | docs fullVictory labelCorrection |
| sov06lmd | Fire Sale locals 1-3 → countdown 60 → 068847BC | runtime.test.ts:69; policy 48 fire-sale evacuation |
| sov07tmd | Buildings killed 0B0A52BC → 0B0A72AC → 0B0A4B9C (castle/nuclear scripts) | castle victory at tick 143772 |
| all01umd | Psychic tower YAPPPT gone (089EC79C/0BD6117C) → WeWin | allied01-transition.test.ts:13,34,50 |
| all02umd | Four grinders + Base_Gone AllBldgs(9)&(14) → 0CDDECBC → 0CDDC22C | stop-sound-waypoint.test.ts:25 (YR41); reinforcement-destination.test.ts:45 (YR42) |
| all03umd | Nuke_Gone 0C61D87C (city power-plant capture route) | dormant 096E6B9C etc.; runtime.test.ts:95 |
| all04dmd | It's OVER 08877E1C AllDestroyed(9) + local 3 → 0682668C; or Einstein route → 0A2F818C; escape team 0B0637DC | transport-team-deletion.test.ts:7,16 (YR43) |
| all05umd | 093759FC = locals 12 & 13 (AllDestroyed 16 and 17) | engineer must die too (docs); force-classes.test.ts:16 (YR45) |
| all06umd | No factories → hunt → 06C3694C E56(9) land forces → 0BD7E82C | event 56 excludes aircraft (YR45) |
| all07smd | 07CA72BC AllUnits(14)&(9) → 06B9B43C | chrono-arrival.test.ts:12 (YR44) |
