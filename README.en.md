# Red Alert 2 HD

<p align="center"><a href="README.md" lang="zh-CN">简体中文</a> · <strong>English</strong></p>

Command & Conquer: Red Alert 2 and Yuri's Revenge with HD art, on macOS and Windows.
The game runs in a changed version of the [VERA20K](https://github.com/YuriPlanet/vera20k)
engine, a Rust reimplementation of Yuri's Revenge. Its HD art comes from the
[Electron RA2 HD](electron/) project (release `0.5`). You need your own copy of the games.

This is a changed version of VERA20K. It is not VERA20K, and the VERA20K developers do not
support it. It is not affiliated with or endorsed by Electronic Arts.

[![Red Alert 2 HD: HD art, a battle, the widescreen main menu, the campaign missions, a loading screen and the HD sidebar](ra2hd/docs/images/ra2hd-showcase.jpg)](ra2hd/docs/images/ra2hd-showcase.jpg)

## What you get

- **HD art at 2x or 4x**: units, buildings, terrain, trees, ore, bridges, cameos and building
  pips, picked in **Options → HD Art** (Off, 2x, 4x; Page Up toggles it). Sharp at 178% and 200% zoom.
- **Both games**: Red Alert 2 and Yuri's Revenge, picked when the app starts. Each has its own
  splash, intro, menus and campaigns.
- **Campaigns**: every Allied and Soviet mission of both games, with a mission browser, the three
  difficulties, save and load.
- **Skirmish** against the original AI, on wide screens down to 16:10.
- **HD screens**: main menu, campaign pages, briefings, loading screens, score screens and the
  victory and defeat banners are redrawn in HD.
- **HD movies**: KingsZNHONE's HD cutscenes and radar transmissions, with the originals as
  fallback.
- **Offline trainer**: credits, build time, heal, invincible, All Technology and more, for
  offline games only.
- **Languages**: the game's text in English, Simplified Chinese or Traditional Chinese, with
  HD Chinese lettering on every screen.

Online and LAN play come from VERA20K and have not been tested with the HD art.

## What you need

- **The games**: your own installed copy of Red Alert 2 and Yuri's Revenge. The EA App, the
  Steam *Command & Conquer: The Ultimate Collection* and retail CD installs all work. This
  project ships no EA game files.
- **macOS**: a Mac with Apple Silicon (M1 or later). Intel Macs are not supported.
- **Windows**: Windows 10 or 11, 64-bit.
- **Disk**: about 8 GB for the program and the HD art, and 5.5 GB more for the HD movies.

## Install

1. Download:
   - the program for your system, from the
     [latest release](https://github.com/zhaoshuoxp/ra2-hd/releases/latest):
     `RA2HD-1.2.1-macOS-arm64.zip` (Apple Silicon) or `RA2HD-1.2.1-Windows-x64.zip`;
   - every HD art volume, `RA2HD-1.0.0-Mod.7z.001` to `.004`, shared by both systems, from the
     [v1.0.0 release](https://github.com/zhaoshuoxp/ra2-hd/releases/tag/v1.0.0) (`.001`
     and `.004` were updated 2026-12-31: use both new ones together);
   - optionally the HD movie volumes, `RA2HD-1.0.0-Movies.7z.001` to `.003`, in the v1.0.0
     release too;
   - each release's `SHA256SUMS.txt`, to check the downloads.
2. Make one folder (e.g. `D:\RA2HD` or `~/RA2HD`) and put these side by side in it:

   ```text
   RA2HD/
     RA2HD.app or RA2HD-Windows/   the program (from its zip)
     RA2HD-Mod/                    the HD art (from the Mod volumes)
     RA2HD-Movies/                 the HD movies (optional, from the Movies volumes)
   ```

   Open only the first volume, `.7z.001`; the others are read from the same folder. Use
   [7-Zip](https://www.7-zip.org/) on Windows; on macOS [Keka](https://www.keka.io/), or
   `7zz x RA2HD-1.0.0-Mod.7z.001` in Terminal (`brew install sevenzip`).
3. The game files: your own Red Alert 2 and Yuri's Revenge (EA App, Steam, Origin or CD),
   the folder that holds `ra2.mix` and `ra2md.mix`. The game reads it in place and changes
   nothing in it. On a Mac, copy that folder over from a Windows PC; an install in a Wine
   setup such as CrossOver or Whisky is found too.
4. Start:
   - **Windows**: double-click `RA2HD-Windows\RA2HD.cmd`. The first time it looks where EA
     App, Steam, Origin and CD installs put the game and asks; choose **No** to pick another
     folder. It then makes `RA2HD-Play` and a desktop shortcut, which start the game from then
     on. If SmartScreen says "Windows protected your PC", choose **More info**, then **Run
     anyway** (the program is not signed).
   - **macOS**: the app is not notarised. Before the first start, run once in Terminal (with
     your folder's path):

     ```sh
     xattr -dr com.apple.quarantine ~/RA2HD/RA2HD.app
     ```

     Then double-click `RA2HD.app`. The first time it looks for the game folder and asks for
     it when it finds none. Instead of the command you can choose **Open Anyway** in **System
     Settings > Privacy & Security**.

Settings, saves and logs live in `RA2HD-Play` on Windows and in
`~/Library/Application Support/RA2HD` on macOS.

### Upgrading from 1.1.1, 1.1.0 or 1.0.0

Replace the program, then update the HD art, and leave `RA2HD-Movies` where it is. Your
settings carry over. Only the HD art volumes `.001` and `.004` changed: if you still have the
old `.002` and `.003`, download those two again, else all four. Unpack them and put the new
`RA2HD-Mod` in the old one's place. The game also plays without the new art: the Cheat Panel's
switch then stays in the top right corner instead of the bottom bar, and art downloaded before
2026-12-21 lacks the Prism Tank and IFV fix.

- **macOS**: replace the old `RA2HD.app` with the new one and run the `xattr` command above
  once more.
- **Windows**: unpack the new zip over the old `RA2HD-Windows` folder (keep the `RA2HD-Play`
  folder in it), then double-click `RA2HD.cmd` once: it puts the new program into
  `RA2HD-Play`, and the desktop shortcut starts the new version from then on.

A save from 1.1.1 has to be converted once: select it on the load page and choose
**Convert**, and the game saves a new copy. Older saves, and replays from any older version,
may not work. LAN and online games need the same version on both sides.

## Build from source

You need [Rust](https://rustup.rs/) 1.97 or later and Git; on macOS also
`xcode-select --install`, on Windows the Visual Studio C++ build tools. You also need the HD
art (the unpacked mod volumes from a release).

```sh
git clone https://github.com/zhaoshuoxp/ra2-hd.git
cd ra2-hd
cp VERA.INI.example VERA.INI
# Edit VERA.INI: set GameDir under [Paths] to your game folder.
cargo build --release --bin vera20k
```

To build the macOS app and the Windows package from the mod, copy `ra2hd/config.example.toml`
to `ra2hd/config.toml`, set `mod` to the unpacked mod folder, and run:

```sh
ra2hd/packaging/build_packages.sh ~/RA2HD-packages --no-build
```

See [ra2hd/README.md](ra2hd/README.md) for the packaging scripts and the development tools,
and [tools/ra2hd/README.md](tools/ra2hd/README.md) for every change this project makes to
VERA20K.

## Repository layout

| Path | What it is |
| --- | --- |
| `/` | The VERA20K engine with this project's changes (Rust). |
| `tools/ra2hd/` | The list of changes to VERA20K, the app builder and the upstream sync script. |
| `ra2hd/` | Packaging scripts, the tools that made the HD mod, and the project's plans and records. |
| `electron/` | The earlier Electron RA2 HD project (release `0.5`, tag `electron-v0.5`), kept as it was. |

## Known limits

- macOS builds are Apple Silicon only and ad-hoc signed, not notarised.
- Online and LAN play are untested with the HD art.
- The engine is VERA20K's: where VERA20K differs from the original game, this project does too.

## Credits

- **[VERA20K](https://github.com/YuriPlanet/vera20k)** by Halvor Nikolai Rusten and the VERA20K
  contributors: the engine this project builds on.
- **Electron RA2 HD** ([`electron/`](electron/)): the source of the HD art. It builds on
  [huangkaoya/ts-redalert2](https://github.com/huangkaoya/ts-redalert2); see
  [electron/README.md](electron/README.md).
- **KingsZNHONE**: the HD movie pack, which its author shared publicly.
- Through VERA20K: software developed by the [Ares Contributors](LICENSES/Ares.txt), the
  [Phobos Developers](docs/en/phobos.md#original-project-and-authors) and the
  [Kratos Authors](docs/en/kratos.md#original-project-and-authors).

## Licence and legal

- **Engine code** (everything outside `electron/`): GPL-3.0 ([LICENSE-GPL](LICENSE-GPL)), with
  the additional terms and notices in VERA20K's [LEGAL.md](LEGAL.md), which apply to this
  project as a changed version of VERA20K. Third-party components keep their own licences
  ([LICENSES/](LICENSES/)).
- **`electron/`**: under its own [LICENSE](electron/LICENSE). It contains code reconstructed from
  the Chrono Divide client, which is not licensed under GPL-3.0 or any other open-source licence.
- **HD art and HD movies**: derived from Electronic Arts' original art and films. They are for
  personal, non-commercial use by people who own the games. They grant no rights to the
  original art, and GPL-3.0 does not apply to them.
- **Game files**: players supply their own Red Alert 2 and Yuri's Revenge files. Command &
  Conquer and Red Alert are trademarks of Electronic Arts Inc. The game files remain the
  property of Electronic Arts, and the screenshots show game art owned by Electronic Arts.
  This project is not affiliated with or endorsed by Electronic Arts.
