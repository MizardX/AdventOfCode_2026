use advent_of_code_2026::{input_path, parse_day};
use std::{
    env,
    error::Error,
    fmt::Display,
    fs,
    io::{self, ErrorKind, Write},
    path::Path,
    process::ExitCode,
};

#[cfg(test)]
mod cli_tests;

const USAGE: &str = "Usage: advent-of-code-2026 [day]\nOmit day to run all registered days.";

type RunResult<T> = Result<T, Box<dyn Error>>;
type DayRunner = fn(String, &Path, &mut dyn Write) -> RunResult<()>;
trait InputReader {
    fn read(&self, path: &Path) -> io::Result<String>;
}

struct FileReader;

impl InputReader for FileReader {
    fn read(&self, path: &Path) -> io::Result<String> {
        fs::read_to_string(path)
    }
}

struct Runner<Reader = FileReader> {
    reader: Reader,
}

impl Default for Runner {
    fn default() -> Self {
        Self { reader: FileReader }
    }
}

pub(crate) trait Day {
    type Input;
    type ParseError: Display;

    fn parse_input(input: String) -> Result<Self::Input, Self::ParseError>;
    fn part_one(input: &Self::Input) -> Result<usize, String>;
    fn part_two(input: &Self::Input) -> Result<usize, String>;
}

macro_rules! register_days {
    ($($number:literal => $module:ident),+ $(,)?) => {
        $(mod $module;)+

        const DAYS: &[(u8, DayRunner)] = &[
            $(($number, solve_day::<$module::Solution>),)+
        ];
    };
}

register_days! {
    1 => day_01,
    2 => day_02,
    3 => day_03,
    4 => day_04,
}

fn main() -> ExitCode {
    match Runner::default().run(env::args().skip(1), &mut io::stdout(), &mut io::stderr()) {
        Ok(status) => status,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

impl<Reader: InputReader> Runner<Reader> {
    fn run(
        &self,
        mut args: impl Iterator<Item = String>,
        out: &mut impl Write,
        err: &mut impl Write,
    ) -> RunResult<ExitCode> {
        let day = match (args.next(), args.next()) {
            (Some(arg), None) if arg == "--help" || arg == "-h" => {
                writeln!(out, "{USAGE}")?;
                return Ok(ExitCode::SUCCESS);
            }
            (None, None) => return self.run_all(out, err),
            (Some(arg), None) => parse_day(&arg)?,
            _ => return Err(USAGE.into()),
        };

        let &(_, solve) = DAYS
            .iter()
            .find(|&&(number, _)| number == day)
            .ok_or_else(|| format!("No solution registered for day {day}."))?;
        self.run_day(day, solve, out)?;
        Ok(ExitCode::SUCCESS)
    }

    fn run_all(&self, out: &mut impl Write, err: &mut impl Write) -> RunResult<ExitCode> {
        let mut status = ExitCode::SUCCESS;
        for &(day, solve) in DAYS {
            writeln!(out, "== Day {day} ==")?;
            if let Err(error) = self.run_day(day, solve, out) {
                writeln!(err, "Day {day}: {error}")?;
                status = ExitCode::FAILURE;
            }
            writeln!(out)?;
        }
        Ok(status)
    }

    fn run_day(&self, day: u8, solve: DayRunner, out: &mut impl Write) -> RunResult<()> {
        let path = input_path(day);
        let input = self.reader.read(&path).map_err(|error| {
            let mut message = format!("Could not read {}: {error}", path.display());
            if error.kind() == ErrorKind::NotFound {
                message.push_str(&format!("\nRun: cargo run --bin download-input -- {day}"));
            }
            message
        })?;
        solve(input, &path, out)
    }
}

fn solve_day<D: Day>(input: String, path: &Path, out: &mut dyn Write) -> RunResult<()> {
    let input = D::parse_input(input)
        .map_err(|error| format!("Could not parse {}: {error}", path.display()))?;
    let answer = D::part_one(&input).map_err(|error| format!("Part 1: {error}"))?;
    writeln!(out, "Part 1: {answer}")?;
    let answer = D::part_two(&input).map_err(|error| format!("Part 2: {error}"))?;
    writeln!(out, "Part 2: {answer}")?;
    Ok(())
}
