#!/usr/bin/env bash
# Build release script for Word Chain game

set -e

echo "Building Word Chain (release)..."
cargo build --release

echo "Release build complete!"
echo "Binary: target/release/word-chain"