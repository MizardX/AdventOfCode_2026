use aoc2026_core::{DAYS, DayRunner, InputReader, RunResult, input_path, parse_day};
use std::io::{self, ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::{env, fs};

const USAGE: &str = "Usage: advent-of-code-2026 [day [input-file]]\nOmit day to run all registered days. Use - to read from stdin.";

struct FileReader;

impl InputReader for FileReader {
    fn read(&self, path: &Path) -> io::Result<String> {
        if path == "-" {
            let mut buf = String::new();
            std::io::stdin().read_to_string(&mut buf)?;
            Ok(buf)
        } else {
            fs::read_to_string(path)
        }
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
        let (day, filename) = match (args.next(), args.next(), args.next()) {
            (Some(arg), None, None) if arg == "--help" || arg == "-h" => {
                writeln!(out, "{USAGE}")?;
                return Ok(ExitCode::SUCCESS);
            }
            (None, None, None) => return self.run_all(out, err),
            (Some(arg), filename, None) => (parse_day(&arg)?, filename),
            _ => return Err(USAGE.into()),
        };

        let &(_, solve) = DAYS
            .iter()
            .find(|&&(number, _)| number == day)
            .ok_or_else(|| format!("No solution registered for day {day}."))?;
        self.run_day(day, solve, filename, out)?;
        Ok(ExitCode::SUCCESS)
    }

    fn run_all(&self, out: &mut impl Write, err: &mut impl Write) -> RunResult<ExitCode> {
        let mut status = ExitCode::SUCCESS;
        for &(day, solve) in DAYS {
            writeln!(out, "== Day {day} ==")?;
            if let Err(error) = self.run_day(day, solve, None, out) {
                writeln!(err, "Day {day}: {error}")?;
                status = ExitCode::FAILURE;
            }
            writeln!(out)?;
        }
        Ok(status)
    }

    fn run_day(
        &self,
        day: u8,
        solve: DayRunner,
        input_file: Option<String>,
        out: &mut impl Write,
    ) -> RunResult<()> {
        let has_input = input_file.is_some();
        let path = input_file.map_or_else(|| input_path(day), PathBuf::from);
        let input = self.reader.read(&path).map_err(|error| {
            let mut message = format!("Could not read {}: {error}", path.display());
            if error.kind() == ErrorKind::NotFound && !has_input {
                message.push_str(&format!("\nRun: cargo run --bin download-input -- {day}"));
            }
            message
        })?;
        solve(input, &path, out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(args: &[&str], reader: impl InputReader) -> (RunResult<ExitCode>, String, String) {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let result =
            Runner { reader }.run(args.iter().map(|arg| arg.to_string()), &mut out, &mut err);
        (
            result,
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
        )
    }

    struct MemoryReader<'a>(&'a [(&'a str, &'a str)]);

    impl InputReader for MemoryReader<'_> {
        fn read(&self, path: &Path) -> io::Result<String> {
            self.0
                .iter()
                .find(|&&(file, _)| path == Path::new("input").join(file))
                .map(|&(_, input)| input.to_owned())
                .ok_or_else(|| ErrorKind::NotFound.into())
        }
    }

    struct UnexpectedRead;

    impl InputReader for UnexpectedRead {
        fn read(&self, _: &Path) -> io::Result<String> {
            panic!("Invalid arguments must not read input");
        }
    }

    fn assert_timed_line(line: Option<&str>, prefix: &str, suffix: &str) {
        let duration = line.and_then(|line| line.strip_circumfix(prefix, suffix));
        assert!(
            duration.is_some_and(|duration| !duration.is_empty()),
            "Expected {prefix}<duration>{suffix}, got {line:?}"
        );
    }

    fn assert_answers(lines: &mut std::str::Lines<'_>, part_one: &str, part_two: &str) {
        assert_timed_line(lines.next(), "Parse: ", "");
        assert_timed_line(lines.next(), &format!("Part 1: {part_one} ("), ")");
        assert_timed_line(lines.next(), &format!("Part 2: {part_two} ("), ")");
    }

    #[test]
    fn prints_both_answers_for_the_requested_day() {
        for (day, file, input, part_one, part_two) in [
            ("3", "day_03.txt", "##\n##\n", "1", "1"),
            ("4", "day_04.txt", "rgbrgbrgbr\n", "3", "3"),
        ] {
            let (result, out, err) = run(&[day], MemoryReader(&[(file, input)]));
            assert_eq!(result.unwrap(), ExitCode::SUCCESS);
            let mut lines = out.lines();
            assert_answers(&mut lines, part_one, part_two);
            assert_eq!(lines.next(), None);
            assert!(err.is_empty());
        }
    }

    #[test]
    fn runs_all_registered_days_in_order_without_an_argument() {
        let (result, out, err) = run(
            &[],
            MemoryReader(&[
                (
                    "day_01.txt",
                    concat!(
                        "1\n",
                        "2\n2\n",
                        "3\n3\n3\n",
                        "4\n4\n4\n4\n",
                        "5\n5\n5\n5\n5\n",
                        "6\n6\n6\n6\n6\n"
                    ),
                ),
                ("day_02.txt", "r\n"),
                ("day_03.txt", "##\n##\n"),
                ("day_04.txt", "rgbrgbrgbr\n"),
            ]),
        );

        let mut lines = out.lines();
        for (day, part_one, part_two) in
            [(1, "120", "6"), (2, "6", "6"), (3, "1", "1"), (4, "3", "3")]
        {
            assert_eq!(lines.next(), Some(format!("== Day {day} ==").as_str()));
            assert_answers(&mut lines, part_one, part_two);
            assert_eq!(lines.next(), Some(""));
        }
        let remaining_days = &DAYS[4..];
        for &(day, _) in remaining_days {
            assert_eq!(lines.next(), Some(format!("== Day {day} ==").as_str()));
            assert_eq!(lines.next(), Some(""));
            assert!(err.contains(&format!("Day {day}: Could not read")), "{err}");
        }
        assert_eq!(lines.next(), None);
        let status = result.unwrap();
        if remaining_days.is_empty() {
            assert_eq!(status, ExitCode::SUCCESS);
            assert!(err.is_empty());
        } else {
            assert_eq!(status, ExitCode::FAILURE);
        }
    }

    #[test]
    fn runs_later_days_when_earlier_input_is_missing() {
        let (result, out, err) = run(&[], MemoryReader(&[("day_04.txt", "rgbrgbrgbr\n")]));
        assert_eq!(result.unwrap(), ExitCode::FAILURE);
        let mut lines = out.lines();
        for day in 1..=3 {
            assert_eq!(lines.next(), Some(format!("== Day {day} ==").as_str()));
            assert_eq!(lines.next(), Some(""));
            assert!(err.contains(&format!("Day {day}: Could not read")), "{err}");
        }
        assert_eq!(lines.next(), Some("== Day 4 =="));
        assert_answers(&mut lines, "3", "3");
        assert_eq!(lines.next(), Some(""));
    }

    #[test]
    fn rejects_invalid_arguments() {
        for (args, expected) in [
            (&["1", "input.txt", "extra"][..], USAGE),
            (&["26"][..], "Enter a day from 1 to 25."),
        ] {
            let (result, out, err) = run(args, UnexpectedRead);
            assert_eq!(result.unwrap_err().to_string(), expected);
            assert!(out.is_empty());
            assert!(err.is_empty());
        }
    }

    #[test]
    fn missing_input_suggests_the_downloader_for_that_day() {
        let (result, out, _) = run(&["4"], MemoryReader(&[]));
        assert!(out.is_empty());
        let error = result.unwrap_err().to_string();
        assert!(
            error.starts_with(&format!("Could not read {}:", input_path(4).display())),
            "{error}"
        );
        assert!(
            error.ends_with("\nRun: cargo run --bin download-input -- 4"),
            "{error}"
        );
    }
}
