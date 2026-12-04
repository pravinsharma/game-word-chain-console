#!/usr/bin/env bash
# Master script for Word Chain game - routes to appropriate script

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
COMMAND="${1:-help}"

case "$COMMAND" in
    build)
        "$SCRIPT_DIR/bash/build.sh"
        ;;
    build-release)
        "$SCRIPT_DIR/bash/build-release.sh"
        ;;
    run)
        shift
        "$SCRIPT_DIR/bash/run.sh" "$@"
        ;;
    run-release)
        shift
        "$SCRIPT_DIR/bash/run-release.sh" "$@"
        ;;
    test)
        "$SCRIPT_DIR/bash/test.sh"
        ;;
    bench)
        "$SCRIPT_DIR/bash/bench.sh"
        ;;
    clean)
        "$SCRIPT_DIR/bash/clean.sh"
        ;;
    help|*)
        echo "Word Chain - Build & Run Scripts"
        echo ""
        echo "Usage: $0 <command> [args...]"
        echo ""
        echo "Commands:"
        echo "  build          Build debug binary"
        echo "  build-release  Build release binary"
        echo "  run            Run debug binary (passes args to game)"
        echo "  run-release    Run release binary (passes args to game)"
        echo "  test           Run tests, clippy, and format check"
        echo "  bench          Run benchmarks"
        echo "  clean          Clean build artifacts"
        echo "  help           Show this help"
        echo ""
        echo "Examples:"
        echo "  $0 build"
        echo "  $0 run -- --help"
        echo "  $0 run-release -- --mode timed"
        ;;
esac