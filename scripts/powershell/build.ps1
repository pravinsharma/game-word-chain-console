#!/usr/bin/env pwsh
# Build script for Word Chain game (PowerShell)

Write-Host "Building Word Chain (debug)..." -ForegroundColor Green
cargo build

Write-Host "Build complete!" -ForegroundColor Green
Write-Host "Binary: target/debug/word-chain"