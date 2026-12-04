#!/usr/bin/env bash
# Test script for Word Chain game

set -e

echo "Running tests..."
cargo test --all-targets

echo "Running clippy..."
cargo clippy -- -D warnings

echo "Checking formatting..."
cargo fmt --check

echo "All checks passed!"