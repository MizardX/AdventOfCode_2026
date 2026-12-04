use crate::Day;
use std::fmt::{self, Write};
use std::str::FromStr;
use thiserror::Error;

pub(crate) struct Solution;

#[derive(Debug, Clone)]
pub struct Pattern(pub Vec<Color>);

impl Pattern {
    fn shortest_instructions(&self) -> usize {
        let len = self.0.len();
        let mut pattern = Vec::with_capacity(len);
        'next_len: for chunk_len in 1..len {
            pattern.fill(Color::Unknown);
            pattern.push(Color::Unknown);
            for chunk in self.0.chunks(chunk_len) {
                for (a, &b) in pattern.iter_mut().zip(chunk) {
                    if b == Color::Unknown {
                        continue;
                    }
                    if *a == Color::Unknown {
                        *a = b;
                    } else if *a != b {
                        continue 'next_len;
                    }
                }
            }
            return chunk_len;
        }
        len
    }

    fn combine(patterns: &[Self]) -> Self {
        let len = patterns.iter().map(|p| p.0.len()).sum();
        let mut result = Vec::with_capacity(len);
        for pattern in patterns {
            result.extend_from_slice(&pattern.0);
        }
        Self(result)
    }
}

impl FromStr for Pattern {
    type Err = ColorError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(
            s.bytes()
                .map(Color::try_from)
                .collect::<Result<Vec<_>, _>>()?,
        ))
    }
}

impl fmt::Display for Pattern {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for &color in self.0.iter() {
            write!(f, "{color}")?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Color {
    Unknown,
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

#[derive(Debug, Clone, Copy, Error)]
pub enum ColorError {
    #[error("Invalid tile: {0:?}")]
    InvalidColor(char),
}

impl TryFrom<u8> for Color {
    type Error = ColorError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Ok(match value {
            b'?' => Self::Unknown,
            b'r' => Self::Red,
            b'o' => Self::Orange,
            b'y' => Self::Yellow,
            b'g' => Self::Green,
            b'b' => Self::Blue,
            b'v' => Self::Violet,
            ch => return Err(ColorError::InvalidColor(ch as char)),
        })
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unknown => f.write_char('?'),
            Self::Red => f.write_char('r'),
            Self::Orange => f.write_char('o'),
            Self::Yellow => f.write_char('y'),
            Self::Green => f.write_char('g'),
            Self::Blue => f.write_char('b'),
            Self::Violet => f.write_char('v'),
        }
    }
}

impl Day for Solution {
    type Input = Vec<Pattern>;
    type ParseError = ColorError;

    fn parse_input(input: String) -> Result<Self::Input, Self::ParseError> {
        input.lines().map(|line| line.parse()).collect()
    }

    fn part_one(input: &Self::Input) -> Result<usize, String> {
        Ok(input.iter().map(Pattern::shortest_instructions).sum())
    }

    fn part_two(input: &Self::Input) -> Result<usize, String> {
        let combined = Pattern::combine(input);
        Ok(combined.shortest_instructions())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1_example_1() {
        const TEST: &str = "rgbrgbrgbr";
        const EXPECTED: usize = 3;
        let parsed = Solution::parse_input(TEST.to_string()).unwrap();
        let line = &parsed[0];
        let actual = line.shortest_instructions();
        assert_eq!(EXPECTED, actual, "{line}");
    }

    #[test]
    fn test_part_1_example_2() {
        const TEST: &str = "?rv";
        const EXPECTED: usize = 2;
        let parsed = Solution::parse_input(TEST.to_string()).unwrap();
        let line = &parsed[0];
        let actual = line.shortest_instructions();
        assert_eq!(EXPECTED, actual, "{line}");
    }

    #[test]
    fn test_part_1_example_3() {
        const TEST: &str = "o??v???y";
        const EXPECTED: usize = 5;
        let parsed = Solution::parse_input(TEST.to_string()).unwrap();
        let line = &parsed[0];
        let actual = line.shortest_instructions();
        assert_eq!(EXPECTED, actual, "{line}");
    }

    #[test]
    fn test_part_1_example_4() {
        const TEST: &str = "??bg?v??";
        const EXPECTED: usize = 4;
        let parsed = Solution::parse_input(TEST.to_string()).unwrap();
        let line = &parsed[0];
        let actual = line.shortest_instructions();
        assert_eq!(EXPECTED, actual, "{line}");
    }

    #[test]
    fn test_part_1_example_5() {
        const TEST: &str = "??b?????";
        const EXPECTED: usize = 1;
        let parsed = Solution::parse_input(TEST.to_string()).unwrap();
        let line = &parsed[0];
        let actual = line.shortest_instructions();
        assert_eq!(EXPECTED, actual, "{line}");
    }

    #[test]
    fn test_part_1_example_6() {
        const TEST: &str = "???";
        const EXPECTED: usize = 1;
        let parsed = Solution::parse_input(TEST.to_string()).unwrap();
        let line = &parsed[0];
        let actual = line.shortest_instructions();
        assert_eq!(EXPECTED, actual, "{line}");
    }
}
