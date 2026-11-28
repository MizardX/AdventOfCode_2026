use crate::solutions::DayUi;
use advent_of_code_2026::input_path;
use iced::{
    Element, Task,
    widget::{button, column, text},
};
use std::fs;

type Answer = Result<String, String>;

#[derive(Default)]
pub struct Day01 {
    pub(super) running: bool,
    pub(super) answers: [Option<Answer>; 2],
    pub(super) input_error: Option<String>,
}

#[derive(Debug, Clone)]
pub enum Message {
    Run,
    PartOneFinished(Result<(String, Answer), String>),
    PartTwoFinished(Answer),
}

impl DayUi for Day01 {
    const NUMBER: u8 = 1;
    type Message = Message;

    fn is_running(&self) -> bool {
        self.running
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Run if !self.running => {
                self.running = true;
                self.answers = [None, None];
                self.input_error = None;
                return Task::perform(
                    async {
                        let input = read_input()?;
                        let answer = part_one(&input);
                        Ok((input, answer))
                    },
                    Message::PartOneFinished,
                );
            }
            Message::Run => {}
            Message::PartOneFinished(Ok((input, answer))) => {
                self.answers[0] = Some(answer);
                return Task::perform(async move { part_two(&input) }, Message::PartTwoFinished);
            }
            Message::PartOneFinished(Err(error)) => {
                self.running = false;
                self.input_error = Some(error);
            }
            Message::PartTwoFinished(answer) => {
                self.answers[1] = Some(answer);
                self.running = false;
            }
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        let run = button("Run solution").on_press_maybe((!self.running).then_some(Message::Run));
        let mut content = column![text(format!("Day {}", Self::NUMBER)).size(26), run].spacing(12);

        if let Some(error) = &self.input_error {
            content = content.push(text(error));
        } else if self.running || self.answers.iter().any(Option::is_some) {
            if self.running {
                content = content.push(text("Running solution..."));
            }
            content = content
                .push(answer_view("Part 1", self.answers[0].as_ref()))
                .push(answer_view("Part 2", self.answers[1].as_ref()));
        } else {
            content = content.push(text(format!(
                "Get the input: cargo run --bin download-input -- {}",
                Self::NUMBER,
            )));
        }

        content.into()
    }
}

fn answer_view<'a>(label: &'static str, answer: Option<&'a Answer>) -> Element<'a, Message> {
    let output = match answer {
        Some(Ok(answer)) => text(answer),
        Some(Err(error)) => text(format!("Error: {error}")),
        None => text("Pending..."),
    };
    column![text(label).size(22), output].spacing(4).into()
}

fn read_input() -> Result<String, String> {
    let path = input_path(Day01::NUMBER);
    fs::read_to_string(&path).map_err(|error| {
        let mut message = format!("Could not read {}: {error}", path.display());
        if error.kind() == std::io::ErrorKind::NotFound {
            message.push_str(&format!(
                "\nRun: cargo run --bin download-input -- {}",
                Day01::NUMBER,
            ));
        }
        message
    })
}

fn part_one(_input: &str) -> Answer {
    Ok(String::from("test"))
}

fn part_two(_input: &str) -> Answer {
    Ok(String::from("test"))
}
