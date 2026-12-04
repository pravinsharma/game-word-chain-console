#!/usr/bin/env pwsh
# Run release script for Word Chain game (PowerShell)

param(
    [string[]]$Args
)

Write-Host "Running Word Chain (release)..." -ForegroundColor Green
& ./target/release/word-chain @Args