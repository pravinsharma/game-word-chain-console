#!/usr/bin/env bash
# Build script for Word Chain game

set -e

echo "Building Word Chain (debug)..."
cargo build

echo "Build complete!"
echo "Binary: target/debug/word-chain"