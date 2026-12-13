use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::hash::Hash;

pub fn bfs<T, F, N, S>(start: T, mut get_neighbors: F, mut save_distance: S)
where
    T: Hash + Eq,
    F: FnMut(&T) -> N,
    N: IntoIterator<Item = T>,
    S: FnMut(&T, u32),
{
    let mut closed = HashSet::<T>::new();
    let mut edge = Vec::new();
    let mut pending = vec![start];
    let mut dist = 0;
    while !pending.is_empty() {
        closed.extend(edge.drain(..));
        (edge, pending) = (pending, edge);
        for node in &edge {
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
    f_score: u64,
    g_score: u64,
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

pub fn astar<N, FG, FN, FNI, FH>(
    start: N,
    is_goal: FG,
    get_neighbors: FN,
    heuristic: FH,
) -> Option<u64>
where
    N: Eq + Hash + Clone,
    FG: Fn(&N) -> bool,
    FN: FnMut(&N) -> FNI,
    FNI: IntoIterator<Item = (N, u64)>,
    FH: FnMut(&N) -> u64,
{
    astar_multiple(&[start], is_goal, get_neighbors, heuristic)
}

pub fn astar_multiple<N, FG, FN, FNI, FH>(
    starts: &[N],
    is_goal: FG,
    mut get_neighbors: FN,
    mut heuristic: FH,
) -> Option<u64>
where
    N: Eq + Hash + Clone,
    FG: Fn(&N) -> bool,
    FN: FnMut(&N) -> FNI,
    FNI: IntoIterator<Item = (N, u64)>,
    FH: FnMut(&N) -> u64,
{
    let mut open_set = BinaryHeap::new();
    let mut g_scores: HashMap<N, u64> = HashMap::new();

    for start in starts {
        g_scores.insert(start.clone(), 0);
        open_set.push(Reverse(State {
            f_score: heuristic(&start.clone()),
            g_score: 0,
            position: start.clone(),
        }));
    }

    while let Some(Reverse(current)) = open_set.pop() {
        if is_goal(&current.position) {
            return Some(current.g_score);
        }

        if current.g_score > *g_scores.get(&current.position).unwrap_or(&u64::MAX) {
            continue;
        }

        // Only passable neighbors are returned by the callback
        for (next, cost) in get_neighbors(&current.position) {
            let tentative_g = current.g_score + cost;
            if g_scores.get(&next).is_none_or(|&g| tentative_g < g) {
                g_scores.insert(next.clone(), tentative_g);
                open_set.push(Reverse(State {
                    f_score: tentative_g + heuristic(&next),
                    g_score: tentative_g,
                    position: next,
                }));
            }
        }
    }

    None
}
