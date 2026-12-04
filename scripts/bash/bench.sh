#!/usr/bin/env bash
# Benchmark script for Word Chain game

set -e

echo "Running benchmarks..."
cargo bench --bench word_chain_bench

echo "Benchmarks complete!"