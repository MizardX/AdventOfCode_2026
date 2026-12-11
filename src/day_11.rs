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
    Add(i64, Option<Condition>),
    Sub(i64, Option<Condition>),
}

impl Instruction {
    fn execute(self, acc: i64) -> i64 {
        match self {
            Instruction::Add(value, condition) => {
                if let Some(cond) = condition
                    && !cond.evaluate(acc)
                {
                    return acc;
                }
                acc + value
            }
            Instruction::Sub(value, condition) => {
                if let Some(cond) = condition
                    && !cond.evaluate(acc)
                {
                    return acc;
                }
                value - acc
            }
        }
    }

    fn reverse_execute(self, acc_after: i64) -> [Option<i64>; 2] {
        match self {
            Instruction::Add(value, cond) => {
                if let Some(cond) = cond {
                    let acc_before = acc_after - value;
                    [
                        cond.evaluate(acc_before).then_some(acc_before),
                        (!cond.evaluate(acc_after)).then_some(acc_after),
                    ]
                } else {
                    [Some(acc_after - value), None]
                }
            }
            Instruction::Sub(value, cond) => {
                if let Some(cond) = cond {
                    let acc_before = value - acc_after;
                    [
                        cond.evaluate(acc_before).then_some(acc_before),
                        (!cond.evaluate(acc_after)).then_some(acc_after),
                    ]
                } else {
                    [Some(value - acc_after), None]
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
            Ok(Instruction::Add(right.parse()?, condition))
        } else if let Some(left) = expr.strip_suffix(" - acc") {
            Ok(Instruction::Sub(left.parse()?, condition))
        } else {
            Err(ParseError::SyntaxError)
        }
    }
}

impl std::fmt::Display for Instruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Instruction::Add(value, condition) => {
                if let Some(cond) = condition {
                    write!(f, "acc = acc + {} if {}", value, cond)
                } else {
                    write!(f, "acc = acc + {}", value)
                }
            }
            Instruction::Sub(value, condition) => {
                if let Some(cond) = condition {
                    write!(f, "acc = {} - acc if {}", value, cond)
                } else {
                    write!(f, "acc = {} - acc", value)
                }
            }
        }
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
            Condition::LessThan(value) => write!(f, "acc < {}", value),
            Condition::GreaterThan(value) => write!(f, "acc > {}", value),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Input {
    instructions: Vec<Instruction>,
}

impl Input {
    pub fn execute(&self, acc: i64) -> i64 {
        let mut result = acc;
        for instruction in &self.instructions {
            result = instruction.execute(result);
        }
        result
    }

    pub fn reverse_execute(&self, acc: i64) -> Vec<i64> {
        let mut results = vec![acc];
        let mut new_results = Vec::new();
        println!("{results:?}");
        for instruction in self.instructions.iter().rev() {
            for &res in &results {
                new_results.extend(instruction.reverse_execute(res).into_iter().flatten());
            }
            new_results.sort_unstable();
            new_results.dedup();
            (results, new_results) = (new_results, results);
            println!("{results:?}");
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
    type Answer2 = usize;

    fn parse_input(input: String) -> Result<Self::Input, Self::ParseError> {
        input.parse()
    }

    fn part_one(input: &Self::Input) -> Result<Self::Answer1, String> {
        Ok(input.execute(2026))
    }

    fn part_two(input: &Self::Input) -> Result<Self::Answer2, String> {
        Ok(input.reverse_execute(2026).len())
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
