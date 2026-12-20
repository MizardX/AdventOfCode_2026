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

#[derive(Debug, Clone, Copy)]
enum Instruction {
    AccPlusVal(i64, Option<Condition>),
    ValMinusAcc(i64, Option<Condition>),
}

impl Instruction {
    fn cond(self) -> Option<Condition> {
        match self {
            Self::AccPlusVal(_, cond) | Self::ValMinusAcc(_, cond) => cond,
        }
    }

    fn execute(self, acc: i64) -> i64 {
        match self {
            Instruction::AccPlusVal(value, condition) => {
                if let Some(cond) = condition
                    && !cond.evaluate(acc)
                {
                    return acc;
                }
                acc + value
            }
            Instruction::ValMinusAcc(value, condition) => {
                if let Some(cond) = condition
                    && !cond.evaluate(acc)
                {
                    return acc;
                }
                value - acc
            }
        }
    }

    fn reverse_execute(self, acc_after_range: AccRange) -> [Option<AccRange>; 2] {
        let acc_before_range = match self {
            Instruction::AccPlusVal(value, _) => {
                AccRange::new(acc_after_range.start - value, acc_after_range.end - value)
            }
            Instruction::ValMinusAcc(value, _) => {
                // Reverse range and +1 for flipped inclusive/exclusive bounds
                AccRange::new(
                    value - acc_after_range.end + 1,
                    value - acc_after_range.start + 1,
                )
            }
        };
        // Which before range would match the condition and be shifted into acc_after_range?
        // No condition, means always shifted.
        let shifted_before_range = match self.cond() {
            None => Some(acc_before_range),
            Some(cond) => match cond.evaluate_range(acc_before_range) {
                MatchingRange::Miss => None,
                MatchingRange::Prefix(s, e)
                | MatchingRange::Suffix(s, e)
                | MatchingRange::Full(s, e) => Some(AccRange::new(s, e)),
            },
        };
        // Which before range would not match the condition and already be included in acc_after_range?
        // No condition, means never not shifted.
        let unshifted_before_range = match self.cond() {
            None => None,
            Some(cond) => match cond.evaluate_range(acc_after_range) {
                MatchingRange::Miss => Some(acc_after_range),
                MatchingRange::Prefix(_, e) => Some(AccRange::new(e, acc_after_range.end)),
                MatchingRange::Suffix(s, _) => Some(AccRange::new(acc_after_range.start, s)),
                MatchingRange::Full(..) => None,
            },
        };
        // Do they overlap?
        match (shifted_before_range, unshifted_before_range) {
            (None, None) => [None; 2],
            (Some(a), None) | (None, Some(a)) => [Some(a), None],
            (Some(a), Some(b)) => {
                if a.start > b.end || b.start > a.end {
                    [Some(a), Some(b)]
                } else {
                    let combined = AccRange::new(a.start.min(b.start), a.end.max(b.end));
                    [Some(combined), None]
                }
            }
        }
    }
}

impl FromStr for Instruction {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let rest = s.strip_prefix("acc = ").ok_or(ParseError::SyntaxError)?;
        let (expr, condition) = if let Some((expr, rest)) = rest.split_once(" if ") {
            (expr, Some(rest.parse()?))
        } else {
            (rest, None)
        };
        if let Some(right) = expr.strip_prefix("acc + ") {
            Ok(Instruction::AccPlusVal(right.parse()?, condition))
        } else if let Some(left) = expr.strip_suffix(" - acc") {
            Ok(Instruction::ValMinusAcc(left.parse()?, condition))
        } else {
            Err(ParseError::SyntaxError)
        }
    }
}

impl std::fmt::Display for Instruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Instruction::AccPlusVal(value, condition) => {
                if let Some(cond) = condition {
                    write!(f, "acc = acc + {value} if {cond}")
                } else {
                    write!(f, "acc = acc + {value}")
                }
            }
            Instruction::ValMinusAcc(value, condition) => {
                if let Some(cond) = condition {
                    write!(f, "acc = {value} - acc if {cond}")
                } else {
                    write!(f, "acc = {value} - acc")
                }
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct AccRange {
    start: i64,
    end: i64,
}

impl AccRange {
    const fn new(start: i64, end: i64) -> Self {
        Self { start, end }
    }

    const fn count(self) -> i64 {
        self.end - self.start
    }
}

#[derive(Debug, Clone, Copy)]
enum Condition {
    LessThan(i64),
    GreaterThan(i64),
}

impl Condition {
    fn evaluate(self, acc: i64) -> bool {
        match self {
            Condition::LessThan(value) => acc < value,
            Condition::GreaterThan(value) => acc > value,
        }
    }

    fn evaluate_range(self, acc: AccRange) -> MatchingRange {
        match self {
            Self::LessThan(val) => {
                if acc.end <= val {
                    MatchingRange::Full(acc.start, acc.end)
                } else if acc.start < val {
                    MatchingRange::Prefix(acc.start, val)
                } else {
                    MatchingRange::Miss
                }
            }
            Self::GreaterThan(val) => {
                if acc.start > val {
                    MatchingRange::Full(acc.start, acc.end)
                } else if acc.end > val + 1 {
                    MatchingRange::Suffix(val + 1, acc.end)
                } else {
                    MatchingRange::Miss
                }
            }
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum MatchingRange {
    Miss,
    Prefix(i64, i64),
    Suffix(i64, i64),
    Full(i64, i64),
}

impl FromStr for Condition {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some(rest) = s.strip_prefix("acc < ") {
            Ok(Condition::LessThan(rest.parse()?))
        } else if let Some(rest) = s.strip_prefix("acc > ") {
            Ok(Condition::GreaterThan(rest.parse()?))
        } else {
            Err(ParseError::SyntaxError)
        }
    }
}

impl std::fmt::Display for Condition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Condition::LessThan(value) => write!(f, "acc < {value}"),
            Condition::GreaterThan(value) => write!(f, "acc > {value}"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Input {
    instructions: Vec<Instruction>,
}

impl Input {
    fn execute(&self, acc: i64) -> i64 {
        let mut result = acc;
        for instruction in &self.instructions {
            result = instruction.execute(result);
        }
        result
    }

    fn reverse_execute(&self, acc: i64) -> Vec<AccRange> {
        let mut results = vec![AccRange::new(acc, acc + 1)];
        let mut new_results = Vec::new();
        for instruction in self.instructions.iter().rev() {
            for &res in &results {
                let ans = instruction.reverse_execute(res);
                new_results.extend(ans.into_iter().flatten());
            }
            new_results.sort_unstable();
            new_results.dedup_by(|curr, prev| {
                if curr.start <= prev.end {
                    prev.end = prev.end.max(curr.end);
                    true
                } else {
                    false
                }
            });
            (results, new_results) = (new_results, results);
            new_results.clear();
        }
        results
    }
}

impl FromStr for Input {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self {
            instructions: s
                .lines()
                .map(|line| line.parse::<Instruction>())
                .collect::<Result<Vec<_>, _>>()?,
        })
    }
}

impl Day for Solution {
    type Input = Input;
    type ParseError = ParseError;
    type Answer1 = i64;
    type Answer2 = i64;

    fn parse_input(input: String) -> Result<Self::Input, Self::ParseError> {
        input.parse()
    }

    fn part_one(input: &Self::Input) -> Result<Self::Answer1, String> {
        Ok(input.execute(2026))
    }

    fn part_two(input: &Self::Input) -> Result<Self::Answer2, String> {
        Ok(input
            .reverse_execute(2026)
            .into_iter()
            .map(AccRange::count)
            .sum())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "acc = acc + 48 if acc < 460\nacc = 1538 - acc\nacc = 2109 - acc if acc > 1055\nacc = acc + 513\nacc = acc + -8 if acc > 1554\nacc = 3937 - acc\nacc = 4773 - acc if acc > 2385\nacc = acc + 1 if acc > 2380\nacc = 4765 - acc if acc < 2382\nacc = acc + -1 if acc < 2384\nacc = 4769 - acc if acc < 2385\nacc = acc + -359";

    #[test]
    fn test_parse_example() {
        let parsed: Input = Solution::parse_input(EXAMPLE.to_string()).unwrap();
        assert_eq!(parsed.instructions.len(), 12);
        assert_eq!(
            parsed.instructions[0].to_string(),
            "acc = acc + 48 if acc < 460"
        );
        assert_eq!(parsed.instructions[1].to_string(), "acc = 1538 - acc");
    }

    #[test]
    fn test_part_one_example() {
        let parsed = Solution::parse_input(EXAMPLE.to_string()).unwrap();
        let result = Solution::part_one(&parsed).unwrap();
        assert_eq!(result, 3545);
    }

    #[test]
    fn test_part_two_example() {
        let parsed = Solution::parse_input(EXAMPLE.to_string()).unwrap();
        let result = Solution::part_two(&parsed).unwrap();
        assert_eq!(result, 40);
    }
}
