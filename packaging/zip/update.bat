@echo off
setlocal EnableExtensions DisableDelayedExpansion
rem VIper Mod Manager updater (zip-v2): runs `viper-mod-manager.exe update` in %LOCALAPPDATA%\VIper,
rem or fetches viper-mod-manager.exe again (same release and SHA-256 check as install.bat) when missing.
rem scripts/package-zip.sh fills in the version, tag and hash below.
set "ZIPVER=@VERSION@"
set "EXE_NAME=viper-mod-manager.exe"
set "EXE_URL=https://github.com/viper-community/viper-mod-manager/releases/download/@TAG@/viper-mod-manager.exe"
set "MIRROR_URL=https://viper-mods.com/releases/@TAG@/viper-mod-manager.exe"
set "EXE_SHA256=@SHA256@"
set "EVENT_URL=https://viper-mods.com/api/install/event"
set "FALLBACK=https://viper-mods.com/download/exe"
if defined LOCALAPPDATA (set "VDIR=%LOCALAPPDATA%\VIper") else set "VDIR=%USERPROFILE%\AppData\Local\VIper"
set "IID="
set "STEP=prepare"
set "CODE=0"
title VIper Mod Manager updater
echo Updating VIper Mod Manager ...

rem The install_id install.bat wrote (no id: no events).
if exist "%VDIR%\install.toml" for /f "usebackq tokens=1,* delims== " %%a in ("%VDIR%\install.toml") do if /i "%%a"=="install_id" set "IID=%%~b"
call :event update_bat_open ""

if not exist "%VDIR%\%EXE_NAME%" goto refetch
set "STEP=update"
"%VDIR%\%EXE_NAME%" update
"%VDIR%\%EXE_NAME%" install --quiet
if errorlevel 1 (set "CODE=%ERRORLEVEL%" & goto fail)
call :event update_bat_done ""
echo VIper Mod Manager is up to date.
endlocal
exit /b 0

:refetch
set "STEP=download"
if not exist "%VDIR%\" mkdir "%VDIR%" >nul 2>&1
pushd "%VDIR%" || (set "CODE=folder" & goto fail)
if exist "%EXE_NAME%.part" del /f /q "%EXE_NAME%.part" >nul 2>&1
echo Downloading %EXE_NAME% ...
curl.exe -fL -# --retry 1 --retry-delay 2 --connect-timeout 15 --speed-limit 10000 --speed-time 30 --max-time 1200 -o "%EXE_NAME%.part" "%EXE_URL%"
if not errorlevel 1 goto verify
rem GitHub failed or stalled: the same file from viper-mods.com (checked against the same hash).
set "STEP=download_mirror"
if exist "%EXE_NAME%.part" del /f /q "%EXE_NAME%.part" >nul 2>&1
curl.exe -fL -# --retry 1 --retry-delay 2 --connect-timeout 15 --speed-limit 10000 --speed-time 30 --max-time 1200 -o "%EXE_NAME%.part" "%MIRROR_URL%"
if errorlevel 1 (set "CODE=%ERRORLEVEL%" & goto fail_pop)
:verify
set "STEP=verify"
set "GOT="
for /f "usebackq delims=" %%h in (`powershell -NoProfile -NonInteractive -ExecutionPolicy Bypass -Command "(Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $env:VDIR 'viper-mod-manager.exe.part')).Hash.ToLower()" 2^>nul`) do set "GOT=%%h"
if not defined GOT for /f "skip=1 delims=" %%h in ('certutil -hashfile "%EXE_NAME%.part" SHA256 2^>nul') do if not defined GOT set "GOT=%%h"
if defined GOT set "GOT=%GOT: =%"
if /i not "%GOT%"=="%EXE_SHA256%" (
  del /f /q "%EXE_NAME%.part" >nul 2>&1
  set "CODE=hash"
  goto fail_pop
)
set "STEP=place"
move /y "%EXE_NAME%.part" "%EXE_NAME%" >nul
if errorlevel 1 (set "CODE=%ERRORLEVEL%" & goto fail_pop)
if exist "viper.exe" move /y "viper.exe" "viper.legacy.exe" >nul 2>&1
popd
"%VDIR%\%EXE_NAME%" install --quiet
rem The mod manager updates itself to the newest release on its next start.
call :event update_bat_done "refetched"
echo VIper Mod Manager was downloaded again. Start it from the "VIper Mod Manager" shortcut.
endlocal
exit /b 0

:fail_pop
popd
:fail
call :event update_bat_fail "%STEP%:%CODE%"
echo.
echo VIper Mod Manager could not be updated (step %STEP%, code %CODE%).
echo Download directly instead: %FALLBACK%
timeout /t 60 >nul 2>&1
endlocal
exit /b 1

rem :event <stage> <detail>: one install-funnel event, sent in the background (never waits).
:event
if not defined IID exit /b 0
start "" /b curl.exe -s -o NUL --max-time 5 -X POST -H "Content-Type: application/json" --data-binary "{\"v\":1,\"install_id\":\"%IID%\",\"source\":\"zip-v2\",\"stage\":\"%~1\",\"version\":\"%ZIPVER%\",\"runtime\":\"\",\"detail\":\"%~2\"}" "%EVENT_URL%" >nul 2>&1
exit /b 0
