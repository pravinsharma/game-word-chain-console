@echo off
REM Benchmark script for Word Chain game (Windows CMD)

echo Running benchmarks...
cargo bench --bench word_chain_bench

echo Benchmarks complete!