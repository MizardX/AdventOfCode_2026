use std::path::PathBuf;

pub const YEAR: u16 = 2026;

pub fn parse_day(value: &str) -> Result<u8, &'static str> {
    match value.parse() {
        Ok(day @ 1..=25) => Ok(day),
        _ => Err("Enter a day from 1 to 25."),
    }
}

pub fn input_path(day: u8) -> PathBuf {
    PathBuf::from("input").join(format!("day_{day:02}.txt"))
}
