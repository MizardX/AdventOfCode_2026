use crate::solutions::DayUi;
use advent_of_code_2026::input_path;
use iced::futures::FutureExt;
use iced::widget::{button, column, text, text_input};
use iced::{Element, Task};
use std::fmt::{self, NumBuffer, Write};
use std::fs;
use std::panic::AssertUnwindSafe;
use std::path::PathBuf;
use std::str::FromStr;
use thiserror::Error;

type Input = Vec<Pattern>;
type LoadError = InputError<ColorError>;
type Answer = usize;
type RunError = String;

#[derive(Default)]
pub struct Day04 {
    pub(super) running: bool,
    pub(super) answer1: Option<Result<Answer, RunError>>,
    pub(super) answer2: Option<Result<Answer, RunError>>,
    pub(super) input_error: Option<LoadError>,
}

#[derive(Debug, Clone)]
pub enum Message {
    Run,
    InputParsed(Result<Input, LoadError>),
    PartOneFinished((Result<Answer, RunError>, Input)),
    PartTwoFinished(Result<Answer, RunError>),
}

impl DayUi for Day04 {
    const NUMBER: u8 = 4;
    type Message = Message;

    fn is_running(&self) -> bool {
        self.running
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Run if !self.running => {
                self.running = true;
                self.answer1 = None;
                self.answer2 = None;
                self.input_error = None;
                return Task::perform(
                    async {
                        let input = read_input().await?;
                        Ok(parse_input(input).await?)
                    },
                    Message::InputParsed,
                );
            }
            Message::Run => {}
            Message::InputParsed(Ok(input)) => {
                return Task::perform(
                    async move {
                        let answer = AssertUnwindSafe(part_one(&input))
                            .catch_unwind()
                            .await
                            .unwrap_or_else(|payload| {
                                let message = payload
                                    .downcast_ref::<String>()
                                    .map(String::as_str)
                                    .or_else(|| payload.downcast_ref::<&str>().copied())
                                    .unwrap_or("non-string panic payload");
                                Err(format!("Paniced: {message}"))
                            });

                        (answer, input)
                    },
                    Message::PartOneFinished,
                );
            }
            Message::InputParsed(Err(error)) => {
                self.running = false;
                self.input_error = Some(error);
            }
            Message::PartOneFinished((answer, input)) => {
                self.answer1 = Some(answer);
                return Task::perform(
                    async move {
                        AssertUnwindSafe(part_two(&input))
                            .catch_unwind()
                            .await
                            .unwrap_or_else(|payload| {
                                let message = payload
                                    .downcast_ref::<String>()
                                    .map(String::as_str)
                                    .or_else(|| payload.downcast_ref::<&str>().copied())
                                    .unwrap_or("non-string panic payload");
                                Err(format!("Panicked: {message}"))
                            })
                    },
                    Message::PartTwoFinished,
                );
            }
            Message::PartTwoFinished(answer) => {
                self.answer2 = Some(answer);
                self.running = false;
            }
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        let mut content = column![
            text(format!("Day {}", Self::NUMBER)).size(26),
            button("Run solution").on_press_maybe((!self.running).then_some(Message::Run))
        ]
        .spacing(12);

        if let Some(error) = &self.input_error {
            content = content.push(text(error.to_string()));
        } else if self.running || self.answer1.is_some() {
            if self.running {
                content = content.push(text("Running solution..."));
            }
            content = content
                .push(answer_view("Part 1", self.answer1.as_ref()))
                .push(answer_view("Part 2", self.answer2.as_ref()));
        } else {
            content = content.push(text("Press 'Run' to start"));
        }

        content.into()
    }
}

#[derive(Debug, Clone, Error)]
pub enum InputError<T> {
    #[error("Could not read {0}: {1}\nRun: cargo run --bin download-input -- {2}")]
    NotFound(PathBuf, String, u8),
    #[error("Could not read {0}: {1}")]
    IoError(PathBuf, String),
    #[error(transparent)]
    ParseError(#[from] T),
}

async fn read_input() -> Result<String, InputError<ColorError>> {
    let path = input_path(Day04::NUMBER);
    fs::read_to_string(&path).map_err(|error| {
        if error.kind() == std::io::ErrorKind::NotFound {
            LoadError::NotFound(path, error.to_string(), Day04::NUMBER)
        } else {
            LoadError::IoError(path, error.to_string())
        }
    })
}

fn answer_view<'a>(
    label: &'static str,
    answer: Option<&'a Result<Answer, RunError>>,
) -> Element<'a, Message> {
    let output: Element<_> = match answer {
        Some(Ok(answer)) => {
            let mut buf = NumBuffer::new();
            text_input("Answer", answer.format_into(&mut buf)).into()
        }
        Some(Err(error)) => text(format!("Error: {error}")).into(),
        None => text("Pending...").into(),
    };
    column![text(label).size(22), output].spacing(4).into()
}

async fn parse_input(input: String) -> Result<Input, ColorError> {
    input
        .lines()
        .map(|line| line.parse())
        .collect::<Result<Vec<_>, _>>()
}

#[derive(Debug, Clone)]
pub struct Pattern(pub Vec<Color>);

impl Pattern {
    fn shortest_instructions(&self) -> usize {
        let len = self.0.len();
        let mut pattern = Vec::with_capacity(len);
        'next_len: for chunk_len in 1..len {
            pattern.fill(Color::Unknown);
            pattern.push(Color::Unknown);
            for chunk in self.0.chunks(chunk_len) {
                for (a, &b) in pattern.iter_mut().zip(chunk) {
                    if b == Color::Unknown {
                        continue;
                    }
                    if *a == Color::Unknown {
                        *a = b;
                    } else if *a != b {
                        continue 'next_len;
                    }
                }
            }
            return chunk_len;
        }
        len
    }

    fn combine(patterns: &[Self]) -> Self {
        let len = patterns.iter().map(|p| p.0.len()).sum();
        let mut result = Vec::with_capacity(len);
        for pattern in patterns {
            result.extend_from_slice(&pattern.0);
        }
        Self(result)
    }
}

impl FromStr for Pattern {
    type Err = ColorError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(
            s.bytes()
                .map(Color::try_from)
                .collect::<Result<Vec<_>, _>>()?,
        ))
    }
}

impl fmt::Display for Pattern {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for &color in self.0.iter() {
            write!(f, "{color}")?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Color {
    Unknown,
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

#[derive(Debug, Clone, Copy, Error)]
pub enum ColorError {
    #[error("Invalid tile: {0:?}")]
    InvalidColor(char),
}

impl TryFrom<u8> for Color {
    type Error = ColorError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Ok(match value {
            b'?' => Self::Unknown,
            b'r' => Self::Red,
            b'o' => Self::Orange,
            b'y' => Self::Yellow,
            b'g' => Self::Green,
            b'b' => Self::Blue,
            b'v' => Self::Violet,
            ch => return Err(ColorError::InvalidColor(ch as char)),
        })
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unknown => f.write_char('?'),
            Self::Red => f.write_char('r'),
            Self::Orange => f.write_char('o'),
            Self::Yellow => f.write_char('y'),
            Self::Green => f.write_char('g'),
            Self::Blue => f.write_char('b'),
            Self::Violet => f.write_char('v'),
        }
    }
}

async fn part_one(input: &[Pattern]) -> Result<Answer, RunError> {
    Ok(input.iter().map(Pattern::shortest_instructions).sum())
}

async fn part_two(input: &[Pattern]) -> Result<Answer, RunError> {
    let combined = Pattern::combine(input);
    Ok(combined.shortest_instructions())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_part_1_example_1() {
        const TEST: &str = "rgbrgbrgbr";
        const EXPECTED: usize = 3;
        let parsed = parse_input(TEST.to_string()).await.unwrap();
        let line = &parsed[0];
        let actual = line.shortest_instructions();
        assert_eq!(EXPECTED, actual, "{line}");
    }

    #[tokio::test]
    async fn test_part_1_example_2() {
        const TEST: &str = "?rv";
        const EXPECTED: usize = 2;
        let parsed = parse_input(TEST.to_string()).await.unwrap();
        let line = &parsed[0];
        let actual = line.shortest_instructions();
        assert_eq!(EXPECTED, actual, "{line}");
    }

    #[tokio::test]
    async fn test_part_1_example_3() {
        const TEST: &str = "o??v???y";
        const EXPECTED: usize = 5;
        let parsed = parse_input(TEST.to_string()).await.unwrap();
        let line = &parsed[0];
        let actual = line.shortest_instructions();
        assert_eq!(EXPECTED, actual, "{line}");
    }

    #[tokio::test]
    async fn test_part_1_example_4() {
        const TEST: &str = "??bg?v??";
        const EXPECTED: usize = 4;
        let parsed = parse_input(TEST.to_string()).await.unwrap();
        let line = &parsed[0];
        let actual = line.shortest_instructions();
        assert_eq!(EXPECTED, actual, "{line}");
    }

    #[tokio::test]
    async fn test_part_1_example_5() {
        const TEST: &str = "??b?????";
        const EXPECTED: usize = 1;
        let parsed = parse_input(TEST.to_string()).await.unwrap();
        let line = &parsed[0];
        let actual = line.shortest_instructions();
        assert_eq!(EXPECTED, actual, "{line}");
    }

    #[tokio::test]
    async fn test_part_1_example_6() {
        const TEST: &str = "???";
        const EXPECTED: usize = 1;
        let parsed = parse_input(TEST.to_string()).await.unwrap();
        let line = &parsed[0];
        let actual = line.shortest_instructions();
        assert_eq!(EXPECTED, actual, "{line}");
    }
}
