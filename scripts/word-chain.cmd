@echo off
REM Master script for Word Chain game - routes to appropriate script (Windows CMD)

set SCRIPT_DIR=%~dp0

if "%1"=="" goto help

set COMMAND=%1
shift

if "%COMMAND%"=="build" (
    call "%SCRIPT_DIR%cmd\build.cmd"
    goto :eof
)

if "%COMMAND%"=="build-release" (
    call "%SCRIPT_DIR%cmd\build-release.cmd"
    goto :eof
)

if "%COMMAND%"=="run" (
    call "%SCRIPT_DIR%cmd\run.cmd" %*
    goto :eof
)

if "%COMMAND%"=="run-release" (
    call "%SCRIPT_DIR%cmd\run-release.cmd" %*
    goto :eof
)

if "%COMMAND%"=="test" (
    call "%SCRIPT_DIR%cmd\test.cmd"
    goto :eof
)

if "%COMMAND%"=="bench" (
    call "%SCRIPT_DIR%cmd\bench.cmd"
    goto :eof
)

if "%COMMAND%"=="clean" (
    call "%SCRIPT_DIR%cmd\clean.cmd"
    goto :eof
)

:help
echo Word Chain - Build ^& Run Scripts
echo.
echo Usage: %~n0 ^<command^> [args...]
echo.
echo Commands:
echo   build          Build debug binary
echo   build-release  Build release binary
echo   run            Run debug binary (passes args to game)
echo   run-release    Run release binary (passes args to game)
echo   test           Run tests, clippy, and format check
echo   bench          Run benchmarks
echo   clean          Clean build artifacts
echo   help           Show this help
echo.
echo Examples:
echo   %~n0 build
echo   %~n0 run -- --help
echo   %~n0 run-release -- --mode timed