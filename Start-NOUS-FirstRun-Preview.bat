@echo off
setlocal
cd /d "%~dp0"
if errorlevel 1 goto fail
where npm >nul 2>&1
if errorlevel 1 goto fail
if not exist "node_modules\@tauri-apps\cli" goto fail
echo Starting a fresh isolated NOUS preview. Installed Beta data is not opened.
call npm run tauri:preview
if errorlevel 1 goto fail
exit /b 0
:fail
echo Preview did not start. Check Node.js, Rust and local dependencies above.
echo No fallback to the normal database will be attempted.
pause
exit /b 1
