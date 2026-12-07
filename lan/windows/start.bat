@echo off
setlocal enabledelayedexpansion
cd /d "%~dp0"
set RUST_LOG=warn
for %%p in (8765 5055 3000 9090 8080) do (
  set PORT=%%p
  call :announce
  onitamaserver.exe
  echo.
  echo Port %%p could not be used, trying the next one...
)
echo.
echo No port worked. Close other programs and try again.
pause
exit /b

:announce
echo.
echo Onitama is starting. On phones connected to the same wifi, open:
for /f "tokens=2 delims=:" %%a in ('ipconfig ^| findstr /c:"IPv4"') do (set ip=%%a& set ip=!ip: =!& echo     http://!ip!:!PORT!)
echo.
echo If Windows asks about the firewall, click Allow (private networks).
echo Card editor on this PC: http://localhost:!PORT!/card-editor.html
echo Close this window to stop the game server.
echo.
exit /b
