use crate::Day;
use std::collections::HashMap;
use std::fmt::{Debug, Display};
use std::num::ParseIntError;
use std::ops::{Add, Div, Mul, Sub};
use std::str::FromStr;

pub struct Solution;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Vec2 {
    x: i32,
    y: i32,
}

impl Vec2 {
    const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

impl Add for Vec2 {
    type Output = Self;

    fn add(mut self, rhs: Self) -> Self::Output {
        self.x += rhs.x;
        self.y += rhs.y;
        self
    }
}

impl Sub for Vec2 {
    type Output = Self;

    fn sub(mut self, rhs: Self) -> Self::Output {
        self.x -= rhs.x;
        self.y -= rhs.y;
        self
    }
}

impl Mul<i32> for Vec2 {
    type Output = Self;

    fn mul(mut self, rhs: i32) -> Self::Output {
        self.x *= rhs;
        self.y *= rhs;
        self
    }
}

impl Div<i32> for Vec2 {
    type Output = Self;

    fn div(mut self, rhs: i32) -> Self::Output {
        assert_eq!(self.x % rhs, 0);
        assert_eq!(self.y % rhs, 0);
        self.x /= rhs;
        self.y /= rhs;
        self
    }
}

impl Display for Vec2 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}

impl FromStr for Vec2 {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (x, y) = s.split_once(',').ok_or(ParseError::SyntaxError)?;
        Ok(Self::new(x.parse()?, y.parse()?))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Instruction {
    Fixed {
        id: usize,
        pos: Vec2,
    },
    Offset {
        id: usize,
        id_rel: usize,
        delta: Vec2,
    },
    Between {
        id: usize,
        id_left: usize,
        id_right: usize,
    },
}

#[derive(Debug, Clone)]
pub struct Input {
    instructions: Vec<Instruction>,
    names: Vec<String>,
    showel_id: usize,
    x_id: Option<usize>,
}

impl FromStr for Input {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut lookup = HashMap::new();
        let mut names = Vec::new();
        let mut instructions = Vec::new();
        for line in s.lines() {
            let (name, rest) = line.split_once(" is ").ok_or(ParseError::SyntaxError)?;
            let id = *lookup.entry(name).or_insert_with(|| {
                let id = names.len();
                names.push(name.to_string());
                id
            });
            let instruction = if let Some(pos_str) = rest.strip_prefix("at ") {
                let pos: Vec2 = pos_str.parse()?;
                Instruction::Fixed { id, pos }
            } else if let Some(rest) = rest.strip_prefix("between ") {
                let (id_left_str, id_right_str) =
                    rest.split_once(" and ").ok_or(ParseError::SyntaxError)?;
                let id_left: usize = *lookup.entry(id_left_str).or_insert_with(|| {
                    let id = names.len();
                    names.push(id_left_str.to_string());
                    id
                });
                let id_right: usize = *lookup.entry(id_right_str).or_insert_with(|| {
                    let id = names.len();
                    names.push(id_right_str.to_string());
                    id
                });
                Instruction::Between {
                    id,
                    id_left,
                    id_right,
                }
            } else if let Some((delta_str, id_rel_str)) = rest.split_once(" from ") {
                let delta: Vec2 = delta_str.parse()?;
                let id_rel: usize = *lookup.entry(id_rel_str).or_insert_with(|| {
                    let id = names.len();
                    names.push(id_rel_str.to_string());
                    id
                });
                Instruction::Offset { id, id_rel, delta }
            } else {
                return Err(ParseError::SyntaxError);
            };
            instructions.push(instruction);
        }
        let showel_id = *lookup.get("SHOVEL").ok_or(ParseError::MissingShowel)?;
        let x_id = lookup.get("X").copied();
        Ok(Self {
            instructions,
            names,
            showel_id,
            x_id,
        })
    }
}

impl Input {
    fn solve(&self) -> Vec<Option<Vec2>> {
        let rows = self.instructions.len();
        let cols = self.names.len() + 2;
        let constant_x = cols - 2;
        let constant_y = cols - 1;
        let mut matrix = Vec::with_capacity(rows);
        for instr in &self.instructions {
            let mut row = vec![0.0; cols];
            match *instr {
                Instruction::Fixed { id, pos } => {
                    row[id] = 1.0;
                    row[constant_x] = pos.x as f32;
                    row[constant_y] = pos.y as f32;
                }
                Instruction::Offset { id, id_rel, delta } => {
                    row[id] = 1.0;
                    row[id_rel] = -1.0;
                    row[constant_x] = delta.x as f32;
                    row[constant_y] = delta.y as f32;
                }
                Instruction::Between {
                    id,
                    id_left,
                    id_right,
                } => {
                    row[id] = 1.0;
                    row[id_left] = -0.5;
                    row[id_right] = -0.5;
                }
            }
            matrix.push(row);
        }
        row_reduce(&mut matrix, self.names.len());
        let mut result = vec![None; self.names.len()];
        'row: for row in &matrix {
            let mut nonzero_col = None;
            for (col, &value) in row[0..self.names.len()].iter().enumerate() {
                if value.abs() > f32::EPSILON {
                    if nonzero_col.is_some() {
                        continue 'row;
                    }
                    nonzero_col = Some(col);
                }
            }
            if let Some(col) = nonzero_col {
                let val_x = row[constant_x] / row[col];
                let val_y = row[constant_y] / row[col];
                result[col] = Some(Vec2::new(val_x.round() as i32, val_y.round() as i32));
            }
        }
        result
    }
}

fn row_reduce(matrix: &mut [Vec<f32>], variable_count: usize) {
    if matrix.is_empty() {
        return;
    }

    let row_count = matrix.len();

    let column_count = matrix[0].len();
    if column_count < variable_count + 1 {
        return;
    }

    let mut pivot_row = 0;

    let mut normalized_pivot = vec![0.0; column_count];

    for col in 0..variable_count {
        if pivot_row == row_count {
            break;
        }

        let Some(best_row) = (pivot_row..row_count)
            .filter(|&row| matrix[row][col].abs() > f32::EPSILON)
            .max_by(|&a, &b| {
                let a = matrix[a][col].abs();
                let b = matrix[b][col].abs();
                a.total_cmp(&b)
            })
        else {
            continue;
        };

        matrix.swap(pivot_row, best_row);
        let pivot = matrix[pivot_row][col];
        for value in &mut matrix[pivot_row] {
            *value /= pivot;
        }

        normalized_pivot.copy_from_slice(&matrix[pivot_row]);
        for (row_ix, row) in matrix.iter_mut().enumerate() {
            if row_ix == pivot_row || row[col].abs() < f32::EPSILON {
                continue;
            }
            let factor = row[col];
            for (value, &pivot_value) in row.iter_mut().zip(&normalized_pivot) {
                *value -= factor * pivot_value;
            }
            row[col] = 0.0;
        }

        pivot_row += 1;
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ParseError {
    #[error("Syntax error")]
    SyntaxError,
    #[error("Missing shovel")]
    MissingShowel,
    #[error(transparent)]
    InvalidNumber(#[from] ParseIntError),
}

impl Day for Solution {
    type Input = Input;
    type ParseError = ParseError;
    type Answer1 = Vec2;
    type Answer2 = Vec2;

    fn parse_input(input: String) -> Result<Self::Input, Self::ParseError> {
        input.parse()
    }

    fn part_one(input: &Self::Input) -> Result<Self::Answer1, String> {
        input.solve()[input.showel_id].ok_or_else(|| "Cound not solve shovel position".to_string())
    }

    fn part_two(input: &Self::Input) -> Result<Self::Answer2, String> {
        let x_id = input.x_id.ok_or_else(|| "X not found".to_string())?;
        input.solve()[x_id].ok_or_else(|| "Cound not solve X position".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_1: &str = "A is at 10606,13707\nB is +17,-161 from A\nC is -91,+60 from D\nE is at 10379,13888\nG is +0,-0 from H\nSHOVEL is between F and C\nF is at 9960,13817\nD is between E and B";

    #[test]
    fn test_parse_example() {
        const A: usize = 0;
        const B: usize = 1;
        const C: usize = 2;
        const D: usize = 3;
        const E: usize = 4;
        const G: usize = 5;
        const H: usize = 6;
        const SHOVEL: usize = 7;
        const F: usize = 8;
        let parsed = Solution::parse_input(EXAMPLE_1.to_string()).unwrap();
        assert_eq!(
            parsed.names,
            ["A", "B", "C", "D", "E", "G", "H", "SHOVEL", "F"]
        );
        assert_eq!(
            parsed.instructions,
            [
                Instruction::Fixed {
                    id: A,
                    pos: Vec2::new(10606, 13707)
                },
                Instruction::Offset {
                    id: B,
                    id_rel: A,
                    delta: Vec2::new(17, -161)
                },
                Instruction::Offset {
                    id: C,
                    id_rel: D,
                    delta: Vec2::new(-91, 60)
                },
                Instruction::Fixed {
                    id: E,
                    pos: Vec2::new(10379, 13888)
                },
                Instruction::Offset {
                    id: G,
                    id_rel: H,
                    delta: Vec2::new(0, 0)
                },
                Instruction::Between {
                    id: SHOVEL,
                    id_left: F,
                    id_right: C
                },
                Instruction::Fixed {
                    id: F,
                    pos: Vec2::new(9960, 13817)
                },
                Instruction::Between {
                    id: D,
                    id_left: E,
                    id_right: B
                }
            ]
        );
        assert_eq!(parsed.showel_id, SHOVEL);
    }

    #[test]
    fn test_part_1_example() {
        const EXPECTED: Vec2 = Vec2::new(10185, 13797);
        let parsed = Solution::parse_input(EXAMPLE_1.to_string()).unwrap();
        let actual = Solution::part_one(&parsed).unwrap();
        assert_eq!(EXPECTED, actual);
    }
}
