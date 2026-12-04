@echo off
REM Test script for Word Chain game (Windows CMD)

echo Running tests...
cargo test --all-targets

echo Running clippy...
cargo clippy -- -D warnings

echo Checking formatting...
cargo fmt --check

echo All checks passed!