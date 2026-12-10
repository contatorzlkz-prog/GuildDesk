@echo off
setlocal
cd /d "%~dp0"

if exist "%~dp0GuildDesk.exe" (
    start "" "%~dp0GuildDesk.exe"
    exit /b 0
)

if exist "%~dp0dist\GuildDesk\GuildDesk.exe" (
    start "" "%~dp0dist\GuildDesk\GuildDesk.exe"
    exit /b 0
)

where cargo >nul 2>nul
if errorlevel 1 (
    echo GuildDesk.exe nao encontrado.
    echo Baixe o pacote GuildDesk-Windows-x64 ou instale Rust para compilar.
    pause
    exit /b 1
)

call "%~dp0build-windows.bat"
if errorlevel 1 exit /b %errorlevel%

start "" "%~dp0dist\GuildDesk\GuildDesk.exe"
