@echo off
setlocal EnableExtensions

chcp 65001 >nul 2>&1
title AERO Studio - VS Code Extension Uninstaller

set "SILENT=0"
if /I "%~1"=="--silent" set "SILENT=1"
if /I "%~1"=="/S" set "SILENT=1"

set "EXT_ID=aero-lang.aero-studio"

if "%SILENT%"=="0" (
    echo ============================================================
    echo   AERO Studio - VS Code Extension Uninstaller
    echo ============================================================
    echo.
)

set "CODE_CMD="
for /f "delims=" %%I in ('where code.cmd 2^>nul') do (
    if not defined CODE_CMD set "CODE_CMD=%%I"
)
if not defined CODE_CMD (
    if exist "%LOCALAPPDATA%\Programs\Microsoft VS Code\bin\code.cmd" (
        set "CODE_CMD=%LOCALAPPDATA%\Programs\Microsoft VS Code\bin\code.cmd"
    )
)

if defined CODE_CMD (
    echo [1/2] VS Code uzerinden kaldiriliyor...
    call "%CODE_CMD%" --uninstall-extension %EXT_ID% >nul 2>&1
)

echo [2/2] Eklenti klasorleri temizleniyor...
for /d %%D in ("%USERPROFILE%\.vscode\extensions\%EXT_ID%-*") do (
    rmdir /s /q "%%D" >nul 2>&1
)

echo.
echo [OK] AERO Studio VS Code eklentisi kaldirildi.
if "%SILENT%"=="0" (
    echo.
    pause
)
exit /b 0
