use crate::solutions::DayUi;
use advent_of_code_2026::input_path;
use iced::futures::FutureExt;
use iced::widget::{button, column, text, text_input};
use iced::{Element, Task};
use std::fmt::NumBuffer;
use std::fs;
use std::panic::AssertUnwindSafe;

type Input = Vec<u8>;
type InputError = String;
type Answer = usize;
type RunError = String;

#[derive(Default)]
pub struct Day02 {
    pub(super) running: bool,
    pub(super) answer1: Option<Result<Answer, RunError>>,
    pub(super) answer2: Option<Result<Answer, RunError>>,
    pub(super) input_error: Option<String>,
}

#[derive(Debug, Clone)]
pub enum Message {
    Run,
    InputParsed(Result<Input, InputError>),
    PartOneFinished((Result<Answer, InputError>, Input)),
    PartTwoFinished(Result<Answer, InputError>),
}

impl DayUi for Day02 {
    const NUMBER: u8 = 2;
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
                        let input = read_input().await.map_err(|_| {
                            "Get the input: cargo run --bin download-input -- {}".to_string()
                        })?;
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
                                Err(format!("Panicked: {message}"))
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
            content = content.push(text(error));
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

async fn read_input() -> Result<String, String> {
    let path = input_path(Day02::NUMBER);
    fs::read_to_string(&path).map_err(|error| {
        let mut message = format!("Could not read {}: {error}", path.display());
        if error.kind() == std::io::ErrorKind::NotFound {
            message.push_str(&format!(
                "\nRun: cargo run --bin download-input -- {}",
                Day02::NUMBER,
            ));
        }
        message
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

async fn parse_input(input: String) -> Result<Input, String> {
    Ok(input.into_bytes())
}

const COLORS: [u8; 6] = *b"roygbv";
const COLOR_LOOKUP: [usize; 26] = {
    let mut lookup = [usize::MAX; 26];
    let mut i = 0;
    while i < COLORS.len() {
        lookup[(COLORS[i] - b'a') as usize] = i;
        i += 1;
    }
    lookup
};
const DIST: [usize; 36] = {
    let mut dist = [0; 36];
    let mut i = 0;
    while i < 6 {
        let mut j = 0;
        while j < 6 {
            dist[i * 6 + j] = (j + 11 - i) % 6 + 1;
            j += 1;
        }
        i += 1;
    }
    dist
};

async fn part_one(input: &[u8]) -> Result<Answer, InputError> {
    let mut prev = b'r';
    let mut total = 0;
    for &ch in input {
        if !ch.is_ascii_lowercase() {
            continue;
        }
        let from = COLOR_LOOKUP[(prev - b'a') as usize];
        let to = COLOR_LOOKUP[(ch - b'a') as usize];
        total += DIST[from * 6 + to];
        prev = ch;
    }
    Ok(total)
}

async fn part_two(input: &[u8]) -> Result<Answer, InputError> {
    let mut counts = [0; 6];
    for &ch in input {
        if !ch.is_ascii_lowercase() {
            continue;
        }
        let color_index = COLOR_LOOKUP[(ch - b'a') as usize];
        counts[color_index] += 1;
    }
    let mut prev = 0;
    let mut steps = 0;
    for i in [0, 5, 4, 3, 2, 1] {
        let count = counts[i];
        if count > 0 {
            steps += DIST[prev * 6 + i] + 6 * (count - 1);
            prev = i;
        }
    }
    Ok(steps) // > 5819
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST1: &str = "rybryb";
    const EXPECTED1: usize = 32;

    const TEST2: &str = "vrvbvg";
    const EXPECTED2: usize = 33;

    const TEST3: &str = "groovyyoyo";
    const EXPECTED3: usize = 55;

    const TEST4: &str = "roygbvroygbvroygbv";
    const EXPECTED4: usize = 103;

    #[tokio::test]
    async fn test_part_2_example_1() {
        let parsed = parse_input(TEST1.to_string()).await.unwrap();
        let result = part_two(&parsed).await.unwrap();
        assert_eq!(result, EXPECTED1);
    }

    #[tokio::test]
    async fn test_part_2_example_2() {
        let parsed = parse_input(TEST2.to_string()).await.unwrap();
        let result = part_two(&parsed).await.unwrap();
        assert_eq!(result, EXPECTED2);
    }

    #[tokio::test]
    async fn test_part_2_example_3() {
        let parsed = parse_input(TEST3.to_string()).await.unwrap();
        let result = part_two(&parsed).await.unwrap();
        assert_eq!(result, EXPECTED3);
    }

    #[tokio::test]
    async fn test_part_2_example_4() {
        let parsed = parse_input(TEST4.to_string()).await.unwrap();
        let result = part_two(&parsed).await.unwrap();
        assert_eq!(result, EXPECTED4);
    }
}
