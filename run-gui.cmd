@echo off
cd /d "%~dp0"
if exist "C:\.dev-cache\cargo-target\debug\awcc-gui.exe" (
    start "" "C:\.dev-cache\cargo-target\debug\awcc-gui.exe"
) else (
    cargo run -p awcc-gui -j 2
)
