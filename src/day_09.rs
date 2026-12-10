#![expect(unused)]
use std::str::FromStr;

use crate::Day;
use crate::utils::{Grid, GridError};

pub struct Solution;

#[derive(Debug, thiserror::Error)]
pub enum TileError {
    #[error("Invalid tile: {0:?}")]
    InvalidTile(char),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    North,
    East,
    South,
    West,
}

impl Direction {
    fn reverse(self) -> Self {
        match self {
            Self::North => Self::South,
            Self::East => Self::West,
            Self::South => Self::North,
            Self::West => Self::East,
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Tile {
    Obstruction,
    BrokenTrace,
    Connection(Direction, Direction),
}

impl Tile {
    fn blocks_from(self, dir: Direction) -> bool {
        match self {
            Self::Obstruction => true,
            Self::BrokenTrace => false,
            Self::Connection(dir1, dir2) => dir1 != dir && dir2 != dir,
        }
    }
}

impl TryFrom<u8> for Tile {
    type Error = TileError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Ok(match value {
            b'#' => Self::Obstruction,
            b'.' => Self::BrokenTrace,
            b'|' => Self::Connection(Direction::North, Direction::South),
            b'-' => Self::Connection(Direction::West, Direction::East),
            b'F' => Self::Connection(Direction::South, Direction::East),
            b'7' => Self::Connection(Direction::South, Direction::West),
            b'L' => Self::Connection(Direction::North, Direction::East),
            b'J' => Self::Connection(Direction::North, Direction::West),
            _ => return Err(TileError::InvalidTile(value as char)),
        })
    }
}

#[derive(Debug, Clone)]
pub struct Input {
    grid: Grid<Tile>,
}

impl Input {
    fn simple_repair(&self) -> Result<u64, String> {
        let mut grid = self.grid.clone();
        let mut queue = Vec::new();
        for (r, row) in self.grid.iter_rows().enumerate() {
            for (c, &tile) in row.iter().enumerate() {
                if let Tile::BrokenTrace = tile {
                    queue.push((r, c));
                }
            }
        }
        let right = grid.cols() - 1;
        let bottom = grid.rows() - 1;
        while let Some((r, c)) = queue.pop() {
            if !matches!(grid[(r, c)], Tile::BrokenTrace) {
                continue;
            }
            let blocked_north = r == 0 || grid[(r - 1, c)].blocks_from(Direction::South);
            let blocked_east = c == right || grid[(r, r + 1)].blocks_from(Direction::West);
            let blocked_south = r == bottom || grid[(r + 1, c)].blocks_from(Direction::North);
            let blocked_west = c == 0 || grid[(r, r - 1)].blocks_from(Direction::East);
            let placed = match (blocked_north, blocked_east, blocked_south, blocked_west) {
                (true, true, false, false) => Tile::Connection(Direction::South, Direction::West),
                (true, false, true, false) => Tile::Connection(Direction::North, Direction::South),
                (true, false, false, true) => Tile::Connection(Direction::South, Direction::East),
                (false, true, true, false) => Tile::Connection(Direction::North, Direction::West),
                (false, true, false, true) => Tile::Connection(Direction::West, Direction::East),
                (false, false, true, true) => Tile::Connection(Direction::South, Direction::West),
                _ => continue,
            };
        }
        todo!()
    }
}

impl FromStr for Input {
    type Err = GridError<TileError>;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self { grid: s.parse()? })
    }
}

impl Day for Solution {
    type Input = Input;
    type ParseError = GridError<TileError>;
    type Answer1 = u64;
    type Answer2 = u64;

    fn parse_input(input: String) -> Result<Self::Input, Self::ParseError> {
        input.parse()
    }

    fn part_one(input: &Self::Input) -> Result<Self::Answer1, String> {
        todo!()
    }

    fn part_two(input: &Self::Input) -> Result<Self::Answer2, String> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE1: &str = "...#..\n......\nF...F.\nL..7..\n......\n...#..";
    const EXAMPLE2: &str = "F-7\n|#|\nL-J";
    const EXAMPLE3: &str = "..........\n.|.F..|...\n..|....-..\n...L.F-..J\nL...#...-.\n.....-...|\n..7#L..|..\n|.........\n..||..-.-.\n..........";

    #[test]
    fn test_parse_example() {
        todo!()
    }

    #[test]
    fn test_part_one_example1() {
        let parsed = Solution::parse_input(EXAMPLE1.to_string()).unwrap();
        let result = Solution::part_one(&parsed).unwrap();
        assert_eq!(result, 26338);
    }

    #[test]
    fn test_part_one_example2() {
        let parsed = Solution::parse_input(EXAMPLE2.to_string()).unwrap();
        let result = Solution::part_one(&parsed).unwrap();
        assert_eq!(result, 50104);
    }

    #[test]
    fn test_part_one_example3() {
        let parsed = Solution::parse_input(EXAMPLE3.to_string()).unwrap();
        let result = Solution::part_one(&parsed).unwrap();
        assert_eq!(result, 1853455);
    }
}
