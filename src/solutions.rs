pub type Answer = Result<String, String>;
type Part = fn(&str) -> Answer;

const SOLUTIONS: &[(u8, [Part; 2])] = &[
    (1, [day1_part1, day1_part2])
];

pub fn all_days() -> impl Iterator<Item = u8> {
    SOLUTIONS.iter().map(|&(nr, _)| nr)
}

pub fn for_day(day: u8) -> Option<[Part; 2]> {
    SOLUTIONS
        .iter()
        .find(|(number, _)| *number == day)
        .map(|&(_, parts)| parts)
}

fn day1_part1(_input: &str) -> Result<String, String> {
    Ok(String::from("test"))
}

fn day1_part2(_input: &str) -> Result<String, String> {
    Ok(String::from("test"))
}