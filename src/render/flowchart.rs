use std::collections::HashMap;

use crate::parser::types::{ArrowType, EdgeStyle};
use super::canvas::*;
use super::draw::{connection_point, draw_node};
use super::pathfinder::find_path;
use super::types::{AsciiConfig, AsciiGraph, DrawingCoord};

/// Render an AsciiGraph to a multi-line string
pub fn render(ag: &mut AsciiGraph) -> String {
    // +8: 2 for canvas offset (CANVAS_OFFSET in grid.rs) + 6 for edge routing margin
    let w = ag.total_width() + 8;
    let h = ag.total_height() + 8;

    let mut canvas = mk_canvas(w, h);

    // 1. Draw all nodes
    for node in &ag.nodes {
        draw_node(&mut canvas, node, &ag.config);
    }

    // 2. Build occupied map (node interiors, not borders)
    let occupied = build_occupied_map(&ag.nodes);

    // 3. Route and draw edges
    let edges: Vec<_> = ag.edges.clone();
    for edge in &edges {
        draw_edge(&mut canvas, &edge.from, &edge.to, edge.label.as_deref(),
                  edge.style, edge.arrow_end, &ag.nodes, &occupied, &ag.config, w, h);
    }

    canvas_to_string(&canvas)
}

/// Build a map of occupied interior positions (inside node boxes, not borders)
fn build_occupied_map(nodes: &[super::types::AsciiNode]) -> HashMap<(usize, usize), bool> {
    let mut map = HashMap::new();
    for node in nodes {
        let x = node.draw.x;
        let y = node.draw.y;
        let w = node.draw_w;
        let h = node.draw_h;
        // Mark the entire bounding box including border
        for cx in x..x + w {
            for cy in y..y + h {
                map.insert((cx, cy), true);
            }
        }
    }
    map
}

/// Draw a single edge between two nodes
fn draw_edge(
    canvas: &mut Canvas,
    from_id: &str,
    to_id: &str,
    label: Option<&str>,
    style: EdgeStyle,
    arrow_end: ArrowType,
    nodes: &[super::types::AsciiNode],
    occupied: &HashMap<(usize, usize), bool>,
    config: &AsciiConfig,
    canvas_w: usize,
    canvas_h: usize,
) {
    let Some(from_node) = nodes.iter().find(|n| n.id == from_id) else { return };
    let Some(to_node) = nodes.iter().find(|n| n.id == to_id) else { return };

    // Determine best exit/entry directions based on relative positions
    let (exit_dir, entry_dir) = choose_directions(from_node, to_node);

    let start = DrawingCoord {
        x: connection_point(from_node, exit_dir).0,
        y: connection_point(from_node, exit_dir).1,
    };
    let end = DrawingCoord {
        x: connection_point(to_node, entry_dir).0,
        y: connection_point(to_node, entry_dir).1,
    };

    if start == end {
        return;
    }

    // Connection points are one cell OUTSIDE the node bbox,
    // so they are never in the occupied map — no removal needed.
    let path = find_path(start, end, canvas_w, canvas_h, occupied);

    if path.len() < 2 {
        return;
    }

    // Draw path segments (all as line characters; arrowhead added separately)
    let h_ch = config.edge_h(style);
    let v_ch = config.edge_v(style);

    for i in 0..path.len() - 1 {
        let a = path[i];
        let b = path[i + 1];

        if a.y == b.y {
            // Horizontal segment
            let (lx, rx) = if a.x <= b.x { (a.x, b.x) } else { (b.x, a.x) };
            for x in lx..=rx {
                set_char_merge(canvas, x, a.y, h_ch);
            }
        } else if a.x == b.x {
            // Vertical segment
            let (ty, by) = if a.y <= b.y { (a.y, b.y) } else { (b.y, a.y) };
            for y in ty..=by {
                set_char_merge(canvas, a.x, y, v_ch);
            }
        }
    }

    // Draw arrowhead at the destination (last path point).
    // The arrowhead direction is determined by entry_dir — the direction the edge
    // enters the destination node — regardless of which direction the path
    // last segment travels.
    if arrow_end == ArrowType::Arrow {
        let last = *path.last().unwrap();
        let arrow_ch = match entry_dir {
            0 => config.arrow_down(),   // entering from top → arrow points ▼ into node
            1 => config.arrow_left(),   // entering from right → arrow points ◀ into node
            2 => config.arrow_up(),     // entering from bottom → arrow points ▲ into node
            3 => config.arrow_right(),  // entering from left → arrow points ▶ into node
            _ => config.arrow_down(),
        };
        set_char(canvas, last.x, last.y, arrow_ch);
    }

    // Draw corner junctions where direction changes
    for i in 1..path.len() - 1 {
        let prev = path[i - 1];
        let curr = path[i];
        let next = path[i + 1];

        let corner = corner_char(prev, curr, next, config);
        if let Some(ch) = corner {
            set_char(canvas, curr.x, curr.y, ch);
        }
    }

    // Draw edge label if present
    if let Some(lbl) = label {
        let mid = path.len() / 2;
        if mid < path.len() {
            let mp = path[mid];
            // Determine label placement: beside the edge to avoid overwriting it.
            // For a vertical segment at mid, place label to the right.
            // For a horizontal segment, place label above.
            let (lx, ly) = if path.len() >= 2 {
                let prev = if mid > 0 { path[mid - 1] } else { path[0] };
                if prev.x == mp.x {
                    // Vertical segment: label goes one column to the right
                    (mp.x + 1, mp.y)
                } else {
                    // Horizontal segment: label goes one row above
                    (mp.x, mp.y.saturating_sub(1))
                }
            } else {
                (mp.x + 1, mp.y)
            };
            draw_text(canvas, lx, ly, lbl);
        }
    }
}

/// Determine exit direction from `from` and entry direction into `to`
/// Returns (exit_dir, entry_dir) where 0=top, 1=right, 2=bottom, 3=left
fn choose_directions(
    from: &super::types::AsciiNode,
    to: &super::types::AsciiNode,
) -> (u8, u8) {
    let fx = from.draw.x as isize + (from.draw_w as isize / 2);
    let fy = from.draw.y as isize + (from.draw_h as isize / 2);
    let tx = to.draw.x as isize + (to.draw_w as isize / 2);
    let ty = to.draw.y as isize + (to.draw_h as isize / 2);

    let dx = tx - fx;
    let dy = ty - fy;

    if dy.abs() >= dx.abs() {
        // Primarily vertical
        if dy >= 0 {
            (2, 0) // from exits bottom, to enters top
        } else {
            (0, 2) // from exits top, to enters bottom
        }
    } else {
        // Primarily horizontal
        if dx >= 0 {
            (1, 3) // from exits right, to enters left
        } else {
            (3, 1) // from exits left, to enters right
        }
    }
}

/// Determine the corner character for a bend in the path
fn corner_char(
    prev: DrawingCoord,
    curr: DrawingCoord,
    next: DrawingCoord,
    config: &AsciiConfig,
) -> Option<char> {
    // Determine incoming and outgoing directions
    let in_h = prev.y == curr.y;
    let out_h = curr.y == next.y;

    if in_h == out_h {
        return None; // No bend
    }

    // Determine specific corner based on direction
    // in_from_left: came from left (going right)
    let in_from_left = prev.x < curr.x;
    let in_from_right = prev.x > curr.x;
    let in_from_top = prev.y < curr.y;
    let in_from_bottom = prev.y > curr.y;

    let out_going_right = next.x > curr.x;
    let out_going_left = next.x < curr.x;
    let out_going_down = next.y > curr.y;
    let out_going_up = next.y < curr.y;

    use super::types::CharsetMode;
    let glyph = config.charset == CharsetMode::Glyph;

    let ch = match (in_h, in_from_left, in_from_right, in_from_top, in_from_bottom,
                    out_going_right, out_going_left, out_going_down, out_going_up) {
        // Came from left, going down: ┐
        (true, true, false, false, false, false, false, true, false) => if glyph { '┐' } else { '+' },
        // Came from left, going up: ┘
        (true, true, false, false, false, false, false, false, true) => if glyph { '┘' } else { '+' },
        // Came from right, going down: ┌
        (true, false, true, false, false, false, false, true, false) => if glyph { '┌' } else { '+' },
        // Came from right, going up: └
        (true, false, true, false, false, false, false, false, true) => if glyph { '└' } else { '+' },
        // Came from top, going right: └
        (false, false, false, true, false, true, false, false, false) => if glyph { '└' } else { '+' },
        // Came from top, going left: ┘
        (false, false, false, true, false, false, true, false, false) => if glyph { '┘' } else { '+' },
        // Came from bottom, going right: ┌
        (false, false, false, false, true, true, false, false, false) => if glyph { '┌' } else { '+' },
        // Came from bottom, going left: ┐
        (false, false, false, false, true, false, true, false, false) => if glyph { '┐' } else { '+' },
        _ => return None,
    };

    Some(ch)
}
