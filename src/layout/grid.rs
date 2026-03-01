use std::collections::{HashMap, HashSet, VecDeque};

use crate::parser::types::MermaidGraph;
use crate::render::types::{AsciiConfig, AsciiGraph, AsciiNode, AsciiEdge, DrawingCoord, GridCoord};

/// Place all nodes on a grid and compute drawing coordinates
pub fn layout(graph: &MermaidGraph, config: &AsciiConfig) -> AsciiGraph {
    let direction = graph.direction;
    let nodes: Vec<AsciiNode> = graph
        .nodes
        .iter()
        .map(|n| AsciiNode {
            id: n.id.clone(),
            label: n.label.clone(),
            shape: n.shape,
            grid: GridCoord { col: 0, row: 0 },
            draw: DrawingCoord { x: 0, y: 0 },
            draw_w: 0,
            draw_h: 0,
            classes: n.classes.clone(),
        })
        .collect();

    let edges: Vec<AsciiEdge> = graph
        .edges
        .iter()
        .map(|e| AsciiEdge {
            from: e.from.clone(),
            to: e.to.clone(),
            label: e.label.clone(),
            style: e.style,
            arrow_end: e.arrow_end,
            path: Vec::new(),
        })
        .collect();

    let mut ag = AsciiGraph {
        direction,
        nodes,
        edges,
        config: config.clone(),
        col_widths: Vec::new(),
        row_heights: Vec::new(),
    };

    place_nodes(&mut ag, graph);
    compute_dimensions(&mut ag, config);
    compute_drawing_coords(&mut ag);

    ag
}

/// Grid step between adjacent node blocks (3 cells for node + 2 gap cells for routing)
const GRID_STEP: i32 = 5;

/// Place nodes on the logical grid using hierarchical BFS
fn place_nodes(ag: &mut AsciiGraph, graph: &MermaidGraph) {
    let n = ag.nodes.len();
    if n == 0 {
        return;
    }

    // Build adjacency: id -> index
    let id_to_idx: HashMap<String, usize> = ag
        .nodes
        .iter()
        .enumerate()
        .map(|(i, node)| (node.id.clone(), i))
        .collect();

    // Compute in-degree for each node
    let mut in_degree = vec![0usize; n];
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); n]; // adjacency list from -> [to]

    for edge in &graph.edges {
        if let (Some(&fi), Some(&ti)) = (id_to_idx.get(&edge.from), id_to_idx.get(&edge.to)) {
            if fi != ti {
                in_degree[ti] += 1;
                adj[fi].push(ti);
            }
        }
    }

    // occupied set of (col, row) grid positions (each node needs 3x3)
    let mut occupied: HashSet<(i32, i32)> = HashSet::new();

    // Grid position assigned to each node
    let mut grid_pos: Vec<Option<GridCoord>> = vec![None; n];

    // BFS from roots
    let mut queue: VecDeque<usize> = VecDeque::new();
    let mut visited = vec![false; n];

    // Find roots (in-degree 0)
    let roots: Vec<usize> = (0..n).filter(|&i| in_degree[i] == 0).collect();

    let is_lr = ag.direction.is_horizontal();

    // Place roots at column/row 0, spaced apart
    let mut root_offset = 0i32;
    for &r in &roots {
        let (col, row) = if is_lr {
            (0, root_offset)
        } else {
            (root_offset, 0)
        };
        let placed = find_free_spot(&occupied, col, row, is_lr);
        place_node(&mut grid_pos, &mut occupied, r, placed.0, placed.1);
        queue.push_back(r);
        visited[r] = true;
        root_offset += GRID_STEP;
    }

    // BFS to place children
    while let Some(idx) = queue.pop_front() {
        let parent_pos = grid_pos[idx].unwrap();
        let mut child_offset = 0i32;

        for &child_idx in &adj[idx].clone() {
            if grid_pos[child_idx].is_some() {
                continue;
            }

            // Child goes one step further in the primary direction
            let (col, row) = if is_lr {
                (parent_pos.col as i32 + GRID_STEP, parent_pos.row as i32 + child_offset)
            } else {
                (parent_pos.col as i32 + child_offset, parent_pos.row as i32 + GRID_STEP)
            };

            let placed = find_free_spot(&occupied, col, row, is_lr);
            place_node(&mut grid_pos, &mut occupied, child_idx, placed.0, placed.1);
            child_offset += GRID_STEP;

            if !visited[child_idx] {
                visited[child_idx] = true;
                queue.push_back(child_idx);
            }
        }
    }

    // Handle disconnected nodes not reachable from roots (place after BFS)
    for i in 0..n {
        if !visited[i] && grid_pos[i].is_none() {
            let (col, row) = if is_lr {
                (0, root_offset)
            } else {
                (root_offset, 0)
            };
            let placed = find_free_spot(&occupied, col, row, is_lr);
            place_node(&mut grid_pos, &mut occupied, i, placed.0, placed.1);
            visited[i] = true;
            root_offset += GRID_STEP;
        }
    }

    // Apply grid positions to nodes
    for (i, node) in ag.nodes.iter_mut().enumerate() {
        node.grid = grid_pos[i].unwrap_or(GridCoord { col: 0, row: 0 });
    }
}

/// Find a free 3×3 spot starting at (col, row), shifting perpendicular if needed
fn find_free_spot(occupied: &HashSet<(i32, i32)>, col: i32, row: i32, is_lr: bool) -> (i32, i32) {
    let mut offset = 0i32;
    loop {
        let (c, r) = if is_lr {
            (col, row + offset)
        } else {
            (col + offset, row)
        };

        // Check if the 3×3 block is free
        let mut free = true;
        'outer: for dc in 0..3 {
            for dr in 0..3 {
                if occupied.contains(&(c + dc, r + dr)) {
                    free = false;
                    break 'outer;
                }
            }
        }

        if free {
            return (c, r);
        }

        // Alternate shifting: +GRID_STEP, -GRID_STEP, +2*GRID_STEP, -2*GRID_STEP ...
        if offset >= 0 {
            offset = -(offset + GRID_STEP);
        } else {
            offset = -offset + GRID_STEP;
        }

        // Safety limit
        if offset.abs() > 1000 {
            return (c, r);
        }
    }
}

/// Reserve a 3×3 block and record the grid position
fn place_node(
    grid_pos: &mut Vec<Option<GridCoord>>,
    occupied: &mut HashSet<(i32, i32)>,
    idx: usize,
    col: i32,
    row: i32,
) {
    grid_pos[idx] = Some(GridCoord {
        col: col as usize,
        row: row as usize,
    });
    for dc in 0..3i32 {
        for dr in 0..3i32 {
            occupied.insert((col + dc, row + dr));
        }
    }
}

/// Compute column widths and row heights based on node label sizes
fn compute_dimensions(ag: &mut AsciiGraph, config: &AsciiConfig) {
    // Find max col and max row
    let max_col = ag.nodes.iter().map(|n| n.grid.col).max().unwrap_or(0);
    let max_row = ag.nodes.iter().map(|n| n.grid.row).max().unwrap_or(0);

    let num_cols = max_col + 3; // +3 for the 3-wide block
    let num_rows = max_row + 3;

    let mut col_widths = vec![config.min_node_width; num_cols];
    let mut row_heights = vec![config.min_node_height; num_rows];

    for node in &ag.nodes {
        let label_w = node.label.lines()
            .map(|l| {
                if config.cjk_wide {
                    unicode_width::UnicodeWidthStr::width_cjk(l)
                } else {
                    unicode_width::UnicodeWidthStr::width(l)
                }
            })
            .max()
            .unwrap_or(0);
        let label_h = node.label.lines().count();

        // Content width = label + padding * 2
        let content_w = label_w + config.padding_x * 2;
        let content_h = label_h + config.padding_y * 2;

        // This node occupies columns [grid.col .. grid.col+2] and rows [grid.row .. grid.row+2]
        // The content cell is the center (grid.col+1, grid.row+1)
        let center_col = node.grid.col + 1;
        let center_row = node.grid.row + 1;

        if center_col < col_widths.len() {
            col_widths[center_col] = col_widths[center_col].max(content_w);
        }
        if center_row < row_heights.len() {
            row_heights[center_row] = row_heights[center_row].max(content_h);
        }
    }

    ag.col_widths = col_widths;
    ag.row_heights = row_heights;
}

/// Canvas margin so that nodes never start at x=0/y=0.
/// This leaves room for external edge connection points (one cell outside node border).
const CANVAS_OFFSET: usize = 2;

/// Convert grid coordinates to character-level drawing coordinates
fn compute_drawing_coords(ag: &mut AsciiGraph) {
    // Prefix sums of column widths and row heights, starting at CANVAS_OFFSET
    // so all nodes have x >= CANVAS_OFFSET and y >= CANVAS_OFFSET,
    // allowing connection points at x-1 / y-1 (one cell outside the border).
    let col_starts: Vec<usize> = std::iter::once(CANVAS_OFFSET)
        .chain(ag.col_widths.iter().scan(CANVAS_OFFSET, |acc, &w| {
            *acc += w;
            Some(*acc)
        }))
        .collect();

    let row_starts: Vec<usize> = std::iter::once(CANVAS_OFFSET)
        .chain(ag.row_heights.iter().scan(CANVAS_OFFSET, |acc, &h| {
            *acc += h;
            Some(*acc)
        }))
        .collect();

    for node in &mut ag.nodes {
        let gc = node.grid;
        node.draw = DrawingCoord {
            x: col_starts.get(gc.col).copied().unwrap_or(0),
            y: row_starts.get(gc.row).copied().unwrap_or(0),
        };

        // Width = sum of the 3 columns in this node's block
        let w: usize = (gc.col..gc.col + 3)
            .filter_map(|c| ag.col_widths.get(c))
            .sum();
        let h: usize = (gc.row..gc.row + 3)
            .filter_map(|r| ag.row_heights.get(r))
            .sum();

        node.draw_w = w;
        node.draw_h = h;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse;
    use crate::render::types::AsciiConfig;

    #[test]
    fn test_layout_simple() {
        let graph = parse("flowchart TD\n    A[Start] --> B[End]").unwrap();
        let config = AsciiConfig::default();
        let ag = layout(&graph, &config);
        assert_eq!(ag.nodes.len(), 2);
        // A should be above B in TD layout
        let a = ag.nodes.iter().find(|n| n.id == "A").unwrap();
        let b = ag.nodes.iter().find(|n| n.id == "B").unwrap();
        assert!(a.draw.y <= b.draw.y);
    }
}
