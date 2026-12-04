#!/usr/bin/env pwsh
# Clean script for Word Chain game (PowerShell)

Write-Host "Cleaning build artifacts..." -ForegroundColor Green
cargo clean

Write-Host "Clean complete!" -ForegroundColor Green