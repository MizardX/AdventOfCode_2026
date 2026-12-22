use std::num::ParseIntError;
use std::str::FromStr;

use crate::Day;

pub struct Solution;

#[derive(Debug, thiserror::Error)]
pub enum ParseError {
    #[error("Syntax error")]
    SyntaxError,
    #[error(transparent)]
    InvalidNumber(#[from] ParseIntError),
}

#[derive(Debug, Clone)]
pub struct Input {
    seed: String,
    password_start: usize,
    password_length: usize,
}

impl Input {
    pub fn get_password(&self) -> String {
        let bytes = self.seed.as_bytes();
        let start = self.password_start - 1;
        let end = start + self.password_length;
        let password_bytes = (start..end)
            .map(|ix| bytes[self.resolve(ix)])
            .collect::<Vec<u8>>();
        String::from_utf8(password_bytes).unwrap()
    }

    fn resolve(&self, mut ix: usize) -> usize {
        let seed_len = self.seed.len();
        while ix >= seed_len {
            let offset = ix - seed_len;
            // Block n (length n) starts at offset n(n-1)/2 past the seed.
            // Inverse of that is (sqrt(1 + 8 * offset) + 1)/2
            let n = (1 + 8 * offset).isqrt().div_ceil(2);
            let new_ix = offset - n * (n - 1) / 2;
            // Block n is data[n-1..2n-1] reversed.
            ix = 2 * n - 2 - new_ix;
        }
        ix
    }
}

impl FromStr for Input {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut lines = s.lines();
        let seed = lines
            .next()
            .ok_or(ParseError::SyntaxError)?
            .strip_prefix("Seed: ")
            .ok_or(ParseError::SyntaxError)?
            .to_string();
        let password_start = lines
            .next()
            .ok_or(ParseError::SyntaxError)?
            .strip_prefix("Password start: ")
            .ok_or(ParseError::SyntaxError)?
            .parse()?;
        let password_length = lines
            .next()
            .ok_or(ParseError::SyntaxError)?
            .strip_prefix("Password length: ")
            .ok_or(ParseError::SyntaxError)?
            .parse()?;
        if lines.next().is_some() {
            return Err(ParseError::SyntaxError);
        }
        Ok(Self {
            seed,
            password_start,
            password_length,
        })
    }
}

impl Day for Solution {
    type Input = Input;
    type ParseError = ParseError;
    type Answer1 = String;
    type Answer2 = String;

    fn parse_input(input: String) -> Result<Self::Input, Self::ParseError> {
        input.parse()
    }

    fn part_one(input: &Self::Input) -> Result<Self::Answer1, String> {
        Ok(input.get_password())
    }

    fn part_two(input: &Self::Input) -> Result<Self::Answer2, String> {
        let mut input = input.clone();
        input.password_start += 100_000_000_000_000;
        Ok(input.get_password())
    }
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use super::*;

    const EXAMPLE: &str = "Seed: abcde\nPassword start: 60\nPassword length: 8";

    #[test]
    fn test_parse_example() {
        let parsed: Input = Solution::parse_input(EXAMPLE.to_string()).unwrap();
        assert_eq!(parsed.seed, "abcde");
        assert_eq!(parsed.password_start, 60);
        assert_eq!(parsed.password_length, 8);
    }

    #[test]
    fn test_part_one_example() {
        let parsed = Solution::parse_input(EXAMPLE.to_string()).unwrap();
        let result = Solution::part_one(&parsed).unwrap();
        assert_eq!(result, "dceacbed");
    }

    #[test]
    fn test_part_two_example() {
        let parsed = Solution::parse_input(EXAMPLE.to_string()).unwrap();
        let result = Solution::part_two(&parsed).unwrap();
        assert_eq!(result, "edebcaac");
    }

    #[test]
    #[ignore = "benchmark"]
    fn test_benchmark_1() {
        let parsed = Solution::parse_input(EXAMPLE.to_string()).unwrap();
        const WARMUP: u32 = 10_000_000;
        const REPEAT: u32 = 10_000_000;
        for _ in 0..WARMUP {
            _ = std::hint::black_box(Solution::part_one(&parsed));
        }
        let start = Instant::now();
        for _ in 0..REPEAT {
            _ = std::hint::black_box(Solution::part_one(&parsed));
        }
        let elapsed: std::time::Duration = start.elapsed() / REPEAT;
        println!("{elapsed:?}")
    }

    #[test]
    #[ignore = "benchmark"]
    fn test_benchmark_2() {
        let parsed = Solution::parse_input(EXAMPLE.to_string()).unwrap();
        const WARMUP: u32 = 10_000_000;
        const REPEAT: u32 = 10_000_000;
        for _ in 0..WARMUP {
            _ = std::hint::black_box(Solution::part_one(&parsed));
        }
        let start = Instant::now();
        for _ in 0..REPEAT {
            _ = std::hint::black_box(Solution::part_one(&parsed));
        }
        let elapsed = start.elapsed() / REPEAT;
        println!("{elapsed:?}")
    }
}
