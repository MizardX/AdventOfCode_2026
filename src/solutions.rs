use iced::{Element, Task};

pub trait DayUi: Default {
    const NUMBER: u8;
    type Message: std::fmt::Debug + Clone + Send + 'static;

    fn is_running(&self) -> bool;
    fn update(&mut self, message: Self::Message) -> Task<Self::Message>;
    fn view(&self) -> Element<'_, Self::Message>;
}

macro_rules! register_days {
    ($($variant:ident => $day:path),+ $(,)?) => {
        pub enum Day {
            $($variant($day),)+
        }

        #[derive(Debug, Clone)]
        pub enum Message {
            $($variant(<$day as $crate::solutions::DayUi>::Message),)+
        }

        impl Default for Day {
            fn default() -> Self {
                register_days!(@default $($variant => $day),+)
            }
        }

        impl Day {
            pub fn number(&self) -> u8 {
                match self {
                    $(Self::$variant(_) => <$day as $crate::solutions::DayUi>::NUMBER,)+
                }
            }

            pub fn is_running(&self) -> bool {
                match self {
                    $(Self::$variant(day) => $crate::solutions::DayUi::is_running(day),)+
                }
            }

            pub fn update(&mut self, message: Message) -> iced::Task<Message> {
                // The inactive-message arm is unreachable with only one registered day.
                #[allow(unreachable_patterns)]
                match (self, message) {
                    $((Self::$variant(day), Message::$variant(message)) => {
                        $crate::solutions::DayUi::update(day, message).map(Message::$variant)
                    },)+
                    _ => iced::Task::none(),
                }
            }

            pub fn view(&self) -> iced::Element<'_, Message> {
                match self {
                    $(Self::$variant(day) => {
                        $crate::solutions::DayUi::view(day).map(Message::$variant)
                    },)+
                }
            }
        }

        pub fn all_days() -> impl Iterator<Item = u8> {
            [$(
                <$day as $crate::solutions::DayUi>::NUMBER,
            )+].into_iter()
        }

        pub fn for_day(day: u8) -> Option<Day> {
            match day {
                $(<$day as $crate::solutions::DayUi>::NUMBER => {
                    Some(Day::$variant(<$day>::default()))
                },)+
                _ => None,
            }
        }
    };
    (@default $first_variant:ident => $first_day:path $(, $variant:ident => $day:path)*) => {
        Self::$first_variant(<$first_day>::default())
    };
}

#[cfg(test)]
pub(crate) use register_days;

register_days! {
    Day01 => crate::day_01::Day01,
    Day02 => crate::day_02::Day02,
    Day03 => crate::day_03::Day03,
    Day04 => crate::day_04::Day04,
}
