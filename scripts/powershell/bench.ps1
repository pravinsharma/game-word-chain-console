#!/usr/bin/env pwsh
# Benchmark script for Word Chain game (PowerShell)

Write-Host "Running benchmarks..." -ForegroundColor Green
cargo bench --bench word_chain_bench

Write-Host "Benchmarks complete!" -ForegroundColor Green