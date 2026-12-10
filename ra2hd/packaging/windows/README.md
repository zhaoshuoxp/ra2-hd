# RA2 HD for Windows

Red Alert 2 and Yuri's Revenge in the VERA20K engine with the RA2 HD art.
This folder holds the program's source (`windows\vera20k-src`), the HD mod
(`common\mods\RA2HD`) and, when included, the HD movie pack
(`RA2HD-Movies`).

You need your own Yuri's Revenge installation (the folder with `ra2.mix`
and `ra2md.mix`), unless this copy carries one in `common\yr`.

1. Unzip to a folder without spaces, e.g. `D:\RA2HD`.
2. Once, in an **elevated** PowerShell (installs Rust, the Visual Studio
   2022 Build Tools with the C++ workload, and Node.js LTS through winget):

   ```powershell
   powershell -ExecutionPolicy Bypass -File D:\RA2HD\windows\setup.ps1
   ```

3. Build the program (10-30 minutes the first time), in a normal
   PowerShell:

   ```powershell
   powershell -ExecutionPolicy Bypass -File D:\RA2HD\windows\build.ps1
   ```

4. Make the playable folder `RA2HD-Play` and its desktop shortcut:

   ```powershell
   powershell -ExecutionPolicy Bypass -File D:\RA2HD\windows\playable.ps1 -GameDir "D:\Games\Yuri's Revenge"
   ```

   Leave out `-GameDir` when this copy has `common\yr`. Running it again
   after a new build replaces `RA2HD.exe` and keeps the settings and saves.
