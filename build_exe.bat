@echo off
setlocal
cd /d "%~dp0"
title Build Pro Image Converter (Rust)

where cargo >nul 2>nul
if errorlevel 1 (
    if exist "%USERPROFILE%\.cargo\bin\cargo.exe" (
        set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
    ) else (
        echo Rust / Cargo was not found. Install from https://rustup.rs/
        pause
        exit /b 1
    )
)

set "CARGO_TARGET="
set "OUT_EXE=target\release\ProImageConverter.exe"
where cl >nul 2>nul
if errorlevel 1 (
    where x86_64-w64-mingw32-clang >nul 2>nul
    if not errorlevel 1 (
        set "CARGO_TARGET=--target x86_64-pc-windows-gnullvm"
        set "OUT_EXE=target\x86_64-pc-windows-gnullvm\release\ProImageConverter.exe"
    )
)

echo Building ProImageConverter.exe (release)...
cargo build --release %CARGO_TARGET% --locked
if errorlevel 1 (
    echo Falling back without --locked...
    cargo build --release %CARGO_TARGET%
    if errorlevel 1 (
        echo.
        echo Build failed. Review the compiler output above.
        pause
        exit /b 1
    )
)

if not exist "dist" mkdir "dist"
copy /y "%OUT_EXE%" "dist\ProImageConverter.exe" >nul
if defined CARGO_TARGET (
    for /f "delims=" %%D in ('dir /b /s "target\x86_64-pc-windows-gnullvm\release\build\webview2-com-sys\WebView2Loader.dll" 2^>nul ^| findstr /i "\\x64\\"') do (
        copy /y "%%D" "dist\WebView2Loader.dll" >nul
    )
    powershell -NoProfile -Command "Compress-Archive -Force -Path 'dist\ProImageConverter.exe','dist\WebView2Loader.dll' -DestinationPath 'dist\ProImageConverter-Portable.zip'"
) else (
    if exist "dist\WebView2Loader.dll" del /q "dist\WebView2Loader.dll" >nul
)

set "ISCC="
if exist "%ProgramFiles(x86)%\Inno Setup 6\ISCC.exe" set "ISCC=%ProgramFiles(x86)%\Inno Setup 6\ISCC.exe"
if not defined ISCC (
    where iscc >nul 2>nul
    if not errorlevel 1 set "ISCC=iscc"
)
if defined ISCC (
    echo Building Inno Setup installer...
    "%ISCC%" "installer\ProImageConverter.iss"
) else (
    echo Inno Setup 6 not found; skipping installer build.
)

echo.
echo Build finished: dist\ProImageConverter.exe
if exist "dist\ProImageConverter-Portable.zip" echo Portable ZIP:   dist\ProImageConverter-Portable.zip
if exist "dist\ProImageConverter-Setup.exe" echo Installer EXE:  dist\ProImageConverter-Setup.exe
pause
exit /b 0
