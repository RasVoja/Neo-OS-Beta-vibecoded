@echo off
rem Neo Suitcase: double-click me on the old computer.
rem I only read; what I find goes beside me, into this folder.
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0pack.ps1" %*
if errorlevel 1 pause
