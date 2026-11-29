#![cfg(test)]

use crate::day_01::{Day01, Message};
use crate::solutions::DayUi;

#[test]
fn first_part_result_is_available_while_second_part_runs() {
    for (first, second) in [
        (
            Ok(String::from("First answer")),
            Err(String::from("Second part is not ready")),
        ),
        (
            Err(String::from("First part is not ready")),
            Ok(String::from("Second answer")),
        ),
    ] {
        let mut day = Day01 {
            running: false,
            answer1: Some(Ok(String::from("Old first answer"))),
            answer2: Some(Ok(String::from("Old second answer"))),
            input_error: Some(String::from("Previous input error")),
        };

        let _ = day.update(Message::Run);
        assert!(day.is_running());
        assert_eq!(day.answer1, None);
        assert_eq!(day.answer2, None);
        assert_eq!(day.input_error, None);

        let next = day.update(Message::PartOneFinished((
            first.clone(),
            String::from("Puzzle input"),
        )));

        assert!(day.is_running());
        assert_eq!(day.answer1, Some(first.clone()));
        assert_eq!(day.answer2, None);
        assert_eq!(next.units(), 1);

        let _ = day.update(Message::PartTwoFinished(second.clone()));

        assert!(!day.is_running());
        assert_eq!(day.answer1, Some(first));
        assert_eq!(day.answer2, Some(second));
    }
}

#[test]
fn input_error_finishes_the_day_ui() {
    let mut day = Day01::default();
    let _ = day.update(Message::Run);
    let error = String::from("Could not read input/day_01.txt");

    let next = day.update(Message::InputParsed(Err(error.clone())));

    assert!(!day.is_running());
    assert_eq!(day.input_error, Some(error));
    assert_eq!(day.answer1, None);
    assert_eq!(day.answer2, None);
    assert_eq!(next.units(), 0);
}

mod registration {
    use crate::solutions::{DayUi, register_days};
    use iced::{
        Element, Task,
        widget::{button, text},
    };
    use std::cell::Cell;

    #[derive(Default)]
    pub struct FirstDay {
        running: bool,
        viewed: Cell<bool>,
    }

    impl DayUi for FirstDay {
        const NUMBER: u8 = 3;
        type Message = bool;

        fn is_running(&self) -> bool {
            self.running
        }

        fn update(&mut self, running: bool) -> Task<bool> {
            self.running = running;
            Task::done(false)
        }

        fn view(&self) -> Element<'_, bool> {
            self.viewed.set(true);
            text("First day").into()
        }
    }

    #[derive(Default)]
    pub struct SecondDay {
        value: u8,
        viewed: Cell<bool>,
    }

    #[derive(Debug, Clone)]
    pub struct SetValue(u8);

    impl DayUi for SecondDay {
        const NUMBER: u8 = 7;
        type Message = SetValue;

        fn is_running(&self) -> bool {
            self.value != 0
        }

        fn update(&mut self, message: SetValue) -> Task<SetValue> {
            self.value = message.0;
            Task::done(SetValue(0))
        }

        fn view(&self) -> Element<'_, SetValue> {
            self.viewed.set(true);
            button("Second day").on_press(SetValue(1)).into()
        }
    }

    register_days! {
        First => FirstDay,
        Second => SecondDay,
    }

    #[test]
    fn registrations_create_and_render_the_matching_day() {
        assert_eq!(all_days().collect::<Vec<_>>(), [3, 7]);
        assert!(matches!(Day::default(), Day::First(_)));

        for number in [3, 7] {
            let day = for_day(number).expect("Registered day should exist");
            assert_eq!(day.number(), number);
            assert!(!day.is_running());
            let _ = day.view();

            match (number, day) {
                (3, Day::First(day)) => assert!(day.viewed.get()),
                (7, Day::Second(day)) => assert!(day.viewed.get()),
                _ => panic!("Registry created the wrong day"),
            }
        }

        assert!(for_day(1).is_none());
    }

    #[test]
    fn registrations_route_distinct_messages_and_ignore_inactive_days() {
        let mut first = for_day(3).expect("First day should exist");
        let next = first.update(Message::First(true));
        assert!(first.is_running());
        assert_eq!(next.units(), 1);

        let next = first.update(Message::Second(SetValue(42)));
        assert!(first.is_running());
        assert_eq!(next.units(), 0);

        let mut second = for_day(7).expect("Second day should exist");
        let next = second.update(Message::Second(SetValue(42)));
        assert!(second.is_running());
        assert_eq!(next.units(), 1);

        let next = second.update(Message::First(false));
        assert_eq!(next.units(), 0);
        match second {
            Day::Second(day) => assert_eq!(day.value, 42),
            _ => panic!("Registry changed the selected day"),
        }
    }
}
