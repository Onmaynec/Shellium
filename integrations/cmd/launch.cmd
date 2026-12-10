@echo off
call "%~dp0enable.cmd"
if errorlevel 1 echo Shellium could not start. Normal CMD remains available. 1>&2
