use super::*;

fn run(args: &[&str], reader: impl InputReader) -> (RunResult<ExitCode>, String, String) {
    let mut out = Vec::new();
    let mut err = Vec::new();
    let result = Runner { reader }.run(args.iter().map(|arg| arg.to_string()), &mut out, &mut err);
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

#[test]
fn prints_both_answers_for_the_requested_day() {
    for (day, file, input, expected) in [
        ("3", "day_03.txt", "##\n##\n", "Part 1: 1\nPart 2: 1\n"),
        ("4", "day_04.txt", "rgbrgbrgbr\n", "Part 1: 3\nPart 2: 3\n"),
    ] {
        let (result, out, err) = run(&[day], MemoryReader(&[(file, input)]));
        assert_eq!(result.unwrap(), ExitCode::SUCCESS);
        assert_eq!(out, expected);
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

    let expected = concat!(
        "== Day 1 ==\nPart 1: 120\nPart 2: 6\n\n",
        "== Day 2 ==\nPart 1: 6\nPart 2: 6\n\n",
        "== Day 3 ==\nPart 1: 1\nPart 2: 1\n\n",
        "== Day 4 ==\nPart 1: 3\nPart 2: 3\n\n",
    );
    assert!(out.starts_with(expected), "{out}");
    let status = result.unwrap();
    if out == expected {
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
    assert!(out.starts_with(concat!(
        "== Day 1 ==\n\n== Day 2 ==\n\n== Day 3 ==\n\n",
        "== Day 4 ==\nPart 1: 3\nPart 2: 3\n\n",
    )));
    for day in 1..=3 {
        assert!(err.contains(&format!("Day {day}: Could not read")), "{err}");
    }
}

#[test]
fn rejects_invalid_arguments() {
    for (args, expected) in [
        (
            &["1", "2"][..],
            "Usage: advent-of-code-2026 [day]\nOmit day to run all registered days.",
        ),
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
