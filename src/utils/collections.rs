use std::ops::{Index, IndexMut};
use std::str::FromStr;

#[derive(Debug, Clone)]
pub struct Grid<T> {
    data: Vec<T>,
    cols: usize,
    rows: usize,
}

impl<T> Grid<T> {
    pub fn new(cols: usize, rows: usize) -> Self
    where
        T: Default,
    {
        Self {
            data: (0..rows * cols).map(|_| Default::default()).collect(),
            cols,
            rows,
        }
    }

    pub fn rows(&self) -> usize {
        self.rows
    }
    pub fn cols(&self) -> usize {
        self.cols
    }

    pub fn map<F, Tnew>(&self, mut proj: F) -> Grid<Tnew>
    where
        F: FnMut(usize, usize, &T) -> Tnew,
    {
        let mut result = Vec::with_capacity(self.data.len());
        for (y, row) in self.data.chunks(self.cols).enumerate() {
            for (x, tile) in row.iter().enumerate() {
                result.push(proj(x, y, tile));
            }
        }
        Grid {
            data: result,
            cols: self.cols,
            rows: self.rows,
        }
    }

    pub fn iter_rows(&self) -> impl Iterator<Item = &[T]> {
        self.data.chunks(self.cols)
    }
}

impl<T> Index<(usize, usize)> for Grid<T> {
    type Output = T;

    fn index(&self, (row, col): (usize, usize)) -> &Self::Output {
        assert!(col < self.cols);
        assert!(row < self.rows);
        &self.data[row * self.cols + col]
    }
}

impl<T> IndexMut<(usize, usize)> for Grid<T> {
    fn index_mut(&mut self, (row, col): (usize, usize)) -> &mut Self::Output {
        assert!(col < self.cols);
        assert!(row < self.rows);
        &mut self.data[row * self.cols + col]
    }
}

#[derive(Debug, Clone, thiserror::Error)]
pub enum GridError<T> {
    #[error("Irregular size")]
    SizeError,
    #[error(transparent)]
    TileError(#[from] T),
}

impl<T> FromStr for Grid<T>
where
    T: TryFrom<u8>,
{
    type Err = GridError<T::Error>;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let cols = s.lines().next().unwrap().len();
        let mut rows = 0;
        let mut data = Vec::with_capacity(cols * cols); // Assume square
        for line in s.lines() {
            if line.len() != cols {
                return Err(GridError::SizeError);
            }
            rows += 1;
            for ch in line.bytes() {
                data.push(ch.try_into()?);
            }
        }
        Ok(Self { data, rows, cols })
    }
}

impl<T> std::fmt::Display for Grid<T>
where
    T: std::fmt::Display,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in self.iter_rows() {
            for tile in row {
                write!(f, "{tile}")?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy)]
struct UFNode {
    parent: usize,
    size: usize,
}

#[derive(Debug, Clone)]
pub struct UnionFind {
    nodes: Vec<UFNode>,
    root_count: usize,
}

impl UnionFind {
    pub fn new(size: usize) -> Self {
        Self {
            nodes: (0..size).map(|parent| UFNode { parent, size: 1 }).collect(),
            root_count: size,
        }
    }

    pub fn find_root(&mut self, mut node: usize) -> usize {
        let mut parent = self.nodes[node].parent;
        while node != parent {
            let grand_parent = self.nodes[parent].parent;
            self.nodes[node].parent = grand_parent;
            parent = self.nodes[node].parent;
        }
        node
    }

    pub fn union(&mut self, node1: usize, node2: usize) -> bool {
        let mut node1 = self.find_root(node1);
        let mut node2 = self.find_root(node2);
        if node1 == node2 {
            return false;
        }
        if self.nodes[node1].size < self.nodes[node2].size {
            (node1, node2) = (node2, node1);
        }
        self.nodes[node2].parent = node1;
        self.nodes[node1].size += self.nodes[node2].size;
        self.root_count -= 1;
        true
    }
}
