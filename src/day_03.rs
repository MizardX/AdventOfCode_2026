use crate::solutions::DayUi;
use advent_of_code_2026::input_path;
use iced::futures::FutureExt;
use iced::widget::{button, column, text, text_input};
use iced::{Element, Task};
use std::fmt::NumBuffer;
use std::fs;
use std::ops::{Index, IndexMut};
use std::panic::AssertUnwindSafe;
use std::path::PathBuf;
use std::str::FromStr;
use thiserror::Error;

type Input = Grid<Tile>;
type InputError = ParseError<GridError<TileError>>;
type Answer = usize;
type RunError = String;

#[derive(Default)]
pub struct Day03 {
    pub(super) running: bool,
    pub(super) answer1: Option<Result<Answer, RunError>>,
    pub(super) answer2: Option<Result<Answer, RunError>>,
    pub(super) input_error: Option<InputError>,
}

#[derive(Debug, Clone)]
pub enum Message {
    Run,
    InputParsed(Result<Input, InputError>),
    PartOneFinished((Result<Answer, RunError>, Input)),
    PartTwoFinished(Result<Answer, RunError>),
}

impl DayUi for Day03 {
    const NUMBER: u8 = 3;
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
                        parse_input(input).await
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
pub enum ParseError<T> {
    #[error("Could not read {0}: {1}\nRun: cargo run --bin download-input -- {2}")]
    NotFound(PathBuf, String, u8),
    #[error("Could not read {0}: {1}")]
    IoError(PathBuf, String),
    #[error(transparent)]
    GridError(T),
}

async fn read_input() -> Result<String, ParseError<GridError<TileError>>> {
    let path = input_path(Day03::NUMBER);
    fs::read_to_string(&path).map_err(|error| {
        if error.kind() == std::io::ErrorKind::NotFound {
            ParseError::NotFound(path, error.to_string(), Day03::NUMBER)
        } else {
            ParseError::IoError(path, error.to_string())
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

async fn parse_input(input: String) -> Result<Input, InputError> {
    input.parse().map_err(ParseError::GridError)
}

#[derive(Debug, Clone)]
pub struct Grid<T> {
    data: Vec<T>,
    cols: usize,
    rows: usize,
}

impl<T> Index<(usize, usize)> for Grid<T> {
    type Output = T;

    fn index(&self, (row, col): (usize, usize)) -> &Self::Output {
        assert!(col < self.cols);
        assert!(row < self.rows);
        &self.data[row * self.cols + col]
    }
}

impl<T> IndexMut<(usize, usize)> for Grid<T> {
    fn index_mut(&mut self, (row, col): (usize, usize)) -> &mut Self::Output {
        assert!(col < self.cols);
        assert!(row < self.rows);
        &mut self.data[row * self.cols + col]
    }
}

#[derive(Debug, Clone, Error)]
pub enum GridError<T> {
    #[error("Irregular size")]
    SizeError,
    #[error(transparent)]
    TileError(#[from] T),
}

impl<T> FromStr for Grid<T>
where
    T: TryFrom<u8>,
{
    type Err = GridError<T::Error>;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let cols = s.lines().next().unwrap().len();
        let mut rows = 0;
        let mut data = Vec::with_capacity(cols * cols); // Assume square
        for line in s.lines() {
            if line.len() != cols {
                return Err(GridError::SizeError);
            }
            rows += 1;
            for ch in line.bytes() {
                data.push(ch.try_into()?);
            }
        }
        Ok(Self { data, rows, cols })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tile {
    Empty,
    Tree,
}

#[derive(Debug, Clone, Copy, Error)]
pub enum TileError {
    #[error("Invalid tile: {0:?}")]
    InvalidTile(char),
}

impl TryFrom<u8> for Tile {
    type Error = TileError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Ok(match value {
            b'.' => Tile::Empty,
            b'#' => Tile::Tree,
            ch => return Err(TileError::InvalidTile(ch as char)),
        })
    }
}

async fn part_one(input: &Grid<Tile>) -> Result<Answer, RunError> {
    let mut count = 0;
    for start_row in 0..input.rows {
        for start_col in 0..input.cols {
            if input[(start_row, start_col)] != Tile::Tree {
                continue;
            }
            for size in 1.. {
                let end_row = start_row + size;
                let end_col = start_col + size;
                if end_row >= input.rows || end_col >= input.cols {
                    break;
                }
                if input[(end_row, start_col)] == Tile::Tree
                    && input[(start_row, end_col)] == Tile::Tree
                    && input[(end_row, end_col)] == Tile::Tree
                {
                    println!("{start_row},{start_col}..{end_row},{end_col}");
                    count += 1;
                }
            }
        }
    }
    Ok(count) // < 10886
}

async fn part_two(input: &Grid<Tile>) -> Result<Answer, RunError> {
    let mut count = 0;
    for first_row in 0..input.rows {
        for first_col in 0..input.cols {
            if input[(first_row, first_col)] != Tile::Tree {
                continue;
            }
            for second_row in first_row..input.rows {
                for second_col in first_col..input.cols {
                    if let Tile::Tree = input[(second_row, second_col)]
                        && (second_row, second_col) > (first_row, first_col)
                        && let drow = second_row.cast_signed().strict_sub_unsigned(first_row)
                        && let dcol = second_col.cast_signed().strict_sub_unsigned(first_col)
                        && let Some(third_row) = first_row.checked_add_signed(dcol)
                        && let Some(third_col) = first_col.checked_add_signed(-drow)
                        && third_row < input.rows
                        && third_col < input.cols
                        && let Tile::Tree = input[(third_row, third_col)]
                        && let Some(fourth_row) = second_row.checked_add_signed(dcol)
                        && let Some(fourth_col) = second_col.checked_add_signed(-drow)
                        && fourth_row < input.rows
                        && fourth_col < input.cols
                        && let Tile::Tree = input[(fourth_row, fourth_col)]
                        && (second_row, second_col) >= (first_row, first_col)
                        && (third_row, third_col) >= (first_row, first_col)
                        && (fourth_row, fourth_col) >= (first_row, first_col)
                    {
                        count += 1;
                    }
                }
            }
        }
    }
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST1: &str = r#"
#...#
.....
.....
.....
#...#
    "#;
    const EXPECTED1: usize = 1;

    const TEST2: &str = r#"
#.###
.##.#
##.##
.#.#.
.##.#
"#;
    const EXPECTED2: usize = 1;

    const TEST3: &str = r#"
#...#
.....
..#.#
.....
#.#.#
"#;
    const EXPECTED3: usize = 2;

    const TEST4: &str = r#"
#.#.#
.....
#.#.#
.....
#.#.#
"#;
    const EXPECTED4: usize = 5;

    const TEST5: &str = r#"
.#...
....#
.....
#....
...#.
"#;
    const EXPECTED5: usize = 1;

    const TEST6: &str = r#"
#.###
.##.#
##.##
.#.#.
.##.#
"#;
    const EXPECTED6: usize = 5;

    #[tokio::test]
    async fn test_part_1_example_1() {
        let parsed = parse_input(TEST1.trim().to_string()).await.unwrap();
        let result = part_one(&parsed).await.unwrap();
        assert_eq!(result, EXPECTED1);
    }

    #[tokio::test]
    async fn test_part_1_example_2() {
        let parsed = parse_input(TEST2.trim().to_string()).await.unwrap();
        let result = part_one(&parsed).await.unwrap();
        assert_eq!(result, EXPECTED2);
    }

    #[tokio::test]
    async fn test_part_1_example_3() {
        let parsed = parse_input(TEST3.trim().to_string()).await.unwrap();
        let result = part_one(&parsed).await.unwrap();
        assert_eq!(result, EXPECTED3);
    }

    #[tokio::test]
    async fn test_part_1_example_4() {
        let parsed = parse_input(TEST4.trim().to_string()).await.unwrap();
        let result = part_one(&parsed).await.unwrap();
        assert_eq!(result, EXPECTED4);
    }

    #[tokio::test]
    async fn test_part_2_example_5() {
        let parsed = parse_input(TEST5.trim().to_string()).await.unwrap();
        let result = part_two(&parsed).await.unwrap();
        assert_eq!(result, EXPECTED5);
    }

    #[tokio::test]
    async fn test_part_2_example_6() {
        let parsed = parse_input(TEST6.trim().to_string()).await.unwrap();
        let result = part_two(&parsed).await.unwrap();
        assert_eq!(result, EXPECTED6);
    }
}
