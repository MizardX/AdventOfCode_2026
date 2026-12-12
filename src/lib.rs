use std::error::Error;
use std::fmt::Display;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Instant;

mod utils;

pub const YEAR: u16 = 2026;
pub const LAST_DAY: u8 = 25;

macro_rules! register_days {
    ($($number:literal => $module:ident),+ $(,)?) => {
        $(mod $module;)+

        pub const DAYS: &[(u8, DayRunner)] = &[
            $(($number, solve_day::<$module::Solution>),)+
        ];
    };
}

register_days! {
    1 => day_01,
    2 => day_02,
    3 => day_03,
    4 => day_04,
    5 => day_05,
    6 => day_06,
    7 => day_07,
    8 => day_08,
    9 => day_09,
    10 => day_10,
    11 => day_11,
    12 => day_12,
}

pub fn parse_day(value: &str) -> Result<u8, &'static str> {
    match value.parse() {
        Ok(day @ 1..=LAST_DAY) => Ok(day),
        _ => Err("Enter a day from 1 to 25."),
    }
}

pub fn input_path(day: u8) -> PathBuf {
    PathBuf::from("input").join(format!("day_{day:02}.txt"))
}

pub trait InputReader {
    fn read(&self, path: &Path) -> std::io::Result<String>;
}

pub type DayRunner = fn(String, &Path, &mut dyn Write) -> RunResult<()>;
pub type RunResult<T> = Result<T, Box<dyn Error>>;

pub trait Day {
    type Input;
    type ParseError: Error;
    type Answer1: Display;
    type Answer2: Display;

    fn parse_input(input: String) -> Result<Self::Input, Self::ParseError>;
    fn part_one(input: &Self::Input) -> Result<Self::Answer1, String>;
    fn part_two(input: &Self::Input) -> Result<Self::Answer2, String>;
}

pub fn solve_day<D: Day>(input: String, path: &Path, out: &mut dyn Write) -> RunResult<()> {
    let parse_start = Instant::now();
    let input_result = D::parse_input(input);
    let parse_duration = parse_start.elapsed();
    let input =
        input_result.map_err(|error| format!("Could not parse {}: {error}", path.display()))?;
    writeln!(out, "Parse: {parse_duration:?}")?;
    let part1_start = Instant::now();
    let answer_result = D::part_one(&input);
    let part1_duration = part1_start.elapsed();
    let answer = answer_result.map_err(|error| format!("Part 1: {error}"))?;
    writeln!(out, "Part 1: {answer} ({part1_duration:?})")?;
    let part2_start = Instant::now();
    let answer_result = D::part_two(&input);
    let part2_duration = part2_start.elapsed();
    let answer = answer_result.map_err(|error| format!("Part 2: {error}"))?;
    writeln!(out, "Part 2: {answer} ({part2_duration:?})")?;
    Ok(())
}
