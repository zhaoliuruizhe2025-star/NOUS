@echo off
setlocal
cd /d "%~dp0"
if errorlevel 1 goto fail
where npm >nul 2>&1
if errorlevel 1 (
  echo npm was not found. Install Node.js and reopen this launcher.
  goto fail
)
if not exist "node_modules\@tauri-apps\cli" (
  echo Local project dependencies are missing. Run npm ci in this repository first.
  goto fail
)
call npm run tauri:dev
if errorlevel 1 goto fail
exit /b 0
:fail
echo.
echo NOUS did not start. The error remains above.
pause
exit /b 1
