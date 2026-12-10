@echo off
setlocal DisableDelayedExpansion
set "_binary=%~dp0..\..\target\release\shellium.exe"
if not exist "%_binary%" (
    echo Shellium binary not found. Build with cargo build --release. 1>&2
    exit /b 1
)
set "_saved="
set "_inactive="
for /f "tokens=1-2 delims=|" %%A in ('""%_binary%" cmd plan-disable"') do (
    if "%%A"=="SHELLIUM3" set "_saved=%%B"
    if "%%A"=="INACTIVE" set "_inactive=1"
)
if defined _inactive exit /b 0
if not defined _saved exit /b 1
if "%_saved%"=="~unset~" set "_saved="
endlocal & set "PROMPT=%_saved%" & set "SHELLIUM_CMD_ORIGINAL=" & set "SHELLIUM_CMD_APPLIED="
exit /b 0
