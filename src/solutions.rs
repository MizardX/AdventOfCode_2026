pub type Answer = Result<String, String>;
type Part = fn(&str) -> Answer;

const SOLUTIONS: &[(u8, [Part; 2])] = &[];

pub fn for_day(day: u8) -> Option<[Part; 2]> {
    SOLUTIONS
        .iter()
        .find(|(number, _)| *number == day)
        .map(|&(_, parts)| parts)
}
