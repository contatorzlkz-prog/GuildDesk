@echo off
setlocal
cd /d "%~dp0"

where cargo >nul 2>nul
if errorlevel 1 (
    echo Rust/Cargo nao encontrado. Instale Rust stable pelo site oficial:
    echo https://www.rust-lang.org/tools/install
    pause
    exit /b 1
)

echo Compilando GuildDesk para Windows x64...
cargo build --release --features discord-api --jobs 1
if errorlevel 1 (
    echo.
    echo A compilacao falhou. Veja a mensagem acima.
    pause
    exit /b 1
)

if not exist "dist\GuildDesk" mkdir "dist\GuildDesk"
copy /y "target\release\guilddesk.exe" "dist\GuildDesk\GuildDesk.exe" >nul
copy /y "README.md" "dist\GuildDesk\README.md" >nul
copy /y "LICENSE" "dist\GuildDesk\LICENSE" >nul
copy /y ".env.example" "dist\GuildDesk\.env.example" >nul
copy /y "run-windows.bat" "dist\GuildDesk\run-windows.bat" >nul
if not exist "dist\GuildDesk\docs" mkdir "dist\GuildDesk\docs"
copy /y "docs\API_SCOPE.md" "dist\GuildDesk\docs\API_SCOPE.md" >nul

if exist "dist\GuildDesk-Windows-x64.zip" del /q "dist\GuildDesk-Windows-x64.zip"
powershell -NoProfile -ExecutionPolicy Bypass -Command "Compress-Archive -Path 'dist\GuildDesk\*' -DestinationPath 'dist\GuildDesk-Windows-x64.zip' -Force"
if errorlevel 1 (
    echo Nao foi possivel criar o ZIP.
    pause
    exit /b 1
)

echo.
echo Executavel: dist\GuildDesk\GuildDesk.exe
echo Pacote:     dist\GuildDesk-Windows-x64.zip
pause
