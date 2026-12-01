use crate::solutions::DayUi;
use advent_of_code_2026::input_path;
use iced::widget::{button, column, text, text_input};
use iced::{Element, Task};
use std::fs;

type Input = Vec<usize>;
type InputError = String;
type Answer = usize;
type RunError = String;

#[derive(Default)]
pub struct Day01 {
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
                    async move { (part_one(&input).await, input) },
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
                    async move { part_two(&input).await },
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

fn answer_view<'a>(
    label: &'static str,
    answer: Option<&'a Result<Answer, RunError>>,
) -> Element<'a, Message> {
    let output: Element<_> = match answer {
        Some(Ok(answer)) => text_input("Answer", &format!("{answer}")).into(),
        Some(Err(error)) => text(format!("Error: {error}")).into(),
        None => text("Pending...").into(),
    };
    column![text(label).size(22), output].spacing(4).into()
}

async fn parse_input(input: String) -> Result<Input, String> {
    input
        .lines()
        .map(|l| l.parse::<usize>())
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| input)
}

async fn part_one(input: &[usize]) -> Result<Answer, InputError> {
    let mut counts = [0; 1000];
    for &id in input {
        counts[id] += 1;
    }
    let mut ids = (0..1000).collect::<Vec<usize>>();
    let (_, _, &mut ref top3) = ids.select_nth_unstable_by_key(996, |&id| counts[id]);
    let &[gizmos, contraptions, apparatuses] = top3 else {
        unreachable!()
    };
    Ok(gizmos * contraptions * apparatuses)
}

async fn part_two(input: &[usize]) -> Result<Answer, InputError> {
    let mut counts = [0; 1000];
    for &id in input {
        counts[id] += 1;
    }
    let mut ids = (0..1000).collect::<Vec<usize>>();
    let zeros = ids.iter().filter(|&&id| counts[id] == 0).count();
    let low = ids
        .select_nth_unstable_by_key(zeros + 3, |&id| counts[id])
        .0;
    let low = if zeros == 0 {
        low
    } else {
        low.select_nth_unstable_by_key(zeros - 1, |&id| counts[id])
            .2
    };
    let &mut [thingamabobs, thingamajigs, screws] = low else {
        unreachable!()
    };
    Ok(thingamabobs * thingamajigs * screws)
}
