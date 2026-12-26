@echo off
cd /d "%~dp0"
set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
call build_web.bat
if errorlevel 1 exit /b 1
cargo run --release -p tower-app
