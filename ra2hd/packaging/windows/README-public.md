# RA2 HD for Windows

Red Alert 2 and Yuri's Revenge in the VERA20K engine with the RA2 HD art.
The full guide, in Chinese and English, is the repository's README:
https://github.com/zhaoshuoxp/ra2-hd

You need your own copy of the games (EA App, Steam, Origin or a CD install
of Red Alert 2 and Yuri's Revenge); the game folder is read where it is and
nothing in it is changed.

1. Put these three side by side in one folder, e.g. `D:\RA2HD`:
   - `RA2HD-Windows` (this folder, from `RA2HD-1.2.1-Windows-x64.zip`);
   - `RA2HD-Mod` (the HD mod: open `RA2HD-1.0.0-Mod.7z.001` with 7-Zip
     and extract it there; the volumes are in the v1.0.0 release);
   - `RA2HD-Movies` (the HD movies, optional: `RA2HD-1.0.0-Movies.7z.001`,
     in the v1.0.0 release too).
2. Double-click `RA2HD.cmd`. The first time it looks for the game folder
   (EA App, Steam, Origin, CD installs) and asks; choose **No** to pick
   another folder (the one with `ra2.mix` and `ra2md.mix`). It then makes
   `RA2HD-Play` and a desktop shortcut `RA2HD`, and starts the game.
3. After that, start the game from the shortcut or `RA2HD.cmd`. Settings,
   saves and logs stay in `RA2HD-Play`.

Upgrading from RA2 HD 1.1.1, 1.1.0 or 1.0.0: unpack this package over the
old `RA2HD-Windows` folder (keep `RA2HD-Play` in it), put the `RA2HD-Mod`
from the volumes updated 2026-12-31 in the old one's place (`RA2HD-Movies`
stays as it is), then double-click `RA2HD.cmd` once. It puts the new program
into `RA2HD-Play` and keeps your settings and game folder; the desktop
shortcut then starts the new version. A save from 1.1.1 has to be converted
once: select it on the load page and choose **Convert**. Older saves may
not load.

To use another game folder later:

```powershell
powershell -ExecutionPolicy Bypass -File windows\playable.ps1 -GameDir "D:\Games\Red Alert 2"
```

If Windows SmartScreen stops `RA2HD.exe` ("Windows protected your PC"),
choose **More info**, then **Run anyway**: the program is not signed.
