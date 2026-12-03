@echo off
rem lpa-wgs Start for Windows: double-click. Runs lpa-wgs-start.ps1 next to this file.
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0lpa-wgs-start.ps1" %*
