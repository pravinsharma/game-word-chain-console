@echo off
REM Build script for Word Chain game (Windows CMD)

echo Building Word Chain (debug)...
cargo build

echo Build complete!
echo Binary: target\debug\word-chain.exe