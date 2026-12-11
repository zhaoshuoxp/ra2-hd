@echo off
rem RA2 HD fork, phase 4 (topic 44): the public Windows program. The first run
rem finds or asks for the game folder and makes RA2HD-Play (windows\playable.ps1);
rem every run then starts the game from there.
setlocal
set "here=%~dp0"
if not exist "%here%RA2HD-Play\config.toml" (
  powershell -NoProfile -ExecutionPolicy Bypass -File "%here%windows\playable.ps1"
  if errorlevel 1 (
    echo.
    echo RA2 HD setup did not finish.
    pause
    exit /b 1
  )
)
start "" /d "%here%RA2HD-Play" "%here%RA2HD-Play\RA2HD.exe"
