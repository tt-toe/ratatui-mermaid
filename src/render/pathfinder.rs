use std::collections::{BinaryHeap, HashMap};
use std::cmp::Reverse;

use super::types::DrawingCoord;

/// Find a path from `start` to `end` on the character canvas using A*.
/// `occupied` is a set of (x, y) positions that are blocked (node interiors),
/// except the destination itself.
pub fn find_path(
    start: DrawingCoord,
    end: DrawingCoord,
    canvas_w: usize,
    canvas_h: usize,
    occupied: &HashMap<(usize, usize), bool>,
) -> Vec<DrawingCoord> {
    if start == end {
        return vec![start];
    }

    // Priority queue: (cost, position, prev_direction)
    // We use Reverse for min-heap
    let mut heap: BinaryHeap<Reverse<(usize, usize, usize, Option<Dir>)>> = BinaryHeap::new();
    // best_cost[x][y] = minimum cost to reach (x, y)
    let mut best_cost: HashMap<(usize, usize), usize> = HashMap::new();
    // parent[pos] = (parent_pos, direction_taken)
    let mut parent: HashMap<(usize, usize), ((usize, usize), Dir)> = HashMap::new();

    let start_key = (start.x, start.y);
    best_cost.insert(start_key, 0);
    heap.push(Reverse((heuristic(start, end), 0, encode(start), None)));

    while let Some(Reverse((_, cost, pos_enc, prev_dir))) = heap.pop() {
        let pos = decode(pos_enc);

        if pos == (end.x, end.y) {
            return reconstruct_path(&parent, start_key, pos);
        }

        let current_cost = best_cost.get(&pos).copied().unwrap_or(usize::MAX);
        if cost > current_cost {
            continue;
        }

        // Explore 4 neighbors
        for dir in &[Dir::Up, Dir::Down, Dir::Left, Dir::Right] {
            let Some((nx, ny)) = dir.step(pos.0, pos.1, canvas_w, canvas_h) else { continue };
            let neighbor = (nx, ny);

            // Block occupied cells (not the destination)
            if neighbor != (end.x, end.y) && occupied.get(&neighbor).copied().unwrap_or(false) {
                continue;
            }

            // Corner penalty: +1 if direction changes
            let corner_cost: usize = if prev_dir.map(|d| d != *dir).unwrap_or(false) { 1 } else { 0 };
            let new_cost = cost + 1 + corner_cost;

            if new_cost < best_cost.get(&neighbor).copied().unwrap_or(usize::MAX) {
                best_cost.insert(neighbor, new_cost);
                parent.insert(neighbor, (pos, *dir));
                let priority = new_cost + heuristic(DrawingCoord { x: nx, y: ny }, end);
                heap.push(Reverse((priority, new_cost, encode_xy(nx, ny), Some(*dir))));
            }
        }
    }

    // No path found — return direct line
    vec![start, end]
}

fn heuristic(a: DrawingCoord, b: DrawingCoord) -> usize {
    let dx = (a.x as isize - b.x as isize).unsigned_abs();
    let dy = (a.y as isize - b.y as isize).unsigned_abs();
    dx + dy
}

fn encode(c: DrawingCoord) -> usize {
    c.x * 100_000 + c.y
}

fn encode_xy(x: usize, y: usize) -> usize {
    x * 100_000 + y
}

fn decode(v: usize) -> (usize, usize) {
    (v / 100_000, v % 100_000)
}

fn reconstruct_path(
    parent: &HashMap<(usize, usize), ((usize, usize), Dir)>,
    start: (usize, usize),
    end: (usize, usize),
) -> Vec<DrawingCoord> {
    let mut path = Vec::new();
    let mut current = end;

    loop {
        path.push(DrawingCoord { x: current.0, y: current.1 });
        if current == start {
            break;
        }
        if let Some(&(prev, _)) = parent.get(&current) {
            current = prev;
        } else {
            break;
        }
    }

    path.reverse();
    merge_path(path)
}

/// Remove collinear intermediate points from a path
pub fn merge_path(path: Vec<DrawingCoord>) -> Vec<DrawingCoord> {
    if path.len() <= 2 {
        return path;
    }

    let mut result = vec![path[0]];
    let mut i = 1;

    while i < path.len() - 1 {
        let prev = result.last().unwrap();
        let curr = path[i];
        let next = path[i + 1];

        // Check if prev, curr, next are collinear
        let same_row = prev.y == curr.y && curr.y == next.y;
        let same_col = prev.x == curr.x && curr.x == next.x;

        if !same_row && !same_col {
            result.push(curr);
        }
        i += 1;
    }

    result.push(*path.last().unwrap());
    result
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    fn step(&self, x: usize, y: usize, max_w: usize, max_h: usize) -> Option<(usize, usize)> {
        match self {
            Dir::Up => if y > 0 { Some((x, y - 1)) } else { None },
            Dir::Down => if y + 1 < max_h { Some((x, y + 1)) } else { None },
            Dir::Left => if x > 0 { Some((x - 1, y)) } else { None },
            Dir::Right => if x + 1 < max_w { Some((x + 1, y)) } else { None },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_path() {
        let occupied = HashMap::new();
        let path = find_path(
            DrawingCoord { x: 0, y: 0 },
            DrawingCoord { x: 5, y: 0 },
            20, 20,
            &occupied,
        );
        // Should be a straight horizontal line
        assert!(!path.is_empty());
        assert_eq!(path[0], DrawingCoord { x: 0, y: 0 });
        assert_eq!(*path.last().unwrap(), DrawingCoord { x: 5, y: 0 });
    }

    #[test]
    fn test_merge_collinear() {
        let path = vec![
            DrawingCoord { x: 0, y: 0 },
            DrawingCoord { x: 1, y: 0 },
            DrawingCoord { x: 2, y: 0 },
            DrawingCoord { x: 2, y: 1 },
        ];
        let merged = merge_path(path);
        assert_eq!(merged.len(), 3); // (0,0), (2,0), (2,1)
    }
}
