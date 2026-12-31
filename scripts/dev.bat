@echo off
rem PureDesk dev hot-start (Windows only):
rem   1) vite dev server (frontend hot reload, devUrl http://localhost:5173)
rem   2) cargo build debug
rem   3) copy exe to E:\PureDesk-Test (Medium integrity location) and launch.
rem      If the source tree on E:\codespace carries a Low integrity label,
rem      running in place makes WebView2 fail with 0x800700AA "resource in use";
rem      the Medium-IL copy starts cleanly.
rem Log file: E:\PureDesk-Test\puredesk.log
rem On macOS or a normal (no Low label) Windows tree, just use: npm run tauri dev
rem Keep this file ASCII-only (Chinese comments break cmd's GBK parsing).
setlocal
cd /d "%~dp0.."

if not exist "E:\PureDesk-Test" mkdir "E:\PureDesk-Test"

rem 1) frontend hot reload (background window)
start "PureDesk-Vite" npm run dev

rem 2) build debug binary (includes Rust changes)
pushd src-tauri
cargo build || goto :fail
popd

rem 3) copy to Medium-IL location and launch
copy /Y "src-tauri\target\debug\puredesk.exe" "E:\PureDesk-Test\puredesk.exe" || goto :fail
start "" "E:\PureDesk-Test\puredesk.exe"
echo PureDesk dev launched from E:\PureDesk-Test (Medium IL); frontend hot reload via vite.
exit /b 0

:fail
echo Failed to start. See errors above.
exit /b 1
