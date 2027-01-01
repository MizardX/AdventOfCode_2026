#![expect(unused)]
use std::fmt::Display;
use std::str::FromStr;

use crate::Day;
use crate::utils::{Grid, GridError, UnionFind};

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Obstruction,
    BrokenTrace,
    Vertical,
    Horizontal,
    CornerBelowRight,
    CornerBelowLeft,
    CornerAboveRight,
    CornerAboveLeft,
}

impl Tile {
    fn blocks_from(self, dir: Direction) -> Option<bool> {
        Some(match self {
            Self::Obstruction => true,
            Self::BrokenTrace => return None,
            Self::Vertical => matches!(dir, Direction::West | Direction::East),
            Self::Horizontal => matches!(dir, Direction::North | Direction::South),
            Self::CornerBelowRight => matches!(dir, Direction::West | Direction::North),
            Self::CornerBelowLeft => matches!(dir, Direction::East | Direction::North),
            Self::CornerAboveRight => matches!(dir, Direction::West | Direction::South),
            Self::CornerAboveLeft => matches!(dir, Direction::East | Direction::South),
        })
    }

    fn cost(self) -> usize {
        match self {
            Self::Vertical => 2,
            Self::Horizontal => 3,
            Self::CornerBelowRight => 5,
            Self::CornerBelowLeft => 7,
            Self::CornerAboveRight => 11,
            Self::CornerAboveLeft => 13,
            _ => 0,
        }
    }
}

impl TryFrom<u8> for Tile {
    type Error = TileError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Ok(match value {
            b'#' => Self::Obstruction,
            b'.' => Self::BrokenTrace,
            b'|' => Self::Vertical,
            b'-' => Self::Horizontal,
            b'F' => Self::CornerBelowRight,
            b'7' => Self::CornerBelowLeft,
            b'L' => Self::CornerAboveRight,
            b'J' => Self::CornerAboveLeft,
            _ => return Err(TileError::InvalidTile(value as char)),
        })
    }
}

impl std::fmt::Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Obstruction => write!(f, "■"),
            Self::BrokenTrace => write!(f, "◦"),
            Self::Vertical => write!(f, "║"),
            Self::Horizontal => write!(f, "═"),
            Self::CornerBelowRight => write!(f, "╔"),
            Self::CornerBelowLeft => write!(f, "╗"),
            Self::CornerAboveRight => write!(f, "╚"),
            Self::CornerAboveLeft => write!(f, "╝"),
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct TileOpenings {
    right: Option<bool>,
    down: Option<bool>,
}

#[derive(Debug, Clone)]
pub struct Input {
    grid: Grid<Tile>,
}

impl Input {
    fn simple_repair(&self) -> Result<usize, String> {
        let mut grid = self.grid.clone();
        let mut queue = Vec::new();
        for (r, row) in self.grid.iter_rows().enumerate() {
            for (c, &tile) in row.iter().enumerate() {
                if tile == Tile::BrokenTrace {
                    queue.push((r, c));
                }
            }
        }
        let right = grid.cols() - 1;
        let bottom = grid.rows() - 1;
        while let Some((r, c)) = queue.pop() {
            if grid[(r, c)] != Tile::BrokenTrace {
                continue;
            }
            if let Some(placed) = Self::try_place_tile(&grid, (r, c)) {
                grid[(r, c)] = placed;
                if r > 0 && grid[(r - 1, c)] == Tile::BrokenTrace {
                    queue.push((r - 1, c));
                }
                if c > 0 && grid[(r, c - 1)] == Tile::BrokenTrace {
                    queue.push((r, c - 1));
                }
                if r < bottom && grid[(r + 1, c)] == Tile::BrokenTrace {
                    queue.push((r + 1, c));
                }
                if c < right && grid[(r, c + 1)] == Tile::BrokenTrace {
                    queue.push((r, c + 1));
                }
            }
        }
        println!("{grid}");
        Ok(Self::grid_cost(&grid))
    }

    fn grid_cost(grid: &Grid<Tile>) -> usize {
        let mut cost = 0;
        for (r, row) in grid.iter_rows().enumerate() {
            for (c, tile) in row.iter().enumerate() {
                cost += tile.cost() * (1 + r + c * 1000);
            }
        }
        cost
    }

    fn try_place_tile(grid: &Grid<Tile>, (r, c): (usize, usize)) -> Option<Tile> {
        let right = grid.cols() - 1;
        let bottom = grid.rows() - 1;
        let blocked_north = if r == 0 {
            Some(true)
        } else {
            grid[(r - 1, c)].blocks_from(Direction::South)
        };
        let blocked_east = if c == right {
            Some(true)
        } else {
            grid[(r, c + 1)].blocks_from(Direction::West)
        };
        let blocked_south = if r == bottom {
            Some(true)
        } else {
            grid[(r + 1, c)].blocks_from(Direction::North)
        };
        let blocked_west = if c == 0 {
            Some(true)
        } else {
            grid[(r, c - 1)].blocks_from(Direction::East)
        };
        Some(
            match (blocked_north, blocked_east, blocked_south, blocked_west) {
                (Some(true), Some(true), _, _) | (_, _, Some(false), Some(false)) => {
                    Tile::CornerBelowLeft
                }
                (Some(true), _, Some(true), _) | (_, Some(false), _, Some(false)) => {
                    Tile::Horizontal
                }
                (Some(true), _, _, Some(true)) | (_, Some(false), Some(false), _) => {
                    Tile::CornerBelowRight
                }
                (_, Some(true), Some(true), _) | (Some(false), _, _, Some(false)) => {
                    Tile::CornerAboveLeft
                }
                (_, Some(true), _, Some(true)) | (Some(false), _, Some(false), _) => Tile::Vertical,
                (_, _, Some(true), Some(true)) | (Some(false), Some(false), _, _) => {
                    Tile::CornerAboveRight
                }
                _ => return None,
            },
        )
    }

    fn to_openings(&self) -> Grid<TileOpenings> {
        let mut openings = Grid::<TileOpenings>::new(self.grid.cols(), self.grid.rows());
        let right = self.grid.cols() - 1;
        let bottom = self.grid.rows() - 1;
        for r in 0..=bottom {
            openings[(r, right)].right = Some(false);
        }
        for c in 0..=right {
            openings[(bottom, c)].down = Some(false);
        }
        for (r, row) in self.grid.iter_rows().enumerate() {
            for (c, &tile) in row.iter().enumerate() {
                if r > 0 {
                    match tile.blocks_from(Direction::North) {
                        Some(true) => openings[(r - 1, c)].down = Some(false),
                        Some(false) => openings[(r - 1, c)].down = Some(true),
                        _ => (),
                    }
                }
                if c > 0 {
                    match tile.blocks_from(Direction::West) {
                        Some(true) => openings[(r, c - 1)].right = Some(false),
                        Some(false) => openings[(r, c - 1)].right = Some(true),
                        _ => (),
                    }
                }
                match tile.blocks_from(Direction::South) {
                    Some(true) => openings[(r, c)].down = Some(false),
                    Some(false) => openings[(r, c)].down = Some(true),
                    _ => (),
                }
                match tile.blocks_from(Direction::East) {
                    Some(true) => openings[(r, c)].right = Some(false),
                    Some(false) => openings[(r, c)].right = Some(true),
                    _ => (),
                }
            }
        }
        openings
    }

    fn reduce_openings(openings: &mut Grid<TileOpenings>) -> bool {
        let right = openings.cols() - 1;
        let bottom = openings.rows() - 1;
        let mut any_change_corner = false;
        let mut any_change_edge = false;
        let mut any_change_middle = false;
        let mut resolve_corner = |x: Option<bool>, y: Option<bool>| -> (Option<bool>, Option<bool>) {
            match (x, y) {
                keep @ (Some(_), Some(_)) => keep,
                (Some(false), _) | (_, Some(false)) => {
                    any_change_corner = true;
                    (Some(false), Some(false))
                }
                _ => {
                    any_change_corner = true;
                    (Some(true), Some(true))
                }
            }
        };
        let mut resolve_edge = |x: Option<bool>,
                            y: Option<bool>,
                            z: Option<bool>|
         -> (Option<bool>, Option<bool>, Option<bool>) {
            match (x, y, z) {
                keep @ (Some(_), Some(_), Some(_)) => keep,
                (Some(true), Some(true), _) | (_, _, Some(false)) => {
                    any_change_edge = true;
                    (Some(true), Some(true), Some(false))
                }
                (Some(true), _, Some(true)) | (_, Some(false), _) => {
                    any_change_edge = true;
                    (Some(true), Some(false), Some(true))
                }
                (Some(true), Some(true), _) | (Some(false), _, _) => {
                    any_change_edge = true;
                    (Some(false), Some(true), Some(true))
                }
                keep => keep,
            }
        };
        let mut resolve_middle = |x: Option<bool>,
                              y: Option<bool>,
                              z: Option<bool>,
                              w: Option<bool>|
         -> (Option<bool>, Option<bool>, Option<bool>, Option<bool>) {
            match (x, y, z, w) {
                keep @ (Some(_), Some(_), Some(_), Some(_)) => keep,
                (Some(true), Some(true), _, _) | (_, _, Some(false), Some(false)) => {
                    any_change_middle = true;
                    (Some(true), Some(true), Some(false), Some(false))
                }
                (Some(true), _, Some(true), _) | (_, Some(false), _, Some(false)) => {
                    any_change_middle = true;
                    (Some(true), Some(false), Some(true), Some(false))
                }
                (Some(true), _, _, Some(true)) | (_, Some(false), Some(false), _) => {
                    any_change_middle = true;
                    (Some(true), Some(false), Some(false), Some(true))
                }
                (_, Some(true), Some(true), _) | (Some(false), _, _, Some(false)) => {
                    any_change_middle = true;
                    (Some(false), Some(true), Some(true), Some(false))
                }
                (_, Some(true), _, Some(true)) | (Some(false), _, Some(false), _) => {
                    any_change_middle = true;
                    (Some(false), Some(true), Some(false), Some(true))
                }
                (_, _, Some(true), Some(true)) | (Some(false), Some(false), _, _) => {
                    any_change_middle = true;
                    (Some(false), Some(false), Some(true), Some(true))
                }
                keep => keep,
            }
        };
        (openings[(0, 0)].right, openings[(0, 0)].down) =
            resolve_corner(openings[(0, 0)].down, openings[(0, 0)].right);
        for c in 1..right {
            (
                openings[(0, c - 1)].right,
                openings[(0, c)].down,
                openings[(0, c)].right,
            ) = resolve_edge(
                openings[(0, c - 1)].right,
                openings[(0, c)].down,
                openings[(0, c)].right,
            );
        }
        (openings[(0, right - 1)].right, openings[(0, right)].down) =
            resolve_corner(openings[(0, right - 1)].right, openings[(0, right)].down);
        for r in 1..bottom {
            (
                openings[(r - 1, 0)].down,
                openings[(r, 0)].right,
                openings[(r, 0)].down,
            ) = resolve_edge(
                openings[(r - 1, 0)].down,
                openings[(r, 0)].right,
                openings[(r, 0)].down,
            );
            for c in 1..right {
                (
                    openings[(r - 1, c)].down,
                    openings[(r, c - 1)].right,
                    openings[(r, c)].right,
                    openings[(r, c)].down,
                ) = resolve_middle(
                    openings[(r - 1, c)].down,
                    openings[(r, c - 1)].right,
                    openings[(r, c)].right,
                    openings[(r, c)].down,
                );
            }
            (
                openings[(r - 1, right)].down,
                openings[(r, right - 1)].right,
                openings[(r, right)].down,
            ) = resolve_edge(
                openings[(r - 1, right)].down,
                openings[(r, right - 1)].right,
                openings[(r, right)].down,
            );
        }
        (openings[(bottom, 0)].right, openings[(bottom - 1, 0)].down) =
            resolve_corner(openings[(bottom, 0)].down, openings[(bottom - 1, 0)].right);
        for c in 1..right {
            (
                openings[(bottom, c - 1)].right,
                openings[(bottom - 1, c)].down,
                openings[(bottom, c)].right,
            ) = resolve_edge(
                openings[(bottom, c - 1)].right,
                openings[(bottom - 1, c)].down,
                openings[(bottom, c)].right,
            );
        }
        (
            openings[(bottom, right - 1)].right,
            openings[(bottom - 1, right)].down,
        ) = resolve_corner(
            openings[(bottom, right - 1)].right,
            openings[(bottom - 1, right)].down,
        );
        any_change_corner || any_change_edge || any_change_middle
    }

    fn advanced_repair(&self) -> Result<usize, String> {
        let mut openings = self.to_openings();
        while Self::reduce_openings(&mut openings) {}
        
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
    type Answer1 = usize;
    type Answer2 = usize;

    fn parse_input(input: String) -> Result<Self::Input, Self::ParseError> {
        input.parse()
    }

    fn part_one(input: &Self::Input) -> Result<Self::Answer1, String> {
        input.simple_repair()
    }

    fn part_two(input: &Self::Input) -> Result<Self::Answer2, String> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use super::*;

    const EXAMPLE1: &str = "...#..\n......\nF...F.\nL..7..\n......\n...#..";
    const EXAMPLE2: &str = "F-7\n|#|\nL-J";
    const EXAMPLE3: &str = "..........\n.|.F..|...\n..|....-..\n...L.F-..J\nL...#...-.\n.....-...|\n..7#L..|..\n|.........\n..||..-.-.\n..........";

    #[test]
    fn test_parse_example() {
        let parsed = Solution::parse_input(EXAMPLE1.to_string()).unwrap();
        let grid = parsed.grid;
        assert_eq!(grid.rows(), 6);
        assert_eq!(grid.cols(), 6);
        assert_eq!(grid[(0, 3)], Tile::Obstruction);
        assert_matches!(grid[(2, 0)], Tile::CornerBelowRight);
        assert_matches!(grid[(2, 4)], Tile::CornerBelowRight);
    }

    #[test]
    fn test_part_one_example1() {
        let parsed = Solution::parse_input(EXAMPLE1.to_string()).unwrap();
        let result = Solution::part_one(&parsed).unwrap();
        assert_eq!(result, 290_521);
    }

    #[test]
    fn test_part_one_example2() {
        let parsed = Solution::parse_input(EXAMPLE2.to_string()).unwrap();
        let result = Solution::part_one(&parsed).unwrap();
        assert_eq!(result, 50_104);
    }

    #[test]
    fn test_part_one_example3() {
        let parsed = Solution::parse_input(EXAMPLE3.to_string()).unwrap();
        let result = Solution::part_one(&parsed).unwrap();
        assert_eq!(result, 1_853_455);
    }
}
