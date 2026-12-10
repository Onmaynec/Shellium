@echo off
setlocal DisableDelayedExpansion
set "LOCALAPPDATA="
set "SHELLIUM_CMD_ORIGINAL="
set "SHELLIUM_CMD_APPLIED="
set "SHELLIUM_CMD_THEME=matrix"
set "SHELLIUM_CMD_COLOR=never"
set "PROMPT=ORIGINAL$G$S"
call "%~dp0..\integrations\cmd\enable.cmd"
if errorlevel 1 exit /b 1
if not "%PROMPT%"=="$P$_$G$S" exit /b 2
if not "%SHELLIUM_CMD_ORIGINAL%"=="ORIGINAL$G$S" exit /b 3
set "SHELLIUM_CMD_THEME=arctic"
set "SHELLIUM_CMD_COLOR=always"
call "%~dp0..\integrations\cmd\enable.cmd"
if errorlevel 1 exit /b 4
if not "%PROMPT%"=="$E[94m$P$E[0m$_$E[97m$G$E[0m$S" exit /b 5
call "%~dp0..\integrations\cmd\disable.cmd"
if errorlevel 1 exit /b 6
if not "%PROMPT%"=="ORIGINAL$G$S" exit /b 7
if defined SHELLIUM_CMD_ORIGINAL exit /b 8
call "%~dp0..\integrations\cmd\disable.cmd"
if errorlevel 1 exit /b 9
call "%~dp0..\integrations\cmd\enable.cmd"
if errorlevel 1 exit /b 10
set "PROMPT=EXTERNAL$G"
call "%~dp0..\integrations\cmd\disable.cmd"
if not errorlevel 1 exit /b 11
if not "%PROMPT%"=="EXTERNAL$G" exit /b 12
set "SHELLIUM_CMD_ORIGINAL="
set "SHELLIUM_CMD_APPLIED="
set "PROMPT=unsafe&text"
call "%~dp0..\integrations\cmd\enable.cmd"
if not errorlevel 1 exit /b 13
if not "%PROMPT%"=="unsafe&text" exit /b 14
echo CMD session checks passed.
exit /b 0
