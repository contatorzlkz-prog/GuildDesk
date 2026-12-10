@echo off
setlocal EnableExtensions
title GuildDesk - Instalacao automatica
cd /d "%~dp0"

fltmc >nul 2>&1
if errorlevel 1 (
    echo.
    echo O GuildDesk precisa de permissao de administrador para instalar ferramentas.
    powershell -NoProfile -ExecutionPolicy Bypass -Command "Start-Process -FilePath '%~f0' -ArgumentList '--elevated' -Verb RunAs"
    exit /b
)

if /i "%~1"=="--elevated" shift

echo.
echo ============================================================
echo                 GUILDDESK - PREPARAR E COMPILAR
echo ============================================================
echo.
echo Este instalador prepara automaticamente o que estiver faltando:
echo   - Rust para Windows x64
echo   - Microsoft C++ Build Tools
echo   - Windows SDK
echo Depois compila o GuildDesk.exe e cria o pacote ZIP.
echo.
echo Nao instala VS Code nem o Visual Studio completo.
echo A instalacao exige internet e alguns GB livres.
echo.

powershell -NoProfile -ExecutionPolicy Bypass -Command "if ([Environment]::Is64BitOperatingSystem) { exit 0 } else { exit 1 }"
if errorlevel 1 (
    echo ERRO: o GuildDesk precisa de Windows 64 bits.
    goto :failed
)

set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
where cargo >nul 2>&1
if errorlevel 1 (
    echo [1/5] Baixando Rust...
    powershell -NoProfile -ExecutionPolicy Bypass -Command "$ProgressPreference='SilentlyContinue'; [Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12; Invoke-WebRequest -Uri 'https://static.rust-lang.org/rustup/dist/x86_64-pc-windows-msvc/rustup-init.exe' -OutFile (Join-Path $env:TEMP 'GuildDesk-rustup-init.exe')"
    if errorlevel 1 goto :failed
    start /wait "" "%TEMP%\GuildDesk-rustup-init.exe" -y --default-host x86_64-pc-windows-msvc --default-toolchain stable --profile minimal
    if errorlevel 1 goto :failed
    set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
)

where rustup >nul 2>&1
if errorlevel 1 (
    echo ERRO: rustup nao foi encontrado. Reinstale Rust pelo site oficial.
    goto :failed
)

echo [2/5] Preparando Rust MSVC para Windows x64...
rustup toolchain install stable-x86_64-pc-windows-msvc --profile minimal
if errorlevel 1 goto :failed
rustup default stable-x86_64-pc-windows-msvc
if errorlevel 1 goto :failed

set "VSWHERE=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe"
set "VS_INSTALL="
if exist "%VSWHERE%" (
    "%VSWHERE%" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -requires Microsoft.VisualStudio.Component.Windows10SDK.19041 -property installationPath > "%TEMP%\GuildDesk-vs-path.txt"
    if exist "%TEMP%\GuildDesk-vs-path.txt" set /p VS_INSTALL=<"%TEMP%\GuildDesk-vs-path.txt"
)

if not defined VS_INSTALL (
    echo.
    echo [3/5] Baixando Microsoft C++ Build Tools e Windows SDK...
    echo Esta etapa pode demorar e ocupar varios GB.
    powershell -NoProfile -ExecutionPolicy Bypass -Command "$ProgressPreference='SilentlyContinue'; [Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12; Invoke-WebRequest -Uri 'https://aka.ms/vs/17/release/vs_BuildTools.exe' -OutFile (Join-Path $env:TEMP 'GuildDesk-vs_BuildTools.exe')"
    if errorlevel 1 goto :failed

    echo.
    echo [4/5] Instalando apenas os componentes de compilacao C++...
    start /wait "" "%TEMP%\GuildDesk-vs_BuildTools.exe" --passive --wait --norestart --nocache --installPath "%ProgramFiles(x86)%\Microsoft Visual Studio\2022\BuildTools" --add Microsoft.VisualStudio.Workload.VCTools --add Microsoft.VisualStudio.Component.VC.Tools.x86.x64 --add Microsoft.VisualStudio.Component.Windows10SDK.19041
    set "VS_EXIT=%ERRORLEVEL%"
    if not "%VS_EXIT%"=="0" if not "%VS_EXIT%"=="3010" (
        echo ERRO: instalacao do Build Tools terminou com codigo %VS_EXIT%.
        goto :failed
    )

    set "VS_INSTALL="
    if exist "%VSWHERE%" (
        "%VSWHERE%" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -requires Microsoft.VisualStudio.Component.Windows10SDK.19041 -property installationPath > "%TEMP%\GuildDesk-vs-path.txt"
        if exist "%TEMP%\GuildDesk-vs-path.txt" set /p VS_INSTALL=<"%TEMP%\GuildDesk-vs-path.txt"
    )
)

if not defined VS_INSTALL (
    echo ERRO: o MSVC/Windows SDK nao foi localizado.
    echo Reinicie o Windows e execute INSTALAR-TUDO.bat novamente.
    goto :failed
)

if not exist "%VS_INSTALL%\Common7\Tools\VsDevCmd.bat" (
    echo ERRO: ambiente de compilacao do Build Tools nao encontrado.
    goto :failed
)

echo.
echo [5/5] Configurando o linker e compilando GuildDesk...
call "%VS_INSTALL%\Common7\Tools\VsDevCmd.bat" -arch=x64 -host_arch=x64
if errorlevel 1 goto :failed

where link.exe >nul 2>&1
if errorlevel 1 (
    echo ERRO: link.exe continua ausente. Reinicie o Windows e tente de novo.
    goto :failed
)

set "RUSTFLAGS=-C target-feature=+crt-static"
call "%~dp0build-windows.bat"
if errorlevel 1 goto :failed

echo.
echo GuildDesk pronto! Abrindo dist\GuildDesk...
start "" explorer "%~dp0dist\GuildDesk"
echo.
pause
exit /b 0

:failed
echo.
echo A preparacao nao foi concluida. Confira a mensagem acima.
echo Se o instalador pedir reinicializacao, reinicie o Windows e execute
echo INSTALAR-TUDO.bat novamente.
echo.
pause
exit /b 1
