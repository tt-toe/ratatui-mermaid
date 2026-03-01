use crate::parser::types::NodeShape;
use super::canvas::*;
use super::types::{AsciiConfig, AsciiNode, Corners};

/// Draw a node's box on the canvas at its draw coordinates
pub fn draw_node(canvas: &mut Canvas, node: &AsciiNode, config: &AsciiConfig) {
    match node.shape {
        NodeShape::Diamond => draw_diamond(canvas, node, config),
        _ => draw_box(canvas, node, config),
    }
}

/// Draw a rectangular box with corners for the given shape
fn draw_box(canvas: &mut Canvas, node: &AsciiNode, config: &AsciiConfig) {
    let x = node.draw.x;
    let y = node.draw.y;
    let w = node.draw_w;
    let h = node.draw_h;

    if w < 2 || h < 2 {
        return;
    }

    let corners = Corners::for_shape(node.shape, config.charset);
    let h_ch = config.h_line();
    let v_ch = config.v_line();

    // Top and bottom border
    let h_line_ch = if node.shape == NodeShape::StateEnd {
        match config.charset {
            super::types::CharsetMode::Glyph => '═',
            super::types::CharsetMode::Ascii => '=',
        }
    } else {
        h_ch
    };

    let v_line_ch = if node.shape == NodeShape::StateEnd {
        match config.charset {
            super::types::CharsetMode::Glyph => '║',
            super::types::CharsetMode::Ascii => '#',
        }
    } else {
        v_ch
    };

    // Top border
    set_char(canvas, x, y, corners.tl);
    for i in 1..w - 1 {
        set_char(canvas, x + i, y, h_line_ch);
    }
    set_char(canvas, x + w - 1, y, corners.tr);

    // Bottom border
    set_char(canvas, x, y + h - 1, corners.bl);
    for i in 1..w - 1 {
        set_char(canvas, x + i, y + h - 1, h_line_ch);
    }
    set_char(canvas, x + w - 1, y + h - 1, corners.br);

    // Left and right borders
    for j in 1..h - 1 {
        set_char(canvas, x, y + j, v_line_ch);
        set_char(canvas, x + w - 1, y + j, v_line_ch);
    }

    // Center label text
    draw_label(canvas, node, x, y, w, h);
}

/// Draw a diamond shape using ASCII slash/backslash lines
fn draw_diamond(canvas: &mut Canvas, node: &AsciiNode, _config: &AsciiConfig) {
    let x = node.draw.x;
    let y = node.draw.y;
    let w = node.draw_w;
    let h = node.draw_h;

    if w < 4 || h < 3 {
        // Fallback to box
        draw_box(canvas, node, _config);
        return;
    }

    // Diamond is drawn as:
    //     / ─────────── \
    //    /               \
    //   |   label text   |
    //    \               /
    //     \ ─────────── /
    //
    // Top: diagonal / on left, \ on right
    // Middle rows: | on sides
    // Bottom: diagonal \ on left, / on right

    let mid_y = y + h / 2;

    // Draw the label first in the middle area
    draw_label_in_area(canvas, node, x + 2, mid_y - (node.label.lines().count() / 2), w - 4);

    // Draw diagonal top half
    for row in y..mid_y {
        let offset = row - y;
        if offset < w / 2 {
            set_char_soft(canvas, x + offset, row, '/');
            set_char_soft(canvas, x + w - 1 - offset, row, '\\');
        }
    }

    // Draw diagonal bottom half
    for row in (mid_y + 1)..=(y + h - 1) {
        let offset = (y + h - 1) - row;
        if offset < w / 2 {
            set_char_soft(canvas, x + offset, row, '\\');
            set_char_soft(canvas, x + w - 1 - offset, row, '/');
        }
    }

    // Middle row (widest)
    set_char_soft(canvas, x, mid_y, '/');
    set_char_soft(canvas, x + w - 1, mid_y, '\\');
}

/// Draw the label centered in a box at position (box_x, box_y) with dimensions (w, h)
fn draw_label(canvas: &mut Canvas, node: &AsciiNode, box_x: usize, box_y: usize, w: usize, h: usize) {
    let inner_w = if w >= 2 { w - 2 } else { return };
    let inner_h = if h >= 2 { h - 2 } else { return };

    let label_lines: Vec<&str> = node.label.lines().collect();
    let total_label_h = label_lines.len();

    let start_y = box_y + 1 + (inner_h.saturating_sub(total_label_h)) / 2;

    for (i, line) in label_lines.iter().enumerate() {
        let text_y = start_y + i;
        if text_y >= box_y + h - 1 {
            break;
        }
        // Use unicode display width for correct centering with CJK characters
        let text_len = unicode_width::UnicodeWidthStr::width(*line);
        let text_x = box_x + 1 + (inner_w.saturating_sub(text_len)) / 2;
        draw_text(canvas, text_x, text_y, line);
    }
}

/// Draw label in an arbitrary area (used by diamond)
fn draw_label_in_area(canvas: &mut Canvas, node: &AsciiNode, area_x: usize, area_y: usize, area_w: usize) {
    let label_lines: Vec<&str> = node.label.lines().collect();
    for (i, line) in label_lines.iter().enumerate() {
        let text_len = unicode_width::UnicodeWidthStr::width(*line);
        let text_x = area_x + (area_w.saturating_sub(text_len)) / 2;
        draw_text(canvas, text_x, area_y + i, line);
    }
}

/// Get the connection point for an edge to/from this node.
/// Returns a point ONE CELL OUTSIDE the node border so the border character
/// is never overwritten by the edge line.
/// direction: 0=top, 1=right, 2=bottom, 3=left
pub fn connection_point(node: &AsciiNode, direction: u8) -> (usize, usize) {
    let x = node.draw.x;
    let y = node.draw.y;
    let w = node.draw_w;
    let h = node.draw_h;

    match direction {
        0 => (x + w / 2, y.saturating_sub(1)),  // one above top border
        1 => (x + w, y + h / 2),                // one right of right border
        2 => (x + w / 2, y + h),                // one below bottom border
        3 => (x.saturating_sub(1), y + h / 2),  // one left of left border
        _ => (x + w / 2, y + h / 2),            // center (fallback)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::types::{AsciiConfig, DrawingCoord, GridCoord};
    use crate::parser::types::NodeShape;

    fn make_node(label: &str, shape: NodeShape, x: usize, y: usize, w: usize, h: usize) -> AsciiNode {
        AsciiNode {
            id: "test".to_string(),
            label: label.to_string(),
            shape,
            grid: GridCoord::default(),
            draw: DrawingCoord { x, y },
            draw_w: w,
            draw_h: h,
            classes: vec![],
        }
    }

    #[test]
    fn test_draw_rectangle() {
        let mut canvas = mk_canvas(20, 10);
        let node = make_node("Hello", NodeShape::Rectangle, 1, 1, 9, 3);
        let config = AsciiConfig::default();
        draw_node(&mut canvas, &node, &config);
        assert_eq!(get_char(&canvas, 1, 1), '┌');
        assert_eq!(get_char(&canvas, 9, 1), '┐');
        assert_eq!(get_char(&canvas, 1, 3), '└');
        assert_eq!(get_char(&canvas, 9, 3), '┘');
    }

    #[test]
    fn test_draw_rounded() {
        let mut canvas = mk_canvas(20, 10);
        let node = make_node("OK", NodeShape::Rounded, 0, 0, 6, 3);
        let config = AsciiConfig::default();
        draw_node(&mut canvas, &node, &config);
        assert_eq!(get_char(&canvas, 0, 0), '╭');
        assert_eq!(get_char(&canvas, 5, 0), '╮');
        assert_eq!(get_char(&canvas, 0, 2), '╰');
        assert_eq!(get_char(&canvas, 5, 2), '╯');
    }
}
