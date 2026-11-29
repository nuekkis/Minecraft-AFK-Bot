@echo off
cd /d "%~dp0"
if exist "ui\target\release\minecraft-afk-bot-ui.exe" (
    start "" "ui\target\release\minecraft-afk-bot-ui.exe"
) else if exist "ui\target\debug\minecraft-afk-bot-ui.exe" (
    start "" "ui\target\debug\minecraft-afk-bot-ui.exe"
) else (
    echo Derlenmis uygulama bulunamadi. Lutfen once "cd ui && cargo build --release" calistirin.
    pause
)
