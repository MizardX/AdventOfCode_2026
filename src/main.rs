mod day_01;

mod solutions;

#[cfg(test)]
mod day_ui_tests;

use advent_of_code_2026::YEAR;
use iced::{
    Element, Task,
    widget::{button, column, container, row, scrollable, text},
};
use solutions::{Day, all_days};

fn main() -> iced::Result {
    iced::application(App::default, App::update, App::view)
        .title(|_: &App| format!("Advent of Code {YEAR}"))
        .run()
}

#[derive(Default)]
struct App {
    day: Day,
}

#[derive(Debug, Clone)]
enum Message {
    SelectDay(u8),
    Day(solutions::Message),
}

impl App {
    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::SelectDay(day) => {
                if !self.day.is_running()
                    && day != self.day.number()
                    && let Some(day) = solutions::for_day(day)
                {
                    self.day = day;
                }
            }
            Message::Day(message) => return self.day.update(message).map(Message::Day),
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        let day = self.day.number();
        let mut days = column![text("Choose a day")].spacing(6);
        let all_days = all_days().collect::<Vec<_>>();
        for row in all_days.chunks(5) {
            let mut buttons = row![].spacing(6);
            for &number in row {
                let select = button(text(number.to_string()).center())
                    .width(48)
                    .style(if number == day {
                        button::primary
                    } else {
                        button::secondary
                    })
                    .on_press_maybe((!self.day.is_running()).then_some(Message::SelectDay(number)));
                buttons = buttons.push(select);
            }
            days = days.push(buttons);
        }
        let content = column![
            text(format!("Advent of Code {YEAR}")).size(32),
            days,
            self.day.view().map(Message::Day),
        ]
        .spacing(12);

        scrollable(container(content).padding(24)).into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_routes_messages_to_the_selected_day_ui() {
        let mut app = App::default();

        let _ = app.update(Message::Day(solutions::Message::Day01(
            day_01::Message::Run,
        )));
        assert!(app.day.is_running());

        let _ = app.update(Message::SelectDay(1));
        assert!(app.day.is_running());

        let _ = app.update(Message::Day(solutions::Message::Day01(
            day_01::Message::PartOneFinished(Ok((
                String::from("Puzzle input"),
                Ok(String::from("First answer")),
            ))),
        )));
        assert!(app.day.is_running());

        let _ = app.update(Message::Day(solutions::Message::Day01(
            day_01::Message::PartTwoFinished(Ok(String::from("Second answer"))),
        )));
        assert!(!app.day.is_running());
    }
}
