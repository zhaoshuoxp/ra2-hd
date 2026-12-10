# Phase 2, W2.1: art inventory per theater

Status: done (2026-12-04). Tool: `phase2/tools/inventory_theaters.py`;
data: `phase2/work/inventory/inventory.json`; tables below are generated
from it (`phase2/work/inventory/tables.md`).

## Method

For each edition (YR: `missionsmd.pkt`, `rulesmd.ini`, `artmd.ini`; RA2:
`missions.pkt`, `rules.ini`, `art.ini`) and theater, the tool reads,
through VERA20K's `asset` tool:

- every shipped skirmish map in the PKT's `[MultiMaps]` list (YR 161, RA2
  137; RA2's are in `MULTI.MIX`, mounted with `--all-mixes`): its theater,
  the objects it places (structures, units, infantry, aircraft, terrain
  objects, smudges, the decoded `OverlayPack`) and the tiles it draws (the
  decoded `IsoMapPack5`);
- the types skirmish shows: rules types with an `Owner=` and a TechLevel
  of 1 to 10, plus what they reach without being built (`DeploysInto=`,
  `FreeUnit=`, `Spawns=`, `UnloadingClass=`, the `[General]` base units,
  paradrops and crate secrets), plus everything the theater's maps place;
- for each art section those types draw (image, buildup, bib, building
  anims) the SHP member VERA loads in that theater (building names first:
  theater letter, then `G`, then the literal name; the phase-1
  converter's picture lookup otherwise), its retail SHA-256, and RA2 HD's
  status:
  - **HD**: a RA2 HD manifest for this theater (or theater-free) has these
    bytes; the phase-1 converter takes it as is.
  - **HD, retag**: a manifest tagged with another theater has exactly these
    bytes (theater-free files: infantry, vehicles, `GG*`/`NG*`/`YG*`
    generic buildings). The art applies unchanged; the converter's theater
    filter must accept it (below).
  - **Retail**: RA2 HD has no manifest for the member. Owner decision:
    stays retail, listed here.
  - No member had a manifest for other bytes in YR.
- voxel vehicles and aircraft against RA2 HD's voxel families;
- terrain: the tiles the theater's maps draw against RA2 HD's registered
  terrain-pack members.

Effects (rules `[Animations]` not reached from a building) are checked for
any RA2 HD member.

## Summary

### YR

| Theater | Maps | Members | HD | HD, retag | Retail | Map tiles HD | Map cells HD | Voxels HD |
|---|---|---|---|---|---|---|---|---|
| TEMPERATE | 76 | 678 | 637 | 22 | 15 | 431/432 | 100.00% | 55/64 |
| SNOW | 39 | 590 | 515 | 27 | 44 | 446/452 | 99.99% | 54/63 |
| URBAN | 19 | 720 | 332 | 335 | 49 | 411/411 | 100.00% | 60/68 |
| NEWURBAN | 13 | 687 | 261 | 327 | 95 | 458/471 | 99.86% | 62/71 |
| DESERT | 14 | 524 | 117 | 332 | 71 | 299/307 | 99.90% | 40/48 |
| LUNAR | 0 | 393 | 0 | 333 | 56 | 0/0 | 0.00% | 40/48 |

### RA2

| Theater | Maps | Members | HD | HD, retag | Retail | Map tiles HD | Map cells HD | Voxels HD |
|---|---|---|---|---|---|---|---|---|
| TEMPERATE | 49 | 509 | 478 | 10 | 18 | 411/411 | 100.00% | 39/46 |
| SNOW | 34 | 435 | 384 | 21 | 27 | 386/387 | 100.00% | 38/45 |
| URBAN | 4 | 404 | 142 | 220 | 39 | 307/307 | 100.00% | 36/42 |

"Members" counts distinct (art section, shape) pairs; a member shared by
two sections counts twice. "Map tiles" counts distinct tile members the
theater's maps draw; "Map cells" weights them by the cells they cover.

## Findings

1. **Terrain is covered.** On every theater with maps, RA2 HD registered
   99.9% or more of the cells the shipped maps draw. The few tiles it did
   not register are listed at the end; they stay retail. The theater-wide
   member counts are lower (temperate 457 of 838) because the maps never
   use the rest.
2. **Most object art converts with one converter change.** The phase-1
   converter keeps only manifests tagged with the target theater. On
   urban, new urban, desert and lunar about half the members are
   theater-free files whose manifest is tagged `TEMPERATE` or `SNOW`
   (infantry, vehicles' SHP parts, generic buildings). Accepting a
   manifest of any theater when the retail bytes are identical makes them
   HD. RA2 HD itself matches the theater strictly
   (`resolveHdSprite.ts`: `manifest.source.theater === source.theater`),
   so on those theaters this build may show more HD than RA2 HD does; the
   art is the same file's art, so nothing is invented.
3. **What RA2 HD never authored** (stays retail; full list below):
   - **Buildups** (`*MK.SHP`) on urban, new urban, desert and lunar: about
     35 per theater, every side. RA2 HD authored the temperate (`GT`/`NT`)
     and snow (`GA`/`NA`) buildups only, plus two new urban ones. This is
     the most visible gap: every building rises from retail art there.
   - **Civilian buildings**: new urban 42 members (London, Paris, Seattle,
     San Francisco, Russia, outposts), desert 14 (Egypt, Texas, St. Louis,
     army), snow 13, temperate 6, urban 2, lunar 7 (outpost).
   - **Theater variants of military buildings**: walls on urban, new
     urban, desert and lunar; the snow Tesla coil and Soviet naval yard
     (`NATSLA`, `NAYARD`, RA2 HD authored only the generic `NG` ones); new
     urban and desert cloning vats; Yuri's gattling cannon on urban, desert
     and lunar; Yuri's grinder and war factory damaged frames everywhere.
   - **Terrain objects and overlays**: desert trees (10), a few lamps and
     signs, two rock overlays, the damaged low-bridge pieces.
   - **Units**: the Navy SEAL (`GHOST`, `seal.shp`), the squid (`SQD`), and
     in RA2 the Yuri prime (`YURIPR`); voxels without a family: `V3ROCKET`,
     `DMISL`, `CMISL` (missiles), `HORNET`, `ASW` (spawned aircraft),
     `CMON`, `HORV`, `SCHD` (deployed or unloading forms), `TRUCKA`.
4. **Effects: nothing to bring.** Of about 360 animations no building
   reaches, 26 have an RA2 HD member, and all 26 are building parts (wall
   damage `WA01X`..`WD04X`, war factory and other damaged anims) that the
   converter already handles as building art. RA2 HD has no explosion,
   projectile or smoke art, so effects stay original (owner decision:
   HD where RA2 HD has them).
5. **Lunar has no skirmish maps.** Neither PKT lists a lunar map (YR's
   moon maps are campaign maps; `MoonBase` is commented out). Lunar art
   matters only for phase 3 and for custom maps.
6. **RA2 edition.** RA2's maps use temperate (49), snow (34) and urban
   (4). Only 15 members differ between RA2's and YR's archives (the
   cloning vat and psychic sensor bodies and buildups, a car wash); RA2
   HD's manifests describe the YR copies, so in the RA2 edition those 15
   stay retail. RA2's own ore and gem overlay variants `TIB13`..`TIB2_19`
   and the movie theatre `CAMOV01/02` have no HD art.

## Work this sizes (W2.2, W2.3)

| Item | What | Size |
|---|---|---|
| Converter: any-theater manifests | `collect_manifests` keeps every theater's manifests; a member takes one whose SHA-256 equals the retail file VERA loads in the target theater | S |
| Converter: terrain without a dump | compute the tile hash VERA looks up (FNV-1a of the coloured RGBA, as `convert_terrain.py` already colours sub-tiles for matching) for every registered sub-tile, so a theater converts without loading each map | S-M, verify against a dump on one map per theater |
| One mod, all theaters | pictures of every theater side by side in `Mods/RA2HD` (file names already carry the theater letter or extension), `artmd.ini` declared once; packed `4x` archives per theater so a match opens only its theater's | M |
| Theaters in order | snow (39 YR + 34 RA2 maps, best coverage), urban, desert, new urban; per theater: convert, voxel check, a full match load with no refusals, sign-off captures HD vs retail | M each |
| Lunar | defer to phase 3 (no skirmish maps) unless the owner wants it for custom maps | - |
| RA2 edition | convert with RA2's `art.ini` sections and check the 15 differing members fall back to retail | S |

## Questions for the owner

- Lunar: convert in phase 2 (custom maps) or with the campaigns in phase 3?
- The retail buildups on urban, new urban, desert and lunar are the
  largest visible gap. Owner decision so far: unauthored art stays retail.
  Borrowing the temperate HD buildup where a theater's retail buildup has
  the same frames and outline (only the ground colour differs) would be a
  separate decision; RA2 HD does not do it.

### Retail-only members by theater (YR, then what RA2 adds)

**TEMPERATE** (YR):

- civilian building (6): `ctgard01.shp` (CAGARD01), `ctgrd1_a.shp` (CAGARD01), `ctmex01.shp` (CAMEX01), `ctmisc06.shp` (CAMISC06), `ctnewy01.shp` (CANEWY01), `ctpars04.shp` (CAPARS04)
- infantry (1): `seal.shp` (GHOST)
- military building (3): `gtgate_a.shp` (GAGATE_A), `yggrnd_c.shp` (YAGRND), `ygweap_ad.shp` (YAWEAP)
- overlay (1): `lobrdg27.tem` (LOBRDG27)
- terrain (2): `tibtre02.tem` (TIBTRE02), `tibtre03.tem` (TIBTRE03)
- vehicle (1): `sqd.shp` (SQD)

**SNOW** (YR):

- civilian building (13): `cafrmb.shp` (CAFRMB), `cagefgl.shp` (CAGEFGL), `cagefgl_a.shp` (CAGEFGL), `caind01.shp` (CAIND01), `calab.shp` (CALAB), `camisc06.shp` (CAMISC06), `canewy20.shp` (CANEWY20), `canewy21.shp` (CANEWY21), `carufgl.shp` (CARUFGL), `carufgl_a.shp` (CARUFGL), `caslab.shp` (CASLAB), `caslab_f.shp` (CASLAB), `galite.shp` (INGALITE)
- infantry (1): `seal.shp` (GHOST)
- military building (11): `natsla.shp` (TESLA), `natsla_a.shp` (TESLA), `natsla_b.shp` (TESLA), `nayard.shp` (NAYARD), `nayard_a.shp` (NAYARD), `nayard_b.shp` (NAYARD), `nayard_c.shp` (NAYARD), `nayard_d.shp` (NAYARD), `nayard_s.shp` (NAYARD), `yagrnd_c.shp` (YAGRND), `yaweap_ad.shp` (YAWEAP)
- military buildup (2): `natslamk.shp` (TESLA), `nayardmk.shp` (NAYARD)
- overlay (2): `lobrdg27.sno` (LOBRDG27), `lobrdg28.sno` (LOBRDG28)
- terrain (2): `lt_gen04.sno` (LT_GEN04), `lt_sgn03.sno` (LT_SGN03)
- vehicle (1): `sqd.shp` (SQD)

**URBAN** (YR):

- civilian building (2): `camov01_a.shp` (CAMOV01), `camov02_a.shp` (CAMOV02)
- infantry (1): `seal.shp` (GHOST)
- military building (7): `guwall.shp` (GAWALL), `napsya_a.shp` (NAPSYA), `napsyb_a.shp` (NAPSYB), `nuwall.shp` (NAWALL), `yggrnd_c.shp` (YAGRND), `ygweap_ad.shp` (YAWEAP), `yuggun.shp` (YAGGUN)
- military buildup (36): `guaircmk.shp` (AMRADR), `gucnstmk.shp` (GACNST), `gucsphmk.shp` (GACSPH), `gudeptmk.shp` (GADEPT), `gugapmk.shp` (GAGAP), `gugcanmk.shp` (GTGCAN), `guorepmk.shp` (GAOREP), `gupilemk.shp` (GAPILE), `gupillmk.shp` (GAPILL), `gupowrmk.shp` (GAPOWR), `guprismk.shp` (ATESLA), `gurefnmk.shp` (GAREFN), `guspstmk.shp` (GASPYSAT), `gutechmk.shp` (GATECH), `guweapmk.shp` (GAWEAP), `guwethmk.shp` (GAWEAT), `guyardmk.shp` (GAYARD), `nuclonmk.shp` (NACLON), `nucnstmk.shp` (NACNST), `nudeptmk.shp` (NADEPT), `nuflakmk.shp` (NAFLAK), `nuhandmk.shp` (NAHAND), `nuironmk.shp` (NAIRON), `nulasrmk.shp` (NALASR), `numislmk.shp` (NAMISL), `nunrctmk.shp` (NANRCT), `nupowrmk.shp` (NAPOWR), `nupsismk.shp` (NAPSIS), `nuradrmk.shp` (NARADR), `nurefnmk.shp` (NAREFN), `nusammk.shp` (NASAM), `nutechmk.shp` (NATECH), `nutslamk.shp` (TESLA), `nuweapmk.shp` (NAWEAP), `nuyardmk.shp` (NAYARD), `yuggunmk.shp` (YAGGUN)
- overlay (1): `srock01.urb` (RUBBLE_OVERLAY)
- vehicle (1): `sqd.shp` (SQD)

**NEWURBAN** (YR):

- civilian building (42): `cglond03.shp` (CALOND03), `cglond06.shp` (CALOND06), `cnarmy01.shp` (CAARMY01), `cnarmy02.shp` (CAARMY02), `cnarmy03.shp` (CAARMY03), `cnla02.shp` (CALA02), `cnlond01.shp` (CALOND01), `cnlond02.shp` (CALOND02), `cnlond04.shp` (CALOND04), `cnlond05.shp` (CALOND05), `cnmisc01.shp` (CAMISC01), `cnmisc02.shp` (CAMISC02), `cnoutp.shp` (CAOUTP), `cnoutp_a.shp` (CAOUTP), `cnoutp_b.shp` (CAOUTP), `cnoutp_c.shp` (CAOUTP), `cnoutp_d.shp` (CAOUTP), `cnoutp_f.shp` (CAOUTP), `cnoutpbb.shp` (CAOUTP), `cnpars02.shp` (CAPARS02), `cnpars07.shp` (CAPARS07), `cnpars08.shp` (CAPARS08), `cnpars09.shp` (CAPARS09), `cnpars10.shp` (CAPARS10), `cnrus05.shp` (CARUS05), `cnrus06.shp` (CARUS06), `cnrus09.shp` (CARUS09), `cnsanf01.shp` (CASANF01), `cnsanf02.shp` (CASANF02), `cnsanf03.shp` (CASANF03), `cnseat01.shp` (CASEAT01), `cnseat02.shp` (CASEAT02), `cnseat02_a.shp` (CASEAT02), `cnukfgl.shp` (CAUKFGL), `cnukfgl_a.shp` (CAUKFGL), `cnwash01.shp` (CAWASH01), `cnwash04.shp` (CAWASH04), `cnwash10.shp` (CAWASH10), `cnwash14.shp` (CAWASH14), `cnwash15.shp` (CAWASH15), `cnwash16.shp` (CAWASH16), `cnwsh12.shp` (CAWSH12)
- infantry (1): `seal.shp` (GHOST)
- military building (6): `gnwall.shp` (GAWALL), `nnclon.shp` (NACLON), `nnclon_a.shp` (NACLON), `nnwall.shp` (NAWALL), `yggrnd_c.shp` (YAGRND), `ygweap_ad.shp` (YAWEAP)
- military buildup (34): `gnaircmk.shp` (AMRADR), `gncnstmk.shp` (GACNST), `gncsphmk.shp` (GACSPH), `gndeptmk.shp` (GADEPT), `gngapmk.shp` (GAGAP), `gngcanmk.shp` (GTGCAN), `gnorepmk.shp` (GAOREP), `gnpilemk.shp` (GAPILE), `gnpillmk.shp` (GAPILL), `gnpowrmk.shp` (GAPOWR), `gnprismk.shp` (ATESLA), `gnrefnmk.shp` (GAREFN), `gnspstmk.shp` (GASPYSAT), `gntechmk.shp` (GATECH), `gnweapmk.shp` (GAWEAP), `gnwethmk.shp` (GAWEAT), `gnyardmk.shp` (GAYARD), `nnclonmk.shp` (NACLON), `nncnstmk.shp` (NACNST), `nndeptmk.shp` (NADEPT), `nnflakmk.shp` (NAFLAK), `nnhandmk.shp` (NAHAND), `nnironmk.shp` (NAIRON), `nnlasrmk.shp` (NALASR), `nnmislmk.shp` (NAMISL), `nnnrctmk.shp` (NANRCT), `nnpsismk.shp` (NAPSIS), `nnradrmk.shp` (NARADR), `nnrefnmk.shp` (NAREFN), `nnsammk.shp` (NASAM), `nntechmk.shp` (NATECH), `nntslamk.shp` (TESLA), `nnweapmk.shp` (NAWEAP), `nnyardmk.shp` (NAYARD)
- overlay (2): `srock05.ubn` (SROCK05), `trock03.ubn` (TROCK03)
- terrain (3): `lt_eur01.ubn` (LT_EUR01), `lt_eur02.ubn` (LT_EUR02), `sign06.ubn` (SIGN06)
- vehicle (1): `sqd.shp` (SQD)

**DESERT** (YR):

- civilian building (14): `cdarmy01.shp` (CAARMY01), `cdmisc01.shp` (CAMISC01), `cdmisc02.shp` (CAMISC02), `cdnewy20.shp` (CANEWY20), `cdnewy21.shp` (CANEWY21), `cdstl01.shp` (CASTL01), `cdstl02.shp` (CASTL02), `cdtexs03.shp` (CATEXS03), `cdtexs04.shp` (CATEXS04), `cdtexs05.shp` (CATEXS05), `cgegyp01.shp` (CAEGYP01), `cgegyp04.shp` (CAEGYP04), `cgegyp05.shp` (CAEGYP05), `cgegyp06.shp` (CAEGYP06)
- infantry (1): `seal.shp` (GHOST)
- military building (7): `gdwall.shp` (GAWALL), `ndclon.shp` (NACLON), `ndclon_a.shp` (NACLON), `ndwall.shp` (NAWALL), `ydggun.shp` (YAGGUN), `yggrnd_c.shp` (YAGRND), `ygweap_ad.shp` (YAWEAP)
- military buildup (37): `gdaircmk.shp` (AMRADR), `gdcnstmk.shp` (GACNST), `gdcsphmk.shp` (GACSPH), `gddeptmk.shp` (GADEPT), `gdgapmk.shp` (GAGAP), `gdgcanmk.shp` (GTGCAN), `gdorepmk.shp` (GAOREP), `gdpilemk.shp` (GAPILE), `gdpillmk.shp` (GAPILL), `gdpowrmk.shp` (GAPOWR), `gdprismk.shp` (ATESLA), `gdrefnmk.shp` (GAREFN), `gdspstmk.shp` (GASPYSAT), `gdtechmk.shp` (GATECH), `gdweapmk.shp` (GAWEAP), `gdwethmk.shp` (GAWEAT), `gdyardmk.shp` (GAYARD), `ndclonmk.shp` (NACLON), `ndcnstmk.shp` (NACNST), `nddeptmk.shp` (NADEPT), `ndflakmk.shp` (NAFLAK), `ndhandmk.shp` (NAHAND), `ndironmk.shp` (NAIRON), `ndlasrmk.shp` (NALASR), `ndmislmk.shp` (NAMISL), `ndnrctmk.shp` (NANRCT), `ndpowrmk.shp` (NAPOWR), `ndpsismk.shp` (NAPSIS), `ndradrmk.shp` (NARADR), `ndrefnmk.shp` (NAREFN), `ndsammk.shp` (NASAM), `ndtbnkmk.shp` (NATBNK), `ndtechmk.shp` (NATECH), `ndtslamk.shp` (TESLA), `ndweapmk.shp` (NAWEAP), `ndyardmk.shp` (NAYARD), `ydggunmk.shp` (YAGGUN)
- terrain (10): `tree03.des` (TREE03), `tree11.des` (TREE11), `tree12.des` (TREE12), `tree13.des` (TREE13), `tree14.des` (TREE14), `tree15.des` (TREE15), `tree16.des` (TREE16), `tree17.des` (TREE17), `tree18.des` (TREE18), `tree33.des` (TREE33)
- vehicle (1): `sqd.shp` (SQD)

**LUNAR** (YR):

- civilian building (7): `cloutp.shp` (CAOUTP), `cloutp_a.shp` (CAOUTP), `cloutp_b.shp` (CAOUTP), `cloutp_c.shp` (CAOUTP), `cloutp_d.shp` (CAOUTP), `cloutp_f.shp` (CAOUTP), `cloutpbb.shp` (CAOUTP)
- infantry (1): `seal.shp` (GHOST)
- military building (5): `glwall.shp` (GAWALL), `nlwall.shp` (NAWALL), `yggrnd_c.shp` (YAGRND), `ygweap_ad.shp` (YAWEAP), `ylggun.shp` (YAGGUN)
- military buildup (37): `glaircmk.shp` (AMRADR), `glcnstmk.shp` (GACNST), `glcsphmk.shp` (GACSPH), `gldeptmk.shp` (GADEPT), `glgapmk.shp` (GAGAP), `glgcanmk.shp` (GTGCAN), `glorepmk.shp` (GAOREP), `glpilemk.shp` (GAPILE), `glpillmk.shp` (GAPILL), `glpowrmk.shp` (GAPOWR), `glprismk.shp` (ATESLA), `glrefnmk.shp` (GAREFN), `glspstmk.shp` (GASPYSAT), `gltechmk.shp` (GATECH), `glweapmk.shp` (GAWEAP), `glwethmk.shp` (GAWEAT), `glyardmk.shp` (GAYARD), `nlclonmk.shp` (NACLON), `nlcnstmk.shp` (NACNST), `nldeptmk.shp` (NADEPT), `nlflakmk.shp` (NAFLAK), `nlhandmk.shp` (NAHAND), `nlironmk.shp` (NAIRON), `nllasrmk.shp` (NALASR), `nlmislmk.shp` (NAMISL), `nlnrctmk.shp` (NANRCT), `nlpowrmk.shp` (NAPOWR), `nlpsismk.shp` (NAPSIS), `nlradrmk.shp` (NARADR), `nlrefnmk.shp` (NAREFN), `nlsammk.shp` (NASAM), `nltbnkmk.shp` (NATBNK), `nltechmk.shp` (NATECH), `nltslamk.shp` (TESLA), `nlweapmk.shp` (NAWEAP), `nlyardmk.shp` (NAYARD), `ylggunmk.shp` (YAGGUN)
- vehicle (1): `sqd.shp` (SQD)

**TEMPERATE** (RA2):

- civilian building (6): `camov01_a.shp` (CAMOV01), `camov02_a.shp` (CAMOV02), `ctmov01.shp` (CAMOV01), `ctmov01_a.shp` (CAMOV01), `ctmov02.shp` (CAMOV02), `ctmov02_a.shp` (CAMOV02)
- infantry (1): `yuripr.shp` (YURIPR)
- overlay (7): `lobrdg28.tem` (LOBRDG28), `tib13.tem` (TIB13), `tib14.tem` (TIB14), `tib15.tem` (TIB15), `tib17.tem` (TIB2_17), `tib18.tem` (TIB2_18), `tib19.tem` (TIB2_19)

**SNOW** (RA2):

- infantry (1): `yuripr.shp` (YURIPR)

**URBAN** (RA2):

- infantry (1): `yuripr.shp` (YURIPR)


### Map tiles RA2 HD did not register (YR, by cells)

- TEMPERATE: `ariz01.tem` (18)
- SNOW: `wbrdge01.sno` (32), `wbrdge02.sno` (16), `pave13.sno` (4), `pave12.sno` (4), `pave11.sno` (4), `pave08.sno` (4)
- NEWURBAN: `wcliff03.ubn` (82), `cliffc03.ubn` (54), `wash02.ubn` (52), `wash01.ubn` (28), `droads25.ubn` (12), `pavefx03.ubn` (7), `pavefx01.ubn` (6), `pave03.ubn` (5), `droadc11.ubn` (5), `proadc08.ubn` (2), `wclifx12.ubn` (1), `slpex05.ubn` (1), `droads10.ubn` (1)
- DESERT: `shore42.des` (87), `shore41.des` (42), `proad16.des` (32), `proad17.des` (14), `proad05.des` (9), `droads46.des` (6), `droads30.des` (4), `p_end04.des` (3)
