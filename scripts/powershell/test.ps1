#!/usr/bin/env pwsh
# Test script for Word Chain game (PowerShell)

Write-Host "Running tests..." -ForegroundColor Green
cargo test --all-targets

Write-Host "Running clippy..." -ForegroundColor Green
cargo clippy -- -D warnings

Write-Host "Checking formatting..." -ForegroundColor Green
cargo fmt --check

Write-Host "All checks passed!" -ForegroundColor Green