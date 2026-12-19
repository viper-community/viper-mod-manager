@echo off
setlocal EnableExtensions DisableDelayedExpansion
rem VIper Mod Manager installer (zip-v2): downloads viper-mod-manager.exe from its GitHub release
rem into %LOCALAPPDATA%\VIper, checks its SHA-256, migrates any legacy viper.exe install while
rem keeping mods/saves/settings intact, adds "VIper Mod Manager" shortcuts to the Desktop and Start
rem menu, installs the VIper Framework into detected runtimes, and starts it.
rem No admin rights. Zero executables inside the zip. Needs Windows 10 1803+ (curl.exe).
rem scripts/package-zip.sh fills in the version, tag and hash below.
set "ZIPVER=@VERSION@"
set "EXE_NAME=viper-mod-manager.exe"
set "EXE_URL=https://github.com/viper-community/viper-mod-manager/releases/download/@TAG@/viper-mod-manager.exe"
set "MIRROR_URL=https://viper-mods.com/releases/@TAG@/viper-mod-manager.exe"
rem Revision of these scripts, sent with bat_open.
set "ZIPREV=3"
set "EXE_SHA256=@SHA256@"
set "EVENT_URL=https://viper-mods.com/api/install/event"
set "FALLBACK=https://viper-mods.com/gta-6-mods-install-guide"
if defined LOCALAPPDATA (set "VDIR=%LOCALAPPDATA%\VIper") else set "VDIR=%USERPROFILE%\AppData\Local\VIper"
set "IID="
set "STEP=prepare"
set "CODE=0"
title VIper Mod Manager installer
echo Installing VIper Mod Manager %ZIPVER% ...

if not exist "%VDIR%\" mkdir "%VDIR%" >nul 2>&1
if not exist "%VDIR%\" (set "STEP=folder" & set "CODE=1" & goto fail)

rem install_id: kept from an earlier install.toml, else a new random one. PowerShell writes the file.
for /f "usebackq delims=" %%i in (`powershell -NoProfile -NonInteractive -ExecutionPolicy Bypass -Command "$q=[char]34; $f=Join-Path $env:VDIR 'install.toml'; $id=''; $t=''; if (Test-Path -LiteralPath $f) { $c=[IO.File]::ReadAllText($f); if ($c -match 'install_id\s*=\s*.([0-9a-fA-F]{32})') { $id=$Matches[1].ToLower() }; if ($c -match 'installed\s*=\s*.([0-9TZ:\-]+)') { $t=$Matches[1] } }; if (-not $id) { $id=[guid]::NewGuid().ToString('N') }; if (-not $t) { $t=[DateTime]::UtcNow.ToString('yyyy-MM-ddTHH:mm:ssZ') }; $l=@(('install_id = '+$q+$id+$q), ('source = '+$q+'zip-v2'+$q), ('installed = '+$q+$t+$q), ('zip_version = '+$q+$env:ZIPVER+$q)); [IO.File]::WriteAllLines($f, $l); $id" 2^>nul`) do set "IID=%%i"
if defined IID if "%IID:~31,1%"=="" set "IID="
if defined IID if not "%IID:~32,1%"=="" set "IID="
if not defined IID call :fallback_id

where curl.exe >nul 2>&1
if errorlevel 1 (set "STEP=curl" & set "CODE=9009" & goto fail)
call :event bat_open "r%ZIPREV%"

rem An existing viper-mod-manager.exe is kept: it updates itself, so it may be newer than this zip.
rem A legacy viper.exe install is migrated smoothly while keeping all mods, saves and settings.
set "STEP=download"
call :event bat_step download
pushd "%VDIR%" || (set "CODE=2" & goto fail)
if exist "%EXE_NAME%" (
  echo VIper Mod Manager is already installed; keeping it, it updates itself.
  goto shortcuts
)
if exist "viper.exe" (
  echo Migrating existing VIper install to VIper Mod Manager ^(mods and saves are kept^)...
)
echo Downloading %EXE_NAME% ...
call :fetch "%EXE_URL%"
if not errorlevel 1 goto place
rem GitHub failed, stalled or sent something else: the same file from viper-mods.com.
set "STEP=download_mirror"
call :event bat_step "download_mirror:%CODE%"
echo The download from GitHub failed (%CODE%); trying viper-mods.com ...
call :fetch "%MIRROR_URL%"
if errorlevel 1 goto fail_pop

:place
set "STEP=place"
move /y "%EXE_NAME%.part" "%EXE_NAME%" >nul
if errorlevel 1 (set "CODE=%ERRORLEVEL%" & goto fail_pop)
if exist "viper.exe" (
  move /y "viper.exe" "viper.legacy.exe" >nul 2>&1
)

:shortcuts
popd
set "STEP=install"
call :event bat_step install
if not exist "%VDIR%\%EXE_NAME%" (set "CODE=missing" & goto fail)
rem Install VIper Framework loader into every runtime found (stub in mods folder, or xinput1_4.dll beside it).
"%VDIR%\%EXE_NAME%" install --quiet
set "STEP=start"
call :event bat_step start
start "" /d "%VDIR%" "%VDIR%\%EXE_NAME%"
if errorlevel 1 (set "CODE=%ERRORLEVEL%" & goto fail)

rem Shortcuts after the start (PowerShell takes several seconds); without them VIper Mod Manager still runs.
set "STEP=shortcuts"
call :event bat_step shortcuts
powershell -NoProfile -NonInteractive -ExecutionPolicy Bypass -Command "try { $s=New-Object -ComObject WScript.Shell; $exe=Join-Path $env:VDIR 'viper-mod-manager.exe'; foreach ($d in @([Environment]::GetFolderPath('Desktop'), [Environment]::GetFolderPath('Programs'))) { if ($d) { $old=Join-Path $d 'VIper.lnk'; if (Test-Path -LiteralPath $old) { Remove-Item -LiteralPath $old -Force -ErrorAction SilentlyContinue }; $k=$s.CreateShortcut((Join-Path $d 'VIper Mod Manager.lnk')); $k.TargetPath=$exe; $k.WorkingDirectory=$env:VDIR; $k.IconLocation=$exe+',0'; $k.Description='VIper Mod Manager'; $k.Save() } }; exit 0 } catch { exit 1 }" >nul 2>&1
if errorlevel 1 call :event bat_step shortcuts_failed
call :event bat_done ""
echo VIper Mod Manager is installed and starting. Next time, open it from the "VIper Mod Manager" shortcut.
endlocal
exit /b 0

:fail_pop
popd
:fail
call :event bat_fail "%STEP%:%CODE%"
echo.
echo VIper Mod Manager could not be installed (step %STEP%, code %CODE%).
echo For help, see: %FALLBACK%
rem Keep the window up long enough to read the link (no key needed; any key closes it).
timeout /t 60 >nul 2>&1
endlocal
exit /b 1

rem :fetch <url>: downloads viper-mod-manager.exe.part and checks its SHA-256.
:fetch
if exist "%EXE_NAME%.part" del /f /q "%EXE_NAME%.part" >nul 2>&1
curl.exe -fL -# --retry 1 --retry-delay 2 --connect-timeout 15 --speed-limit 10000 --speed-time 30 --max-time 1200 -o "%EXE_NAME%.part" "%~1"
if errorlevel 1 (set "CODE=%ERRORLEVEL%" & exit /b 1)
call :event bat_step verify
set "GOT="
for /f "usebackq delims=" %%h in (`powershell -NoProfile -NonInteractive -ExecutionPolicy Bypass -Command "(Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $env:VDIR 'viper-mod-manager.exe.part')).Hash.ToLower()" 2^>nul`) do set "GOT=%%h"
if not defined GOT for /f "skip=1 delims=" %%h in ('certutil -hashfile "%EXE_NAME%.part" SHA256 2^>nul') do if not defined GOT set "GOT=%%h"
if defined GOT set "GOT=%GOT: =%"
if /i not "%GOT%"=="%EXE_SHA256%" (
  del /f /q "%EXE_NAME%.part" >nul 2>&1
  set "CODE=hash"
  exit /b 1
)
exit /b 0

rem :event <stage> <detail>: one install-funnel event, sent in the background (never waits).
:event
if not defined IID exit /b 0
start "" /b curl.exe -s -o NUL --max-time 5 -X POST -H "Content-Type: application/json" --data-binary "{\"v\":1,\"install_id\":\"%IID%\",\"source\":\"zip-v2\",\"stage\":\"%~1\",\"version\":\"%ZIPVER%\",\"runtime\":\"\",\"detail\":\"%~2\"}" "%EVENT_URL%" >nul 2>&1
exit /b 0

rem Without PowerShell: an id from cmd's random numbers, and install.toml written by cmd.
:fallback_id
set "IID="
for /l %%n in (1,1,4) do call :fallback_part
if exist "%VDIR%\install.toml" for /f "usebackq tokens=1,* delims== " %%a in ("%VDIR%\install.toml") do if /i "%%a"=="install_id" set "IID=%%~b"
(
  echo install_id = "%IID%"
  echo source = "zip-v2"
  echo installed = ""
  echo zip_version = "%ZIPVER%"
) > "%VDIR%\install.toml"
exit /b 0
:fallback_part
set /a "R=(%RANDOM% << 16) ^ %RANDOM% ^ (%RANDOM% << 1)"
cmd /c exit /b %R%
set "IID=%IID%%=ExitCode%"
rem cmd's replace ignores case, so these turn A-F into a-f.
set "IID=%IID:A=a%"
set "IID=%IID:B=b%"
set "IID=%IID:C=c%"
set "IID=%IID:D=d%"
set "IID=%IID:E=e%"
set "IID=%IID:F=f%"
exit /b 0
