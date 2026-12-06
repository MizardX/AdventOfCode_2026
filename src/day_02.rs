use thiserror::Error;

use crate::Day;

pub(crate) struct Solution;

#[derive(Debug, Error)]
pub enum ParseError {
    #[error("Syntax error")]
    SyntaxError,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    fn value(self) -> u8 {
        match self {
            Self::Red => 0,
            Self::Orange => 1,
            Self::Yellow => 2,
            Self::Green => 3,
            Self::Blue => 4,
            Self::Violet => 5,
        }
    }

    fn dist(self, other: Self) -> u8 {
        if self == other {
            6
        } else {
            (other.value() + 6 - self.value()) % 6
        }
    }
}

impl TryFrom<u8> for Color {
    type Error = ParseError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Ok(match value {
            b'r' => Self::Red,
            b'o' => Self::Orange,
            b'y' => Self::Yellow,
            b'g' => Self::Green,
            b'b' => Self::Blue,
            b'v' => Self::Violet,
            _ => return Err(ParseError::SyntaxError),
        })
    }
}
impl Day for Solution {
    type Input = Vec<Color>;
    type ParseError = ParseError;
    type Answer1 = usize;
    type Answer2 = usize;

    fn parse_input(input: String) -> Result<Self::Input, Self::ParseError> {
        input.trim_ascii().bytes().map(Color::try_from).collect()
    }

    fn part_one(input: &Self::Input) -> Result<Self::Answer1, String> {
        let mut prev = Color::Red;
        let mut total = 0;
        for &ch in input {
            total += prev.dist(ch) as usize;
            prev = ch;
        }
        Ok(total)
    }

    fn part_two(input: &Self::Input) -> Result<Self::Answer2, String> {
        let mut counts = [0; 6];
        for &ch in input {
            let color_index = ch.value() as usize;
            counts[color_index] += 1;
        }
        let mut prev = Color::Red;
        let mut steps = 0;
        for color in [
            Color::Red,
            Color::Violet,
            Color::Blue,
            Color::Green,
            Color::Yellow,
            Color::Orange,
        ] {
            let count = counts[color.value() as usize];
            if count > 0 {
                steps += prev.dist(color) as usize + 6 * (count - 1);
                prev = color;
            }
        }
        Ok(steps) // > 5819
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_2_example_1() {
        const TEST: &str = "rybryb";
        const EXPECTED: usize = 32;
        let parsed = Solution::parse_input(TEST.to_string()).unwrap();
        let result = Solution::part_two(&parsed).unwrap();
        assert_eq!(result, EXPECTED);
    }

    #[test]
    fn test_part_2_example_2() {
        const TEST: &str = "vrvbvg";
        const EXPECTED: usize = 33;
        let parsed = Solution::parse_input(TEST.to_string()).unwrap();
        let result = Solution::part_two(&parsed).unwrap();
        assert_eq!(result, EXPECTED);
    }

    #[test]
    fn test_part_2_example_3() {
        const TEST: &str = "groovyyoyo";
        const EXPECTED: usize = 55;
        let parsed = Solution::parse_input(TEST.to_string()).unwrap();
        let result = Solution::part_two(&parsed).unwrap();
        assert_eq!(result, EXPECTED);
    }

    #[test]
    fn test_part_2_example_4() {
        const TEST: &str = "roygbvroygbvroygbv";
        const EXPECTED: usize = 103;
        let parsed = Solution::parse_input(TEST.to_string()).unwrap();
        let result = Solution::part_two(&parsed).unwrap();
        assert_eq!(result, EXPECTED);
    }
}
