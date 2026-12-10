@echo off
call "%~dp0enable.cmd"
if errorlevel 1 (
    echo Shellium could not start. Normal CMD remains available. 1>&2
    exit /b 0
)
"%~dp0..\..\target\release\shellium.exe" startup render
exit /b 0
