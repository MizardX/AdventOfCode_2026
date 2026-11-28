mod solutions;

use advent_of_code_2026::{YEAR, input_path, parse_day};
use iced::{
    Element, Task, widget::{self, button, column, container, row, scrollable, text, text_input},
};
use solutions::Answer;
use std::fs;

fn main() -> iced::Result {
    iced::application(App::default, App::update, App::view)
        .title(|_: &App| format!("Advent of Code {YEAR}"))
        .run()
}

struct App {
    day: String,
    running: bool,
    result: Option<Result<[Answer; 2], String>>,
}

impl Default for App {
    fn default() -> Self {
        Self {
            day: "1".into(),
            running: false,
            result: None,
        }
    }
}

#[derive(Debug, Clone)]
enum Message {
    DayChanged(String),
    Run(u8),
    Finished(Result<[Answer; 2], String>),
}

impl App {
    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::DayChanged(day) => {
                self.day = day;
                self.result = None;
            }
            Message::Run(day) => {
                self.running = true;
                self.result = None;
                return Task::perform(async move { solve(day) }, Message::Finished);
            }
            Message::Finished(result) => {
                self.running = false;
                self.result = Some(result);
            }
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        let day = parse_day(&self.day);
        let mut day_input = text_input("Day (1-25)", &self.day).width(140);
        if !self.running {
            day_input = day_input.on_input(Message::DayChanged);
        }
        let run = button("Run solution").on_press_maybe(
            day.ok()
                .filter(|&day| !self.running && solutions::for_day(day).is_some())
                .map(Message::Run),
        );
        let mut content = column![
            text(format!("Advent of Code {YEAR}")).size(32),
            day_input,
            run
        ]
        .spacing(12);

        match &self.result {
            Some(Ok([part_one, part_two])) => {
                content = content
                    .push(answer_view("Part 1", part_one))
                    .push(answer_view("Part 2", part_two));
            }
            Some(Err(error)) => content = content.push(text(error)),
            None if self.running => content = content.push(text("Running solution...")),
            None => match day {
                Ok(day) => {
                    if solutions::for_day(day).is_none() {
                        content = content.push(text("No solution registered for this day."));
                    }
                    content = content.push(text(format!(
                        "Get the input: cargo run --bin download-input -- {day}"
                    )));
                }
                Err(error) => content = content.push(text(error)),
            },
        }

        scrollable(container(content).padding(24)).into()
    }
}

fn answer_view<'a>(label: &'static str, answer: &'a Answer) -> Element<'a, Message> {
    let output = match answer {
        Ok(answer) => text(answer),
        Err(error) => text(format!("Error: {error}")),
    };
    column![text(label).size(22), output].spacing(4).into()
}

fn solve(day: u8) -> Result<[Answer; 2], String> {
    let parts = solutions::for_day(day).ok_or("No solution registered for this day.")?;
    let path = input_path(day);
    let input = fs::read_to_string(&path).map_err(|error| {
        let mut message = format!("Could not read {}: {error}", path.display());
        if error.kind() == std::io::ErrorKind::NotFound {
            message.push_str(&format!("\nRun: cargo run --bin download-input -- {day}"));
        }
        message
    })?;
    Ok(parts.map(|part| part(&input)))
}
