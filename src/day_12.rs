#![expect(unused)]
use std::collections::HashMap;
use std::fmt::Display;
use std::str::FromStr;

use crate::Day;
use crate::utils::{Grid, GridError, astar, bfs};

pub struct Solution;

#[derive(Debug, thiserror::Error)]
pub enum TileError {
    #[error("Invalid tile: {0:?}")]
    InvalidTile(char),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Direction {
    North,
    East,
    South,
    West,
}

impl Direction {
    const fn all() -> [Self; 4] {
        [Self::North, Self::East, Self::South, Self::West]
    }

    fn reverse(self) -> Self {
        match self {
            Self::North => Self::South,
            Self::East => Self::West,
            Self::South => Self::North,
            Self::West => Self::East,
        }
    }

    fn to_position(self, coord: u64, size: u64) -> (u64, u64) {
        match self {
            Self::North => (0, coord),
            Self::East => (coord, size - 1),
            Self::South => (size - 1, coord),
            Self::West => (coord, 0),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Space,
    Wall,
}

impl TryFrom<u8> for Tile {
    type Error = TileError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Ok(match value {
            b'.' => Self::Space,
            b'#' => Self::Wall,
            _ => return Err(TileError::InvalidTile(value as char)),
        })
    }
}

impl std::fmt::Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Space => write!(f, "."),
            Self::Wall => write!(f, "#"),
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct RoomReference(u8);

impl TryFrom<u8> for RoomReference {
    type Error = TileError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Ok(Self(value))
    }
}

#[derive(Debug, Clone)]
pub struct Room {
    label: u8,
    recursive: Grid<RoomReference>,
    mundane: Grid<Tile>,
}

#[derive(Debug, thiserror::Error)]
pub enum RoomError {
    #[error("Syntax error")]
    SyntaxError,
    #[error(transparent)]
    GridError(#[from] GridError<TileError>),
}

impl FromStr for Room {
    type Err = RoomError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut parts = s.split("\n\n");
        let label_str = parts
            .next()
            .ok_or(RoomError::SyntaxError)?
            .strip_circumfix("Room \"", "\":")
            .ok_or(RoomError::SyntaxError)?;
        let label = (label_str.len() == 1)
            .then(|| label_str.as_bytes()[0])
            .ok_or(RoomError::SyntaxError)?;
        let recursive: Grid<RoomReference> = parts
            .next()
            .ok_or(RoomError::SyntaxError)?
            .parse::<Grid<RoomReference>>()?;
        let mundane: Grid<Tile> = parts
            .next()
            .ok_or(RoomError::SyntaxError)?
            .parse::<Grid<Tile>>()?;
        if parts.next().is_some() {
            return Err(RoomError::SyntaxError);
        }
        Ok(Self {
            label,
            recursive,
            mundane,
        })
    }
}

#[derive(Debug, Clone)]
pub struct Input {
    label_to_index: Vec<usize>,
    rooms: Vec<Room>,
}

impl Input {
    fn find_full_path(&self) -> Option<u64> {
        // Find distance between all exits of each room for each level of abstraction.
        // - Level 0 = mundane.
        // - Level 1 = recursive -> mundane (using level 0 for reference).
        // - Level 2 = recursive -> recursive -> mundane (using level 1 for reference).
        // All mundane rooms have a single exit in the middle of each side, but it is not always
        //   connected to the other sides.
        // Measure distances from the entreance tile to one step beyond the exit tile. This distance is symmetric.
        // (room, level, entrance dir, exit dir) -> distance
        // On abstracted levels, we have to keep track of the direction we entered from, so we use the correct
        //   access points.
        // let mut cache = HashMap::new();
        let size = self.rooms[0].mundane.rows() as u64;
        let middle = size.div_ceil(2);
        let total_size = size.pow(8);
        let mut distances = HashMap::new();
        let mut entrances = HashMap::<(u8, u8), Vec<(Direction, u64)>>::new();
        // mundane
        for room in &self.rooms {
            let room_entr = Direction::all().map(|d| (d, middle));
            for (i, &entrance1) in room_entr.iter().enumerate() {
                entrances
                    .entry((room.label, 0_u8))
                    .or_default()
                    .push(entrance1);
                let start = entrance1.0.to_position(entrance1.1, size);
                for &entrance2 in &room_entr[i + 1..] {
                    let goal = entrance2.0.to_position(entrance2.1, size);
                    let dist = astar(
                        start,
                        |&pos| pos == goal,
                        |&(r, c)| {
                            [(0, 1), (1, 0), (0, -1), (-1, 0)]
                                .into_iter()
                                .filter_map(|(dr, dc)| {
                                    let r1 = r.checked_add_signed(dr)?;
                                    let c1 = c.checked_add_signed(dc)?;
                                    if r1 >= size || c1 >= size {
                                        return None;
                                    }
                                    (room.mundane[(r1 as usize, c1 as usize)] == Tile::Space)
                                        .then_some(((r1, c1), 1))
                                })
                                .collect::<Vec<_>>()
                        },
                        |&(r, c)| r.abs_diff(goal.0) + c.abs_diff(goal.1),
                    )
                    .map(|d| d + 1);
                    distances.insert((room.label, 0_u8, entrance1, entrance2), dist);
                    distances.insert((room.label, 0_u8, entrance2, entrance1), dist);
                }
            }
        }
        for level in 1..=8 {
            let full_size = size.pow(level as u32 + 1);
            for room in &self.rooms {
                let mut new_entrances = Vec::new();
                for dir in Direction::all() {
                    for subroom in 0..size {
                        let subroom_pos = dir.to_position(subroom, size);
                        let subroom_lbl =
                            room.recursive[(subroom_pos.0 as usize, subroom_pos.1 as usize)].0;
                        let subroom_ix = self.label_to_index[subroom_lbl as usize];
                        if let Some(entrs) = entrances.get(&(subroom_lbl, level - 1)) {
                            for &(d, t) in entrs {
                                if d == dir {
                                    new_entrances.push((dir, subroom * size + t));
                                }
                            }
                        }
                    }
                }
                let new_entrances = entrances
                    .entry((room.label, level))
                    .or_insert(new_entrances)
                    .as_slice();
                for (i, entr1) in new_entrances.iter().enumerate() {
                    for entr2 in &new_entrances[i + 1..] {
                        
                    }
                }
            }
        }
        todo!()
    }

    fn get_tile(&self, mut room_lbl: u8, mut level: u8, mut pos: (u64, u64)) -> Option<Tile> {
        let size = self.rooms[0].mundane.rows() as u64;
        let mut scale = size.pow(level as u32 - 1);
        for _ in 0..level {
            let room_index = self.label_to_index[room_lbl as usize];
            let room = &self.rooms[room_index];
            if pos.0 / scale >= size || pos.1 / scale >= size {
                return None;
            }
            room_lbl = room.recursive[((pos.0 / scale) as usize, (pos.1 / scale) as usize)].0;
            pos = (pos.0 % scale, pos.1 % scale);
            scale /= size;
        }
        let room_index = self.label_to_index[room_lbl as usize];
        let room = &self.rooms[room_index];
        Some(room.mundane[(pos.0 as usize, pos.1 as usize)])
    }
}

impl FromStr for Input {
    type Err = RoomError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut label_to_index = vec![0; 128];
        let mut rooms = s
            .split("\n\n\n")
            .map(str::parse)
            .collect::<Result<Vec<Room>, _>>()?;
        for (i, room) in rooms.iter().enumerate() {
            label_to_index[room.label as usize] = i;
        }
        Ok(Self {
            label_to_index,
            rooms,
        })
    }
}

impl Day for Solution {
    type Input = Input;
    type ParseError = RoomError;
    type Answer1 = u64;
    type Answer2 = u64;

    fn parse_input(input: String) -> Result<Self::Input, Self::ParseError> {
        input.parse()
    }

    fn part_one(input: &Self::Input) -> Result<Self::Answer1, String> {
        input
            .find_full_path()
            .ok_or_else(|| "Could not find a path".to_string())
    }

    fn part_two(input: &Self::Input) -> Result<Self::Answer2, String> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "Room \"T\":\n\n92tt9\n2929t\nTTt2T\nttt29\n99t9t\n\n##.##\n##..#\n..#..\n#...#\n##.##\n\n\nRoom \"t\":\n\nt9tt9\n9t2tt\nt9t9t\ntt22t\n9tt29\n\n##.##\n##..#\n..#..\n#..##\n##.##\n\n\nRoom \"9\":\n\n92229\nttt9t\nt2ttt\nt9t29\n9tt9t\n\n##.##\n###.#\n..#..\n#.###\n##.##\n\n\nRoom \"2\":\n\n92299\n222t2\n222t2\n9t222\n29229\n\n##.##\n#..##\n..#..\n##..#\n##.##";

    #[test]
    fn test_parse_example() {
        let parsed = Solution::parse_input(EXAMPLE.to_string()).unwrap();
        assert_eq!(parsed.rooms.len(), 4);
        assert_eq!(parsed.label_to_index[b'T' as usize], 0);
        assert_eq!(parsed.label_to_index[b't' as usize], 1);
        assert_eq!(parsed.label_to_index[b'9' as usize], 2);
        assert_eq!(parsed.label_to_index[b'2' as usize], 3);
    }

    #[test]
    fn test_part_one_example() {
        let parsed = Solution::parse_input(EXAMPLE.to_string()).unwrap();
        let result = Solution::part_one(&parsed).unwrap();
        assert_eq!(result, 19_472_200);
    }
}
