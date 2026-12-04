#!/usr/bin/env pwsh
# Master script for Word Chain game - routes to appropriate script (PowerShell)

param(
    [string]$Command = "help",
    [string[]]$Args
)

$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Definition

switch ($Command) {
    "build" {
        & "$ScriptDir/powershell/build.ps1"
    }
    "build-release" {
        & "$ScriptDir/powershell/build-release.ps1"
    }
    "run" {
        & "$ScriptDir/powershell/run.ps1" @Args
    }
    "run-release" {
        & "$ScriptDir/powershell/run-release.ps1" @Args
    }
    "test" {
        & "$ScriptDir/powershell/test.ps1"
    }
    "bench" {
        & "$ScriptDir/powershell/bench.ps1"
    }
    "clean" {
        & "$ScriptDir/powershell/clean.ps1"
    }
    default {
        Write-Host "Word Chain - Build & Run Scripts" -ForegroundColor Cyan
        Write-Host ""
        Write-Host "Usage: .\word-chain.ps1 <command> [args...]"
        Write-Host ""
        Write-Host "Commands:"
        Write-Host "  build          Build debug binary"
        Write-Host "  build-release  Build release binary"
        Write-Host "  run            Run debug binary (passes args to game)"
        Write-Host "  run-release    Run release binary (passes args to game)"
        Write-Host "  test           Run tests, clippy, and format check"
        Write-Host "  bench          Run benchmarks"
        Write-Host "  clean          Clean build artifacts"
        Write-Host "  help           Show this help"
        Write-Host ""
        Write-Host "Examples:"
        Write-Host "  .\word-chain.ps1 build"
        Write-Host "  .\word-chain.ps1 run -- --help"
        Write-Host "  .\word-chain.ps1 run-release -- --mode timed"
    }
}