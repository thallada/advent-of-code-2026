# Advent of Code 2026

Do I even remember how to code? Let's find out!

## Running

By request of AoC creator, I haven't included the input files (e.g. src/input/day01.txt). Log into the Advent of Code site and save the inputs there to the src/input/ folder.

To run all days: `cargo run`.

To run a specific day and/or part: `cargo run -- --day 1 --part 1`.

To run in super-fast prod mode: `cargo run --release`.

To run with debug logs enabled: `RUST_LOG=debug cargo run`.

To run all the tests against included test input files: `RUST_LOG=debug cargo test -- --no-capture`.

To run the tests for a specific day and/or part: `RUST_LOG=debug cargo test day01::tests::test_part1 -- --no-capture`.

## Benchmarks

Because this is over-engineered, I've included benchmarks for each day's solution. Because, why not?

To run benchmarks: `cargo bench`. Or a specific day and/or part: `cargo bench -- "day02 part1"`.

### Results

These were all run on my personal machine, an AMD Ryzen 9 3900X 12-Core Processor with 32 GB RAM, on Linux (WSL), with nightly rust.

Timings are given as: [lower-bound **best-estimate** upper-bound]

| Day | Part 1                          | Part 2                          |
| --- | ------------------------------- | ------------------------------- |
| 01  | [46.907 µs 47.061 µs 47.216 µs] | [47.281 µs 47.546 µs 47.821 µs] |
| 02  | [3.1040 µs 3.1263 µs 3.1505 µs] | [6.7781 µs 6.8259 µs 6.8748 µs] |

## Profiling

To aid in increasing performance, the `pprof` crate can be used to generate flamegraphs off of the benchmarks.

To run profiling across all benchmarks: `cargo bench --bench aoc -- --profile-time 10`.

To run profile the benchmark for a specific day and/or part: `cargo bench --bench aoc -- --profile-time 30 "day01 part1"`.

The flamegraphs will be generated in `target/criterion/<benchmark_name>/profile/flamegraph.svg`.
