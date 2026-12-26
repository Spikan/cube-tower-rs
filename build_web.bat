@echo off
setlocal
set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
cd /d "%~dp0"
cargo build --release -p tower-web --target wasm32-unknown-unknown
if errorlevel 1 exit /b 1
if not exist "docs" mkdir "docs"
copy /Y "web\index.html" "docs\index.html" >nul
copy /Y "target\wasm32-unknown-unknown\release\tower_web.wasm" "docs\tower_web.wasm" >nul
if exist "web\audio" (
  if not exist "docs\audio" mkdir "docs\audio"
  copy /Y "web\audio\*.*" "docs\audio\" >nul 2>nul
)
echo Built docs\tower_web.wasm and synced docs\index.html + audio
