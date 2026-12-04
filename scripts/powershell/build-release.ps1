#!/usr/bin/env pwsh
# Build release script for Word Chain game (PowerShell)

Write-Host "Building Word Chain (release)..." -ForegroundColor Green
cargo build --release

Write-Host "Release build complete!" -ForegroundColor Green
Write-Host "Binary: target/release/word-chain"