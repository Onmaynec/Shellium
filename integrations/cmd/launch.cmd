@echo off
call "%~dp0enable.cmd"
if errorlevel 1 (
    echo Shellium could not start. Normal CMD remains available. 1>&2
    exit /b 0
)
rem Session-only command discovery; no system PATH or registry writes.
set "PATH=%~dp0..\..\target\release;%PATH%"
"%SystemRoot%\System32\doskey.exe" /macros | "%SystemRoot%\System32\findstr.exe" /b /i "ps=" >nul
if errorlevel 1 "%SystemRoot%\System32\doskey.exe" ps="%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe" -NoProfile -Command $*
"%~dp0..\..\target\release\shellium.exe" startup welcome
exit /b 0
