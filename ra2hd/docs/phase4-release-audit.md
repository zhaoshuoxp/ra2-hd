# Phase 4, P6: public edition audit

Every file of the HD mod (`~/RA2HD/phase1/mod/RA2HD`, 7.0 GB) and the
movie pack, by origin, and what the public edition does with it
(2026-12-10). "RA2 HD derived" is art made from the Electron RA2 HD v0.5
resources (`electron/`, release `0.5`, whose resource volumes are public
on that release); "retail derived" is taken from the player's game files.

| Files | Size | Origin | Public edition |
|---|---|---|---|
| Root `<NAME>[.<theater>].png` (2160) | 1.38 GB | RA2 HD derived (2x HD pictures, APNG) | ship |
| Root `*.mask.png` (2157) | 0.08 GB | fork-made from the retail frames' remap and shade indices | ship (art data, no retail bytes) |
| `4x/` (4310) | 5.31 GB | RA2 HD derived (4x pictures and masks) | ship |
| `hd_art/pack/` terrain, shell, sidebar, voxels, missions, result (11184 png) | 0.64 GB | RA2 HD derived; voxel masks fork-made | ship |
| `hd_art/pack/*.json`, `*-report.txt` | small | fork-made conversion reports | ship |
| `hd_art/pack/reference.pal` | 768 B | retail: a byte copy of `unittem.pal` | not shipped; the game's `unittem.pal` is read when its SHA-256 matches (topic 43) |
| `hd_art/ui/` edition, menu, splash, trainer (94) | 0.03 GB | RA2 HD derived; trainer icons fork-made from the HD cameos | ship |
| `widescreen/` (7) | 0.01 GB | RA2 HD derived backdrops | ship |
| `art.ini`, `artmd.ini` | 0.6 MB | retail INI plus 642 / 887 inserted `Picture=` / `PictureSize=` blocks, each right after its section header; nothing removed or changed | not shipped; the fork's lines alone (`hd_art/ini/art.ini`, `hd_art/ini/artmd.ini`) go back over the player's INI as it is read (topic 43) |
| `languages/ra2hd.<tag>.<edition>.ini` (6) | small | retail string tables in English, Simplified and Traditional Chinese, from `electron/public/res/locale/retail-*.json` (already public in this repository) | ship (owner, 2026-12-10) |
| `languages/ra2hd.<tag>.<edition>.subtitle.txt` (6) | 0.9 MB | cue times, places and colours from the Chinese retail `subtitle*.txt`; text from the Electron `hd:movie:` labels (public) and fork-written lines | ship (owner, 2026-12-10) |
| `conversion-report.json` | small | fork-made | ship |
| `.DS_Store` | - | macOS | dropped |
| Movie pack (`RA2HD-Movies`) | 5.2 GB | KingsZNHONE's public HD movie pack | ship as its own volumes, credited (owner, 2026-12-10) |

The player's own game files (MIX archives, retail INIs, string tables,
movies) are never shipped; the public edition reads them in place.

## Decided

- The language and subtitle files ship with the mod as they are (owner,
  2026-12-10). They cannot be rebuilt from one install (an install holds
  one language's string table, and the English retail subtitle files
  have no cues), the owner wants every language's subtitles whatever the
  install, and their text is already public in `electron/`.
