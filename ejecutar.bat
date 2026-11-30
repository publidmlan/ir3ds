@echo off
setlocal EnableDelayedExpansion
cd /d "%~dp0"

set "EXE=target\release\ir3ds.exe"

if not exist "%EXE%" (
    echo Compilando la interfaz grafica...
    "%USERPROFILE%\.cargo\bin\cargo.exe" build --release --bin ir3ds
    if errorlevel 1 exit /b 1
)

echo Abriendo la interfaz grafica...
start "" "%EXE%"
