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
manually. In the app, click a registered day to open its UI. Day 1 has a
**Run solution** button that runs the parts in order and displays each answer
or error as soon as that part finishes. Part 1 stays visible while Part 2 runs.

## Add a day

Copy `src/day_01.rs` to `src/day_02.rs`, rename `Day01` to `Day02`, and change
`NUMBER` in its `DayUi` implementation to `2`. Each day owns its state and
`Message` enum and implements this trait from `src/solutions.rs`:

```rust
trait DayUi: Default {
    const NUMBER: u8;
    type Message: std::fmt::Debug + Clone + Send + 'static;

    fn is_running(&self) -> bool;
    fn update(&mut self, message: Self::Message) -> iced::Task<Self::Message>;
    fn view(&self) -> iced::Element<'_, Self::Message>;
}
```

Build the day's controls and output in `view`. Answers, visualizations, and
input handling belong to the day module.

Keep solution-specific tests in the day module. UI lifecycle tests live in
`src/day_ui_tests.rs` and are registered once in `src/main.rs`, so copying a
day module does not copy or register the UI tests.

Declare `mod day_02;` in `src/main.rs` and add one entry to the
`register_days!` invocation in `src/solutions.rs`:

```rust
register_days! {
    Day01 => crate::day_01::Day01,
    Day02 => crate::day_02::Day02,
}
```

The macro generates the day and message enums, registry, and dispatch methods.
The first entry is the initially selected day. Messages for inactive days
are ignored.

The shared app handles navigation and forwards messages to the selected day.
Navigation is disabled while that day reports `is_running()`.
