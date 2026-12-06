use crate::Day;
use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet};
use std::fmt::Display;
use std::num::ParseIntError;
use std::ops::{Add, Div, Mul, Sub};
use std::str::FromStr;
use thiserror::Error;

pub struct Solution;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Vec2 {
    x: i16,
    y: i16,
}

impl Vec2 {
    const fn new(x: i16, y: i16) -> Self {
        Self { x, y }
    }

    const fn from_unsigned(x: u16, y: u16) -> Self {
        Self::new(x.cast_signed(), y.cast_signed())
    }

    const fn cross(self, v: Self) -> i16 {
        self.x * v.y - self.y * v.x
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

impl Mul<i16> for Vec2 {
    type Output = Self;

    fn mul(mut self, rhs: i16) -> Self::Output {
        self.x *= rhs;
        self.y *= rhs;
        self
    }
}

impl Div<i16> for Vec2 {
    type Output = Self;

    fn div(mut self, rhs: i16) -> Self::Output {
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

#[derive(Debug, Clone)]
pub struct Node {
    id: u16,
    pos: Option<Vec2>,
    neighbors: Vec<usize>,
}

impl Node {
    fn new(id: u16) -> Self {
        Self {
            id,
            pos: None,
            neighbors: Vec::with_capacity(4),
        }
    }

    pub fn degree(&self) -> usize {
        self.neighbors.len()
    }
}

#[derive(Debug, Clone)]
pub struct Graph {
    lookup: HashMap<u16, usize>,
    nodes: Vec<Node>,
    node_pos: [Vec2; 3],
    target_node_id: u16,
}

impl Graph {
    pub fn new() -> Self {
        Self {
            lookup: HashMap::new(),
            nodes: Vec::new(),
            node_pos: [Vec2::new(47, 30), Vec2::new(29, 59), Vec2::new(56, 35)],
            target_node_id: 2026,
        }
    }

    pub fn node(&self, id: u16) -> Option<&Node> {
        let &index = self.lookup.get(&id)?;
        Some(&self.nodes[index])
    }

    pub fn node_mut(&mut self, id: u16) -> Option<&mut Node> {
        let &index = self.lookup.get(&id)?;
        Some(&mut self.nodes[index])
    }

    pub fn neighbors(&self, id: u16) -> Option<impl Iterator<Item = u16>> {
        let node = self.node(id)?;
        Some(node.neighbors.iter().map(|&index| self.nodes[index].id))
    }

    pub fn degree(&self, id: u16) -> Option<usize> {
        let node = self.node(id)?;
        Some(node.degree())
    }

    pub fn get_nodes(&self) -> impl IntoIterator<Item = &Node> {
        &self.nodes
    }

    pub fn get_or_create_node(&mut self, id: u16) -> usize {
        match self.lookup.entry(id) {
            Entry::Occupied(o) => *o.get(),
            Entry::Vacant(v) => {
                let new_node = Node::new(id);
                let new_index = self.nodes.len();
                self.nodes.push(new_node);
                v.insert(new_index);
                new_index
            }
        }
    }

    pub fn connect(&mut self, left_id: u16, right_id: u16) {
        let left_index = self.get_or_create_node(left_id);
        let right_index = self.get_or_create_node(right_id);
        self.nodes[left_index].neighbors.push(right_index);
        self.nodes[right_index].neighbors.push(left_index);
    }
}

#[derive(Debug, Clone, Error)]
pub enum ParseError {
    #[error("Syntax error")]
    SyntaxError,
    #[error(transparent)]
    InvalidNumber(#[from] ParseIntError),
}

impl FromStr for Graph {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut graph = Graph::new();
        for line in s.lines() {
            let (left, rights) = line.split_once("-").ok_or(ParseError::SyntaxError)?;
            let left_id = left.parse()?;
            for right in rights.split(",") {
                let right_id = right.parse()?;
                graph.connect(left_id, right_id);
            }
        }
        Ok(graph)
    }
}

impl Day for Solution {
    type Input = Graph;
    type ParseError = ParseError;
    type Answer1 = u16;
    type Answer2 = Vec2;

    fn parse_input(input: String) -> Result<Self::Input, Self::ParseError> {
        input.parse()
    }

    fn part_one(input: &Self::Input) -> Result<Self::Answer1, String> {
        let mut closed = HashSet::new();
        let mut edge = HashSet::new();
        let mut pending = HashSet::new();
        for node in input.get_nodes() {
            if node.degree() < 4 {
                pending.insert(node.id);
            }
        }
        while !pending.is_empty() {
            closed.extend(edge.drain()); // union_with + clear
            (edge, pending) = (pending, edge);
            for &id in edge.iter() {
                for neighbor in input
                    .neighbors(id)
                    .ok_or_else(|| format!("Could not find node {id}"))?
                {
                    if closed.contains(&neighbor) || edge.contains(&neighbor) {
                        continue;
                    }
                    pending.insert(neighbor);
                }
            }
        }
        edge.iter()
            .next()
            .copied()
            .ok_or_else(|| "No center found".to_string())
    }

    fn part_two(input: &Self::Input) -> Result<Self::Answer2, String> {
        let mut graph = input.clone();
        let mut closed = HashSet::new();
        let mut pending = Vec::new();
        let mut edge = Vec::new();
        let mut diagonal_index = 0;
        // pick any corner (degree 2) to start
        for node in graph.get_nodes() {
            if node.degree() == 2 {
                pending.push(node.id);
                break;
            }
        }
        if pending.is_empty() {
            return Err("Could not find a corner node to start with".to_string());
        }
        while !pending.is_empty() {
            closed.extend(edge.drain(..)); // union_with + clear
            (edge, pending) = (pending, edge);
            let first = edge
                .first()
                .copied()
                .expect("We just checked that this is not empty");

            // position of first node in diagonal
            let y = (diagonal_index - (edge.len() as u16 - 1)) / 2;
            graph
                .node_mut(first)
                .ok_or_else(|| format!("Could not find node {first}"))?
                .pos = Some(Vec2::from_unsigned(diagonal_index - y, y));

            // start with the edge or corner node for the first node,
            // for the first diagonal, pick an order of the neighbors from the first node
            let neighbors: Vec<_> = graph
                .neighbors(first)
                .ok_or_else(|| format!("Could not find neighbors of node {first}"))?
                .filter(|&id| !closed.contains(&id))
                .collect();
            if neighbors.is_empty() {
                // Last diagonal has no neighbors we haven't alreayd visited. We can stop.
                break;
            }
            let mut prev_pedning = neighbors
                .iter()
                .copied()
                .find(|&id| matches!(graph.degree(id), Some(2 | 3)))
                .ok_or_else(|| {
                    format!("Could not find edge or corner neighbor of node {first} (#1)")
                })?;
            pending.push(prev_pedning);
            if neighbors.len() > 1 {
                // Increasing diagonal has two neighbors of the first node.
                let next_pending = neighbors
                    .iter()
                    .copied()
                    .find(|&id| id != prev_pedning)
                    .ok_or_else(|| {
                        format!("Could not find edge or corner neighbor of node {first} (#2)")
                    })?;
                pending.push(next_pending);
                prev_pedning = next_pending;
            } // else: Decreasing diagonla has only one neighbor, which we have already handeled

            // walk the diagonal in order,
            for (&edge_node, offset) in edge[1..].iter().zip(1..) {
                // calculate position of node
                let y = (diagonal_index - (edge.len() as u16 - 1)) / 2 + offset;
                graph
                    .node_mut(edge_node)
                    .ok_or_else(|| format!("Could not find node {first} (#3)"))?
                    .pos = Some(Vec2::from_unsigned(diagonal_index - y, y));

                // and build the next diagonal
                let neighbors: Vec<_> = graph
                    .neighbors(edge_node)
                    .ok_or_else(|| format!("Could not find neighbors of node {edge_node} (#4)"))?
                    .filter(|&id| !closed.contains(&id) && id != prev_pedning)
                    .collect();
                let Some(next_pending) = neighbors.iter().copied().next() else {
                    // End of a decreasing diagonal. We can go to the next diagonal
                    break;
                };
                pending.push(next_pending);
                prev_pedning = next_pending;
            }
            diagonal_index += 1;
        }
        // determine the linear transformation to put nodes 1, 2, 3 in specified positons
        let mut grid_positions = [Vec2::new(0, 0); 3];
        for (id, pos) in [1, 2, 3].into_iter().zip(&mut grid_positions) {
            *pos = graph
                .node(id)
                .ok_or_else(|| format!("Could not find node {id}"))?
                .pos
                .ok_or_else(|| format!("Node {id} has no position"))?;
        }

        // project the target node into the new coordinate system
        let target = graph
            .node(graph.target_node_id)
            .ok_or_else(|| format!("Could not find node {}", graph.target_node_id))?
            .pos
            .ok_or_else(|| format!("Node {} has no position", graph.target_node_id))?;
        let direction1 = grid_positions[1] - grid_positions[0];
        let direction2 = grid_positions[2] - grid_positions[0];
        let target_direction = target - grid_positions[0];
        let determinant = direction1.cross(direction2);
        let target_offset_1 = target_direction.cross(direction2);
        let target_offset_2 = direction1.cross(target_direction);
        let result = (graph.node_pos[0] * determinant
            + (graph.node_pos[1] - graph.node_pos[0]) * target_offset_1
            + (graph.node_pos[2] - graph.node_pos[0]) * target_offset_2)
            / determinant;
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_1: &str = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";

    #[test]
    fn test_parse_example() {
        const CORNERS: [u16; 4] = [4, 2, 3, 7];
        const EDGES: [u16; 4] = [9, 1, 5, 8];
        const CENTERS: [u16; 1] = [6];
        let parsed = Solution::parse_input(EXAMPLE_1.to_string()).unwrap();
        for corner in CORNERS {
            if let Some(node) = parsed.node(corner) {
                assert_eq!(node.degree(), 2, "Node {corner} is a corner");
            } else {
                panic!("Corner node {corner} is not found");
            }
        }
        for edge in EDGES {
            if let Some(node) = parsed.node(edge) {
                assert_eq!(node.degree(), 3, "Node {edge} is an edge");
            } else {
                panic!("Edge node {edge} is not found");
            }
        }
        for center in CENTERS {
            if let Some(node) = parsed.node(center) {
                assert_eq!(node.degree(), 4, "Node {center} is a center");
            } else {
                panic!("Center node {center} is not found");
            }
        }
    }

    #[test]
    fn test_part_1_example() {
        const EXPECTED: u16 = 6;
        let parsed = Solution::parse_input(EXAMPLE_1.to_string()).unwrap();
        let actual = Solution::part_one(&parsed).unwrap();
        assert_eq!(EXPECTED, actual);
    }

    #[test]
    fn test_part_2_example() {
        println!("4--9--2\n|..|..|\n1--6--5\n|..|..|\n3--8--7");
        const EXPECTED: Vec2 = Vec2::new(12, 22);
        let mut parsed = Solution::parse_input(EXAMPLE_1.to_string()).unwrap();
        parsed.node_pos = [Vec2::new(11, 20), Vec2::new(10, 22), Vec2::new(12, 20)];
        parsed.target_node_id = 7;
        let actual = Solution::part_two(&parsed).unwrap();
        assert_eq!(EXPECTED, actual);
    }
}
