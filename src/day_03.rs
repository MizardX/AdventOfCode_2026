use crate::Day;
use crate::utils::{Grid, GridError};
use thiserror::Error;

pub(crate) struct Solution;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tile {
    Empty,
    Tree,
}

#[derive(Debug, Clone, Copy, Error)]
pub enum TileError {
    #[error("Invalid tile: {0:?}")]
    InvalidTile(char),
}

impl TryFrom<u8> for Tile {
    type Error = TileError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Ok(match value {
            b'.' => Tile::Empty,
            b'#' => Tile::Tree,
            ch => return Err(TileError::InvalidTile(ch as char)),
        })
    }
}

impl Day for Solution {
    type Input = Grid<Tile>;
    type ParseError = GridError<TileError>;
    type Answer1 = usize;
    type Answer2 = usize;

    fn parse_input(input: String) -> Result<Self::Input, Self::ParseError> {
        input.parse()
    }

    fn part_one(input: &Self::Input) -> Result<Self::Answer1, String> {
        let mut count = 0;
        for start_row in 0..input.rows() {
            for start_col in 0..input.cols() {
                if input[(start_row, start_col)] != Tile::Tree {
                    continue;
                }
                for size in 1.. {
                    let end_row = start_row + size;
                    let end_col = start_col + size;
                    if end_row >= input.rows() || end_col >= input.cols() {
                        break;
                    }
                    if input[(end_row, start_col)] == Tile::Tree
                        && input[(start_row, end_col)] == Tile::Tree
                        && input[(end_row, end_col)] == Tile::Tree
                    {
                        count += 1;
                    }
                }
            }
        }
        Ok(count) // < 10886
    }

    fn part_two(input: &Self::Input) -> Result<Self::Answer2, String> {
        let mut count = 0;
        for first_row in 0..input.rows() {
            for first_col in 0..input.cols() {
                if input[(first_row, first_col)] != Tile::Tree {
                    continue;
                }
                for second_row in first_row..input.rows() {
                    for second_col in first_col..input.cols() {
                        if let Tile::Tree = input[(second_row, second_col)]
                            && (second_row, second_col) > (first_row, first_col)
                            && let drow = second_row.cast_signed().strict_sub_unsigned(first_row)
                            && let dcol = second_col.cast_signed().strict_sub_unsigned(first_col)
                            && let Some(third_row) = first_row.checked_add_signed(dcol)
                            && let Some(third_col) = first_col.checked_add_signed(-drow)
                            && third_row < input.rows()
                            && third_col < input.cols()
                            && let Tile::Tree = input[(third_row, third_col)]
                            && let Some(fourth_row) = second_row.checked_add_signed(dcol)
                            && let Some(fourth_col) = second_col.checked_add_signed(-drow)
                            && fourth_row < input.rows()
                            && fourth_col < input.cols()
                            && let Tile::Tree = input[(fourth_row, fourth_col)]
                            && (second_row, second_col) >= (first_row, first_col)
                            && (third_row, third_col) >= (first_row, first_col)
                            && (fourth_row, fourth_col) >= (first_row, first_col)
                        {
                            count += 1;
                        }
                    }
                }
            }
        }
        Ok(count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1_example_1() {
        const TEST: &str = "#...#\n.....\n.....\n.....\n#...#";
        const EXPECTED: usize = 1;

        let parsed = Solution::parse_input(TEST.trim().to_string()).unwrap();
        let result = Solution::part_one(&parsed).unwrap();
        assert_eq!(result, EXPECTED);
    }

    #[test]
    fn test_part_1_example_2() {
        const TEST: &str = "#.###\n.##.#\n##.##\n.#.#.\n.##.#";
        const EXPECTED: usize = 1;

        let parsed = Solution::parse_input(TEST.trim().to_string()).unwrap();
        let result = Solution::part_one(&parsed).unwrap();
        assert_eq!(result, EXPECTED);
    }

    #[test]
    fn test_part_1_example_3() {
        const TEST: &str = "#...#\n.....\n..#.#\n.....\n#.#.#";
        const EXPECTED: usize = 2;

        let parsed = Solution::parse_input(TEST.trim().to_string()).unwrap();
        let result = Solution::part_one(&parsed).unwrap();
        assert_eq!(result, EXPECTED);
    }

    #[test]
    fn test_part_1_example_4() {
        const TEST: &str = "#.#.#\n.....\n#.#.#\n.....\n#.#.#";
        const EXPECTED: usize = 5;

        let parsed = Solution::parse_input(TEST.trim().to_string()).unwrap();
        let result = Solution::part_one(&parsed).unwrap();
        assert_eq!(result, EXPECTED);
    }

    #[test]
    fn test_part_2_example_5() {
        const TEST: &str = ".#...\n....#\n.....\n#....\n...#.";
        const EXPECTED: usize = 1;
        let parsed = Solution::parse_input(TEST.trim().to_string()).unwrap();
        let result = Solution::part_two(&parsed).unwrap();
        assert_eq!(result, EXPECTED);
    }

    #[test]
    fn test_part_2_example_6() {
        const TEST: &str = "#.###\n.##.#\n##.##\n.#.#.\n.##.#";
        const EXPECTED: usize = 5;
        let parsed = Solution::parse_input(TEST.trim().to_string()).unwrap();
        let result = Solution::part_two(&parsed).unwrap();
        assert_eq!(result, EXPECTED);
    }
}
