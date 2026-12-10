use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::hash::Hash;

pub fn bfs<T, F, N, S>(start: T, mut get_neighbors: F, mut save_distance: S)
where
    T: Hash + Eq + Copy,
    F: FnMut(T) -> N,
    N: IntoIterator<Item = T>,
    S: FnMut(T, usize),
{
    let mut closed = HashSet::<T>::new();
    let mut edge = Vec::new();
    let mut pending = vec![start];
    let mut dist = 0;
    while !pending.is_empty() {
        closed.extend(edge.drain(..));
        (edge, pending) = (pending, edge);
        for &node in &edge {
            save_distance(node, dist);
            for neighor in get_neighbors(node) {
                if closed.contains(&neighor)
                    || edge.contains(&neighor)
                    || pending.contains(&neighor)
                {
                    continue;
                }
                pending.push(neighor);
            }
        }
        dist += 1;
    }
}

#[derive(Copy, Clone)]
struct State<T> {
    f_score: u32,
    g_score: u32,
    position: T,
}

impl<T> Ord for State<T> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        (self.f_score, self.g_score).cmp(&(other.f_score, other.g_score))
    }
}

impl<T> PartialOrd for State<T> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl<T> Eq for State<T> {}

impl<T> PartialEq for State<T> {
    fn eq(&self, other: &Self) -> bool {
        (self.f_score, self.g_score).eq(&(other.f_score, other.g_score))
    }
}

pub fn astar<N, F, I, H>(start: N, goal: N, mut get_neighbors: F, mut heuristic: H) -> Option<u32>
where
    N: Eq + Hash + Clone,
    F: FnMut(&N) -> I,
    I: IntoIterator<Item = N>,
    H: FnMut(&N, &N) -> u32,
{
    let mut open_set = BinaryHeap::new();
    let mut g_scores: HashMap<N, u32> = HashMap::new();

    g_scores.insert(start.clone(), 0);
    open_set.push(Reverse(State {
        f_score: heuristic(&start, &goal),
        g_score: 0,
        position: start,
    }));

    while let Some(Reverse(current)) = open_set.pop() {
        if current.position == goal {
            return Some(current.g_score);
        }

        if current.g_score > *g_scores.get(&current.position).unwrap_or(&u32::MAX) {
            continue;
        }

        // Only passable neighbors are returned by the callback
        for next in get_neighbors(&current.position) {
            let tentative_g = current.g_score + 1;
            if tentative_g < *g_scores.get(&next).unwrap_or(&u32::MAX) {
                g_scores.insert(next.clone(), tentative_g);
                open_set.push(Reverse(State {
                    f_score: tentative_g + heuristic(&next, &goal),
                    g_score: tentative_g,
                    position: next,
                }));
            }
        }
    }

    None
}
