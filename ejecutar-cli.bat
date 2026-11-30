@echo off
setlocal EnableDelayedExpansion
cd /d "%~dp0"

set "EXE=target\release\ir3ds-cli.exe"

if not exist "%EXE%" (
    echo Compilando el cliente de linea de comandos...
    "%USERPROFILE%\.cargo\bin\cargo.exe" build --release --bin ir3ds-cli
    if errorlevel 1 exit /b 1
)

if "%~1"=="" (
    set /p "IP=IP de la 3DS (ej. 192.168.1.50): "
    "%EXE%" --ip "!IP!"
) else (
    "%EXE%" %*
)
