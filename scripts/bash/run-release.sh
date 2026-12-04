#!/usr/bin/env bash
# Run release script for Word Chain game

set -e

echo "Running Word Chain (release)..."
./target/release/word-chain "$@"