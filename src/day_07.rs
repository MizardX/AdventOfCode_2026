use crate::Day;
use crate::utils::{GeoError, Vec2};
use std::collections::{HashMap, HashSet};
use std::fmt::Debug;
use std::num::ParseIntError;
use std::str::FromStr;

pub struct Solution;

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

#[derive(Debug, Clone, Default)]
pub struct Input {
    instructions: Vec<Instruction>,
    names: Vec<String>,
    neighbors: Vec<Vec<usize>>,
    instructions_with_name: Vec<Vec<usize>>,
    showel_id: usize,
    x_id: Option<usize>,
}

#[derive(Debug, Default)]
struct InputBuilder<'a> {
    input: Input,
    lookup: HashMap<&'a str, usize>,
}

impl<'a> InputBuilder<'a> {
    fn get_name(&mut self, name: &'a str) -> usize {
        *self.lookup.entry(name).or_insert_with(|| {
            let id = self.input.names.len();
            self.input.names.push(name.to_string());
            self.input.neighbors.push(Vec::new());
            self.input.instructions_with_name.push(Vec::new());
            id
        })
    }

    fn add_fixed(&mut self, id: usize, pos: Vec2) {
        let instr_ix = self.input.instructions.len();
        self.input.instructions_with_name[id].push(instr_ix);
        self.input.instructions.push(Instruction::Fixed { id, pos });
    }

    fn add_between(&mut self, id: usize, id_left: usize, id_right: usize) {
        let instr_ix = self.input.instructions.len();
        self.input.instructions_with_name[id].push(instr_ix);
        self.input.instructions_with_name[id_left].push(instr_ix);
        self.input.instructions_with_name[id_right].push(instr_ix);
        self.input.neighbors[id].extend_from_slice(&[id_left, id_right]);
        self.input.neighbors[id_left].extend_from_slice(&[id, id_right]);
        self.input.neighbors[id_right].extend_from_slice(&[id, id_left]);
        self.input.instructions.push(Instruction::Between {
            id,
            id_left,
            id_right,
        });
    }

    fn add_offset(&mut self, id: usize, id_rel: usize, delta: Vec2) {
        let instr_ix = self.input.instructions.len();
        self.input.instructions_with_name[id].push(instr_ix);
        self.input.instructions_with_name[id_rel].push(instr_ix);
        self.input.instructions_with_name[id_rel].push(instr_ix);
        self.input.neighbors[id].push(id_rel);
        self.input.neighbors[id_rel].push(id);
        self.input
            .instructions
            .push(Instruction::Offset { id, id_rel, delta });
    }

    fn into_input(mut self) -> Result<Input, ParseError> {
        self.input.showel_id = *self.lookup.get("SHOVEL").ok_or(ParseError::MissingShowel)?;
        self.input.x_id = self.lookup.get("X").copied();
        for ids in &mut self.input.instructions_with_name {
            ids.sort_unstable();
            ids.dedup();
        }
        for ids in &mut self.input.neighbors {
            ids.sort_unstable();
            ids.dedup();
        }
        Ok(self.input)
    }
}

impl FromStr for Input {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut builder = InputBuilder::default();
        for line in s.lines() {
            let (name, rest) = line.split_once(" is ").ok_or(ParseError::SyntaxError)?;
            let id = builder.get_name(name);
            if let Some(pos_str) = rest.strip_prefix("at ") {
                let pos: Vec2 = pos_str.parse()?;
                builder.add_fixed(id, pos);
            } else if let Some(rest) = rest.strip_prefix("between ") {
                let (id_left_str, id_right_str) =
                    rest.split_once(" and ").ok_or(ParseError::SyntaxError)?;
                let id_left: usize = builder.get_name(id_left_str);
                let id_right: usize = builder.get_name(id_right_str);
                builder.add_between(id, id_left, id_right);
            } else if let Some((delta_str, id_rel_str)) = rest.split_once(" from ") {
                let delta: Vec2 = delta_str.parse()?;
                let id_rel: usize = builder.get_name(id_rel_str);
                builder.add_offset(id, id_rel, delta);
            } else {
                return Err(ParseError::SyntaxError);
            };
        }
        builder.into_input()
    }
}

impl Input {
    fn solve(&self, target_name: usize) -> Option<Vec2> {
        let mut selected_instructions = Vec::new();
        let mut selected_names = Vec::new();
        let mut pending = vec![target_name];
        let mut visited = HashSet::new();
        while let Some(name) = pending.pop() {
            if !visited.insert(name) {
                continue;
            }
            selected_names.push(name);
            selected_instructions.extend_from_slice(&self.instructions_with_name[name]);
            pending.extend_from_slice(&self.neighbors[name]);
        }
        selected_instructions.sort_unstable();
        selected_instructions.dedup();
        selected_names.sort_unstable();

        let mut reverse_names = HashMap::new();
        for (i, &name_ix) in selected_names.iter().enumerate() {
            reverse_names.insert(name_ix, i);
        }

        let rows = selected_instructions.len();
        let cols = selected_names.len() + 2;
        let constant_x = cols - 2;
        let constant_y = cols - 1;
        let mut matrix = Vec::with_capacity(rows);
        for &instr_ix in &selected_instructions {
            let instr = &self.instructions[instr_ix];
            let mut row = vec![0.0; cols];
            match *instr {
                Instruction::Fixed { id, pos } => {
                    row[reverse_names[&id]] = 1.0;
                    row[constant_x] = pos.x as f32;
                    row[constant_y] = pos.y as f32;
                }
                Instruction::Offset { id, id_rel, delta } => {
                    row[reverse_names[&id]] = 1.0;
                    row[reverse_names[&id_rel]] = -1.0;
                    row[constant_x] = delta.x as f32;
                    row[constant_y] = delta.y as f32;
                }
                Instruction::Between {
                    id,
                    id_left,
                    id_right,
                } => {
                    row[reverse_names[&id]] = 1.0;
                    row[reverse_names[&id_left]] = -0.5;
                    row[reverse_names[&id_right]] = -0.5;
                }
            }
            matrix.push(row);
        }
        row_reduce(&mut matrix, selected_names.len());
        let mut result = vec![None; selected_names.len()];
        'row: for row in &matrix {
            let mut nonzero_col = None;
            for (col, &value) in row[0..selected_names.len()].iter().enumerate() {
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
        let target_ix = selected_names
            .iter()
            .copied()
            .position(|n| n == target_name)
            .unwrap();
        result[target_ix]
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
    #[error(transparent)]
    GeoError(#[from] GeoError),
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
        input
            .solve(input.showel_id)
            .ok_or_else(|| "Cound not solve shovel position".to_string())
    }

    fn part_two(input: &Self::Input) -> Result<Self::Answer2, String> {
        let x_id = input.x_id.ok_or_else(|| "X not found".to_string())?;
        input
            .solve(x_id)
            .ok_or_else(|| "Cound not solve X position".to_string())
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
