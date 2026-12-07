# AdventOfCode_2026

A command-line runner for Rust solutions to [Advent of Code 2026](https://adventofcode.com/2026).

## Run a solution

From the repository root, run `cargo run` to run all registered days in order.
The runner reports errors and continues to the next day, then exits with a
nonzero status if any day failed. To run just one day, pass its number:

```sh
cargo run -- 1
```

The runner reads `input/day_01.txt` for Day 1 and prints the parse time and the
Part 1 and Part 2 answers with their run times. To override the input for a
single day, pass a file path (`cargo run -- 1 example.txt`) or `-` for standard
input (`cargo run -- 1 -`). You can place your puzzle input in `input/` manually
or download it by setting `AOC_SESSION_ID` to your Advent of Code `session`
cookie value (without the `session=` prefix) and running:

```sh
cargo run --bin download-input -- 1
```

The downloader leaves existing files alone. Git ignores the `input/` directory.

## Add a day

Add a module such as `src/day_05.rs` with a `pub(crate) struct Solution;`
that implements `crate::Day`. The implementation defines its `Input` and
`ParseError` types and provides `parse_input`, `part_one`, and `part_two`.
Keep solution-specific tests in that module. The only
change outside the module is one entry in the `register_days!` block in
`src/main.rs`, in day-number order:

```rust
5 => day_05,
```

This declares the module and registers it for both `cargo run` and
`cargo run -- 5`.

The CLI uses `FileReader` to read inputs before calling the day module. CLI
tests use an in-memory implementation of the same `InputReader` trait, so
`cargo test` does not need puzzle inputs or temporary fixture files.
