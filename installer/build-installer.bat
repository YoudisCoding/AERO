@echo off
setlocal
title AERO NSIS Installer Builder
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0build-installer.ps1"
if errorlevel 1 (
    echo.
    echo [HATA] Kurulum paketi olusturulamadi.
    pause
    exit /b 1
)
echo.
pause
exit /b 0
