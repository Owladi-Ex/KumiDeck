@echo off
rem Jalankan KumiDeck hasil build sendiri.
setlocal
cd /d "%~dp0"

set "EXE=_exe\KumiDeck.exe"
if not exist "%EXE%" set "EXE=native-rs\kumideck\target\release\kumideck.exe"
if not exist "%EXE%" (
  echo.
  echo   KumiDeck.exe belum dibangun. Jalankan ini dulu di PowerShell:
  echo.
  echo     .\scripts\rilis.ps1 -HanyaExe
  echo.
  pause
  exit /b 1
)
start "" "%EXE%"
