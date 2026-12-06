use crate::Day;
use std::collections::hash_map::Entry;
use std::collections::HashMap;
use std::fmt;
use std::num::ParseIntError;
use std::str::FromStr;
use thiserror::Error;

pub struct Solution;

#[derive(Debug, Clone, Copy)]
pub enum Button {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Replace(u8, u8),
    Oct,
    Bksp,
}

impl Button {
    fn press(self, display: u64) -> u64 {
        match self {
            Self::Append(n) => display * 10 + n as u64,
            Self::Multiply(n) => display * n as u64,
            Self::Divide(n) => display / n as u64,
            Self::Replace(a, b) => {
                let mut res = 0;
                let mut scale = 1;
                let mut value = display;
                if value == 0 && a == 0 {
                    return b as u64;
                }
                while value != 0 {
                    let digit = value % 10;
                    if digit == a as u64 {
                        res += scale * b as u64;
                    } else {
                        res += scale * digit;
                    }
                    value /= 10;
                    scale *= 10;
                }
                res
            }
            Self::Oct => {
                let mut res = 0;
                let mut scale = 1;
                let mut value = display;
                while value != 0 {
                    let digit = value & 7;
                    res += scale * digit;
                    value >>= 3;
                    scale *= 10;
                }
                res
            }
            Self::Bksp => display / 10,
        }
    }
}

#[derive(Debug, Error)]
pub enum ParseError {
    #[error("Syntax error")]
    SyntaxError,
    #[error(transparent)]
    InvalidNumber(#[from] ParseIntError),
}

impl FromStr for Button {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.strip_circumfix('[', ']').ok_or(ParseError::SyntaxError)?;
        if let Some(s) = s.strip_prefix('*') {
            Ok(Self::Multiply(s.parse::<u8>()?))
        } else if let Some(s) = s.strip_prefix('/') {
            Ok(Self::Divide(s.parse::<u8>()?))
        } else if let Some((a, b)) = s.split_once("->") {
            Ok(Self::Replace(a.parse()?, b.parse()?))
        } else if s == "oct" {
            Ok(Self::Oct)
        } else if s == "bksp" {
            Ok(Self::Bksp)
        } else {
            Ok(Self::Append(s.parse()?))
        }
    }
}

impl fmt::Display for Button {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Append(n) => write!(f, "[{n}]"),
            Self::Multiply(n) => write!(f, "[*{n}]"),
            Self::Divide(n) => write!(f, "[/{n}]"),
            Self::Replace(a, b) => write!(f, "[{a}->{b}]"),
            Self::Oct => write!(f, "[oct]"),
            Self::Bksp => write!(f, "[bksp]"),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct ButtonSet(Vec<Button>);

impl ButtonSet {
    fn sum_of_presses(&self, max_presses: u32) -> u64 {
        let mut seen = HashMap::with_capacity(10000);
        let mut pending = vec![(0, max_presses)];
        while let Some((display, times)) = pending.pop() {
            if display > 9999 {
                continue;
            }
            match seen.entry(display) {
                Entry::Occupied(mut o) => {
                    if *o.get() >= times {
                        continue;
                    }
                    o.insert(times);
                }
                Entry::Vacant(v) => {
                    v.insert(times);
                }
            }
            if times == 0 {
                continue;
            }
            for &btn in &self.0 {
                let next_display = btn.press(display);
                if next_display > 9999 {
                    continue;
                }
                if let Some(&prev_times) = seen.get(&next_display) && prev_times < times {
                    continue;
                }
                pending.push((next_display, times - 1));
            }
        }
        seen.into_keys().sum()
    }
}

impl FromStr for ButtonSet {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(
            s.split_ascii_whitespace()
                .map(str::parse)
                .collect::<Result<_, _>>()?,
        ))
    }
}

impl fmt::Display for ButtonSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut first = true;
        for btn in &self.0 {
            if first {
                write!(f, "{btn}")?;
                first = false;
            } else {
                write!(f, " {btn}")?;
            }
        }
        Ok(())
    }
}

impl Day for Solution {
    type Input = ButtonSet;
    type ParseError = ParseError;
    type Answer1 = u64;
    type Answer2 = u64;

    fn parse_input(input: String) -> Result<Self::Input, Self::ParseError> {
        input.parse()
    }

    fn part_one(input: &Self::Input) -> Result<Self::Answer1, String> {
        Ok(input.sum_of_presses(3))
    }

    fn part_two(input: &Self::Input) -> Result<Self::Answer2, String> {
        Ok(input.sum_of_presses(9999))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_buttons() {
        let cases = [
            (0, Button::Append(3), 3),
            (3, Button::Append(3), 33),
            (0, Button::Multiply(11), 0),
            (123, Button::Multiply(11), 1353),
            (118, Button::Divide(7), 16),
            (16, Button::Divide(7), 2),
            (101, Button::Replace(1, 8), 808),
            (0, Button::Replace(0, 8), 8),
            (123, Button::Oct, 173),
            (173, Button::Oct, 255),
            (26, Button::Bksp, 2),
            (2, Button::Bksp, 0),
        ];
        for &(display, button, expected) in &cases {
            assert_eq!(
                button.press(display),
                expected,
                "{display} + {button} -> {expected}"
            );
        }
    }

    #[test]
    fn test_part_1_example_1() {
        const TEST: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        const EXPECTED: u64 = 4268;
        let parsed = Solution::parse_input(TEST.to_string()).unwrap();
        let actual = Solution::part_one(&parsed).unwrap();
        assert_eq!(EXPECTED, actual);
    }
}
