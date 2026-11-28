@echo off
rem Double-click entry for serve.ps1 in this folder; keeps the window on failure.
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0serve.ps1" %*
if errorlevel 1 pause
