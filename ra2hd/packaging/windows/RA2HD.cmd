@echo off
rem RA2 HD fork, phase 4 (topic 44): the public Windows program. The first run
rem finds or asks for the game folder and makes RA2HD-Play (windows\playable.ps1);
rem every run then starts the game from there.
setlocal
set "here=%~dp0"
rem Since VERA20K v0.5.0 the play folder's VERA.INI holds the game folder too
rem (a folder from RA2 HD 1.0.0 also has config.toml, which the game imports once).
set "setup="
if not exist "%here%RA2HD-Play\VERA.INI" set "setup=1"
rem A newer package unpacked over an older one (1.1.0 over 1.0.0): the play
rem folder still holds the old program. playable.ps1 copies the package's
rem program with its size and time, so a difference in either means the
rem package's is another build; the setup then replaces the program and keeps
rem the settings, the saves and the game folder.
set "new="
set "old="
for %%A in ("%here%windows\vera20k.exe") do set "new=%%~zA %%~tA"
for %%A in ("%here%RA2HD-Play\RA2HD.exe") do set "old=%%~zA %%~tA"
if not "%new%"=="%old%" set "setup=1"
rem A moved or renamed package: the play folder's Mods\RA2HD is a junction to
rem the mod's old place, which no longer leads anywhere. The setup points it
rem at the package's mod again, and the movies' junction at its movies; a
rem real folder the player put there that holds the HD art passes this check.
if not exist "%here%RA2HD-Play\Mods\RA2HD\hd_art" set "setup=1"
if defined setup (
  powershell -NoProfile -ExecutionPolicy Bypass -File "%here%windows\playable.ps1"
  if errorlevel 1 (
    echo.
    echo RA2 HD setup did not finish.
    pause
    exit /b 1
  )
)
start "" /d "%here%RA2HD-Play" "%here%RA2HD-Play\RA2HD.exe"
