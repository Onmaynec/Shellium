@echo off
setlocal DisableDelayedExpansion
set "_binary=%~dp0..\..\target\release\shellium.exe"
if not exist "%_binary%" (
    echo Shellium binary not found. Build with cargo build --release. 1>&2
    exit /b 1
)
set "_saved="
set "_next="
for /f "tokens=1-3 delims=|" %%A in ('""%_binary%" cmd plan-enable"') do (
    if "%%A"=="SHELLIUM3" (
        set "_saved=%%B"
        set "_next=%%C"
    )
)
if not defined _saved exit /b 1
if not defined _next exit /b 1
endlocal & set "SHELLIUM_CMD_ORIGINAL=%_saved%" & set "SHELLIUM_CMD_APPLIED=%_next%" & set "PROMPT=%_next%"
exit /b 0
