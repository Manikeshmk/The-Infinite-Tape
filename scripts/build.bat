@echo off
REM Build script for The Infinite Tape (Windows)

setlocal enabledelayedexpansion

echo.
echo ╔════════════════════════════════════════╗
echo ║  The Infinite Tape - Build Script     ║
echo ╚════════════════════════════════════════╝
echo.

REM Parse arguments
set BUILD_TYPE=%1
if "!BUILD_TYPE!"=="" set BUILD_TYPE=release

echo Build Type: !BUILD_TYPE!
echo.

REM Execute build
if "!BUILD_TYPE!"=="debug" (
    echo Building debug version...
    cargo build
    if !ERRORLEVEL! EQU 0 (
        echo.
        echo Build complete! Run with:
        echo   target\debug\infinite-tape.exe --mode explore
    )
) else if "!BUILD_TYPE!"=="release" (
    echo Building optimized release version...
    cargo build --release
    if !ERRORLEVEL! EQU 0 (
        echo.
        echo Build complete! Run with:
        echo   target\release\infinite-tape.exe --mode explore
    )
) else if "!BUILD_TYPE!"=="clean" (
    echo Cleaning previous builds...
    cargo clean
    echo.
    echo Rebuild with: build.bat release
) else if "!BUILD_TYPE!"=="test" (
    echo Running tests...
    cargo test --release
) else if "!BUILD_TYPE!"=="bench" (
    echo Building for benchmarks...
    cargo build --release
    echo.
    echo Run benchmarks with:
    echo   target\release\infinite-tape.exe --mode benchmark
) else if "!BUILD_TYPE!"=="run" (
    echo Building and running...
    cargo run --release -- --mode explore
) else (
    echo Usage: build.bat [debug^|release^|clean^|test^|bench^|run]
    exit /b 1
)

if !ERRORLEVEL! NEQ 0 (
    echo.
    echo Build failed!
    exit /b !ERRORLEVEL!
)

echo.
echo Build succeeded!
