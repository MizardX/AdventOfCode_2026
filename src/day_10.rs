use std::str::FromStr;

use crate::Day;
use crate::utils::{Grid, GridError, astar, bfs};

pub struct Solution;

#[derive(Debug, thiserror::Error)]
pub enum TileError {
    #[error("Invalid tile: {0:?}")]
    InvalidTile(char),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tile {
    Path,
    Crystal,
    Robot,
    Shelter,
}

impl Tile {
    fn is_passable(self) -> bool {
        matches!(self, Tile::Path | Tile::Robot | Tile::Shelter)
    }
}

impl TryFrom<u8> for Tile {
    type Error = TileError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Ok(match value {
            b'.' => Tile::Path,
            b'#' => Tile::Crystal,
            b'@' => Tile::Robot,
            b'S' => Tile::Shelter,
            _ => return Err(TileError::InvalidTile(value as char)),
        })
    }
}

#[derive(Debug, Clone)]
pub struct Input {
    grids: Vec<Grid<Tile>>,
}

type Pos = (usize, usize);
type Delta = (isize, isize);

impl Input {
    fn solo_path_lengths_product(&self) -> Result<u64, String> {
        let mut product = 1;
        for grid in &self.grids {
            let mut grid_total = 0;
            for (r, row) in grid.iter_rows().enumerate() {
                for (c, &tile) in row.iter().enumerate() {
                    if let Tile::Robot = tile {
                        grid_total += Self::solo_path_length(grid, (r, c))
                            .ok_or_else(|| "Could not find path".to_string())?
                            .0;
                    }
                }
            }
            product *= grid_total as u64;
        }
        Ok(product)
    }

    fn solo_path_length(grid: &Grid<Tile>, start: Pos) -> Option<(u32, Pos)> {
        let rows = grid.rows();
        let cols = grid.cols();
        let mut result = None;
        bfs(
            start,
            |&(r, c)| {
                [
                    (r > 0, r.saturating_sub(1), c),
                    (c > 0, r, c.saturating_sub(1)),
                    (r + 1 < rows, r + 1, c),
                    (c + 1 < cols, r, c + 1),
                ]
                .into_iter()
                .filter_map(|(check, r1, c1)| {
                    (check && grid[(r1, c1)].is_passable()).then_some((r1, c1))
                })
            },
            |&(r, c), dist| {
                if let Tile::Shelter = grid[(r, c)] {
                    result = Some((dist, (r, c)));
                }
            },
        );
        result
    }

    fn group_path_lengths_product(&self) -> Result<u64, String> {
        let mut product = 1;
        let mut robots = Vec::new();
        for grid in &self.grids {
            let mut distance_field = Grid::new(grid.cols(), grid.rows());
            robots.clear();
            for (r, row) in grid.iter_rows().enumerate() {
                for (c, &tile) in row.iter().enumerate() {
                    if let Tile::Robot = tile {
                        let (_, goal) = Self::solo_path_length(grid, (r, c))
                            .ok_or_else(|| "Could not find path".to_string())?;
                        robots.push(((r, c), goal));
                        let rows = grid.rows();
                        let cols = grid.cols();
                        bfs(
                            goal,
                            |&(r, c)| {
                                [
                                    (r > 0, r.saturating_sub(1), c),
                                    (c > 0, r, c.saturating_sub(1)),
                                    (r + 1 < rows, r + 1, c),
                                    (c + 1 < cols, r, c + 1),
                                ]
                                .into_iter()
                                .filter_map(|(check, r1, c1)| {
                                    (check && grid[(r1, c1)].is_passable()).then_some((r1, c1))
                                })
                            },
                            |&(r, c), dist| {
                                distance_field[(r, c)] = dist;
                            },
                        )
                    }
                }
            }
            let grid_result = Self::group_path_length(grid, &robots, &distance_field)
                .ok_or_else(|| "Could not find path".to_string())?;
            product *= grid_result;
        }
        Ok(product)
    }

    fn group_path_length(
        grid: &Grid<Tile>,
        robots: &[(Pos, Pos)],
        distance_field: &Grid<u32>,
    ) -> Option<u64> {
        fn step((r, c): Pos, (dr, dc): Delta, grid: &Grid<Tile>) -> Option<Pos> {
            let r1 = r.checked_add_signed(dr)?;
            let c1 = c.checked_add_signed(dc)?;
            (r1 < grid.rows() && c1 < grid.cols() && grid[(r1, c1)].is_passable())
                .then_some((r1, c1))
        }
        let goals = robots.iter().map(|&(_, goal)| goal).collect::<Vec<_>>();
        astar(
            robots.iter().map(|&(start, _)| start).collect::<Vec<_>>(),
            |robots| robots == &goals,
            |robots| {
                [(-1, 0), (0, -1), (1, 0), (0, 1)]
                    .into_iter()
                    .map(|(dr, dc)| {
                        (
                            robots
                                .iter()
                                .map(|&(r, c)| step((r, c), (dr, dc), grid).unwrap_or((r, c)))
                                .collect::<Vec<_>>(),
                            1,
                        )
                    })
                    .collect::<Vec<_>>()
            },
            |robots| {
                robots
                    .iter()
                    .map(|&pos| distance_field[pos])
                    .max()
                    .unwrap_or(0) as u64
            },
        )
    }
}

impl FromStr for Input {
    type Err = GridError<TileError>;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self {
            grids: s.split("\n\n").map(str::parse).collect::<Result<_, _>>()?,
        })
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
        input.solo_path_lengths_product()
    }

    fn part_two(input: &Self::Input) -> Result<Self::Answer2, String> {
        input.group_path_lengths_product()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE1: &str = r#"
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################
"#
    .trim_ascii();

    const EXAMPLE2: &str = r#"
#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################
"#
    .trim_ascii();

    const EXAMPLE3: &str = r#"
#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
"#
    .trim_ascii();

    #[test]
    fn test_parse_example_1() {
        let parsed: Input = Solution::parse_input(EXAMPLE1.to_string()).unwrap();
        assert_eq!(parsed.grids.len(), 1);
        let grid = &parsed.grids[0];
        assert_eq!(grid.rows(), 7);
        assert_eq!(grid.cols(), 19);
        assert_eq!(grid[(0, 0)], Tile::Crystal);
        assert_eq!(grid[(1, 1)], Tile::Robot);
        assert_eq!(grid[(3, 3)], Tile::Path);
        assert_eq!(grid[(5, 5)], Tile::Shelter);
    }

    #[test]
    fn test_part_one_example1() {
        let parsed = Solution::parse_input(EXAMPLE1.to_string()).unwrap();
        let result = Solution::part_one(&parsed).unwrap();
        assert_eq!(result, 28);
    }

    #[test]
    fn test_part_one_example2() {
        let parsed = Solution::parse_input(EXAMPLE2.to_string()).unwrap();
        let result = Solution::part_one(&parsed).unwrap();
        assert_eq!(result, 36);
    }

    #[test]
    fn test_part_one_example3() {
        let parsed = Solution::parse_input(EXAMPLE3.to_string()).unwrap();
        let result = Solution::part_one(&parsed).unwrap();
        assert_eq!(result, 48);
    }

    #[test]
    fn test_part_two_example1() {
        let parsed = Solution::parse_input(EXAMPLE1.to_string()).unwrap();
        let result = Solution::part_two(&parsed).unwrap();
        assert_eq!(result, 21);
    }

    #[test]
    fn test_part_two_example2() {
        let parsed = Solution::parse_input(EXAMPLE2.to_string()).unwrap();
        let result = Solution::part_two(&parsed).unwrap();
        assert_eq!(result, 16);
    }

    #[test]
    fn test_part_two_example3() {
        let parsed = Solution::parse_input(EXAMPLE3.to_string()).unwrap();
        let result = Solution::part_two(&parsed).unwrap();
        assert_eq!(result, 34);
    }
}
