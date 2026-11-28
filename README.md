# AdventOfCode_2026

An Iced desktop runner for Rust solutions to [Advent of Code 2026](https://adventofcode.com/2026).

## Run a solution

From the repository root, set `AOC_SESSION_ID` in your environment to the value
of your Advent of Code `session` cookie, without the `session=` prefix. Then run:

```sh
cargo run --bin download-input -- 1
cargo run
```

The downloader saves Day 1 to `input/day_01.txt` and leaves existing files
alone. Git ignores the `input/` directory. You can also put your input there
manually. In the app, enter a day and click **Run solution** to see both answers.

## Add a day

Create `src/day_01.rs` with two functions named `part_one` and `part_two`. Each
takes `&str` and returns `Result<String, String>`. Declare `mod day_01;` in
`src/main.rs`, then add `(1, [crate::day_01::part_one, crate::day_01::part_two])`
to `SOLUTIONS` in `src/solutions.rs`. Mark a part `pub(crate)` so the registry
can call it. If only one part is ready, return a descriptive `Err` from the
other. The app displays each result independently.
