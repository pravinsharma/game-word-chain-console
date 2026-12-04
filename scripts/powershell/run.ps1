#!/usr/bin/env pwsh
# Run script for Word Chain game (PowerShell)

param(
    [string[]]$Args
)

Write-Host "Running Word Chain (debug)..." -ForegroundColor Green
cargo run @Args