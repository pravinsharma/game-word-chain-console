@echo off
REM Build release script for Word Chain game (Windows CMD)

echo Building Word Chain (release)...
cargo build --release

echo Release build complete!
echo Binary: target\release\word-chain.exe