/// 2D character canvas (column-major: canvas[x][y])
pub type Canvas = Vec<Vec<char>>;

/// Create a blank canvas of given width × height, filled with spaces
pub fn mk_canvas(width: usize, height: usize) -> Canvas {
    vec![vec![' '; height]; width]
}

/// Get character at (x, y), or space if out of bounds
pub fn get_char(canvas: &Canvas, x: usize, y: usize) -> char {
    canvas.get(x).and_then(|col| col.get(y)).copied().unwrap_or(' ')
}

/// Set character at (x, y), growing the canvas if needed
pub fn set_char(canvas: &mut Canvas, x: usize, y: usize, ch: char) {
    if x >= canvas.len() {
        canvas.resize_with(x + 1, Vec::new);
    }
    if y >= canvas[x].len() {
        canvas[x].resize(y + 1, ' ');
    }
    canvas[x][y] = ch;
}

/// Set a character only if the current cell is a space (non-destructive)
pub fn set_char_soft(canvas: &mut Canvas, x: usize, y: usize, ch: char) {
    let existing = get_char(canvas, x, y);
    if existing == ' ' {
        set_char(canvas, x, y, ch);
    }
}

/// Set a character, merging with existing box-drawing characters
pub fn set_char_merge(canvas: &mut Canvas, x: usize, y: usize, ch: char) {
    let existing = get_char(canvas, x, y);
    let merged = merge_chars(existing, ch);
    set_char(canvas, x, y, merged);
}

/// Draw a horizontal run of characters from (x, y) to (x + len - 1, y)
pub fn draw_h_line(canvas: &mut Canvas, x: usize, y: usize, len: usize, ch: char) {
    for i in 0..len {
        set_char_merge(canvas, x + i, y, ch);
    }
}

/// Draw a vertical run of characters from (x, y) to (x, y + len - 1)
pub fn draw_v_line(canvas: &mut Canvas, x: usize, y: usize, len: usize, ch: char) {
    for i in 0..len {
        set_char_merge(canvas, x, y + i, ch);
    }
}

/// Place a string starting at (x, y) — overwrites only spaces.
/// Advances x by the Unicode display width of each character, correctly
/// handling CJK full-width characters (2 cells wide).
pub fn draw_text(canvas: &mut Canvas, x: usize, y: usize, text: &str) {
    use unicode_width::UnicodeWidthChar;
    let mut col = 0usize;
    for ch in text.chars() {
        let ch_w = UnicodeWidthChar::width(ch).unwrap_or(1);
        let existing = get_char(canvas, x + col, y);
        // Don't overwrite box-drawing characters with text
        if existing == ' ' || existing.is_alphanumeric() {
            set_char(canvas, x + col, y, ch);
            // For wide (2-cell) chars, blank the second cell to preserve column alignment
            if ch_w == 2 {
                set_char(canvas, x + col + 1, y, ' ');
            }
        }
        col += ch_w;
    }
}

/// Convert canvas to a multi-line string
pub fn canvas_to_string(canvas: &Canvas) -> String {
    if canvas.is_empty() {
        return String::new();
    }
    let width = canvas.len();
    let height = canvas.iter().map(|col| col.len()).max().unwrap_or(0);

    let mut lines: Vec<String> = Vec::with_capacity(height);
    for y in 0..height {
        let mut line = String::with_capacity(width);
        for x in 0..width {
            line.push(get_char(canvas, x, y));
        }
        // Trim trailing spaces
        let trimmed = line.trim_end().to_string();
        lines.push(trimmed);
    }

    // Remove trailing empty lines
    while lines.last().map(|l: &String| l.is_empty()).unwrap_or(false) {
        lines.pop();
    }

    lines.join("\n")
}

/// Merge two box-drawing characters at the same position
pub fn merge_chars(existing: char, new: char) -> char {
    if existing == ' ' {
        return new;
    }
    if new == ' ' {
        return existing;
    }
    // If they're the same, no change needed
    if existing == new {
        return existing;
    }

    // Use junction table for box-drawing merges
    junction_merge(existing, new).unwrap_or(new)
}

/// Combine two box-drawing characters into a junction character
fn junction_merge(a: char, b: char) -> Option<char> {
    // Normalize so we have a canonical pair order
    let pair = canonical_pair(a, b);
    JUNCTION_MAP.iter()
        .find(|&&(x, y, _)| (x == pair.0 && y == pair.1) || (x == pair.1 && y == pair.0))
        .map(|&(_, _, result)| result)
}

fn canonical_pair(a: char, b: char) -> (char, char) {
    if a <= b { (a, b) } else { (b, a) }
}

/// Junction map: (char_a, char_b) -> merged_result
/// Ordered pairs (canonical order by code point)
const JUNCTION_MAP: &[(char, char, char)] = &[
    // ─ + │ = ┼
    ('─', '│', '┼'),
    // ─ + ├ = ├ (already a junction)
    ('─', '├', '├'),
    // ─ + ┤ = ┤
    ('─', '┤', '┤'),
    // ─ + ┬ = ┬
    ('─', '┬', '┬'),
    // ─ + ┴ = ┴
    ('─', '┴', '┴'),
    // ─ + ┼ = ┼
    ('─', '┼', '┼'),
    // │ + ├ = ├
    ('│', '├', '├'),
    // │ + ┤ = ┤
    ('│', '┤', '┤'),
    // │ + ┬ = ┬
    ('│', '┬', '┬'),
    // │ + ┴ = ┴
    ('│', '┴', '┴'),
    // │ + ┼ = ┼
    ('│', '┼', '┼'),
    // ┌ + ─ = ┌ (corner + line extending right)
    ('┌', '─', '┌'),
    // ┌ + │ = ┌
    ('┌', '│', '┌'),
    // ┐ + ─ = ┐
    ('┐', '─', '┐'),
    // ┐ + │ = ┐
    ('┐', '│', '┐'),
    // └ + ─ = └
    ('└', '─', '└'),
    // └ + │ = └
    ('└', '│', '└'),
    // ┘ + ─ = ┘
    ('┘', '─', '┘'),
    // ┘ + │ = ┘
    ('┘', '│', '┘'),
    // Corners intersecting with lines create T-junctions
    ('┌', '┘', '┼'),
    ('┐', '└', '┼'),
    // Line meeting corner from inside
    ('─', '└', '┴'),
    ('─', '┘', '┴'),
    ('─', '┌', '┬'),
    ('─', '┐', '┬'),
    ('│', '┌', '├'),
    ('│', '┐', '┤'),
    ('│', '└', '├'),
    ('│', '┘', '┤'),
    // Rounded corners
    ('╭', '─', '╭'),
    ('╭', '│', '╭'),
    ('╮', '─', '╮'),
    ('╮', '│', '╮'),
    ('╰', '─', '╰'),
    ('╰', '│', '╰'),
    ('╯', '─', '╯'),
    ('╯', '│', '╯'),
    // Line through a corner: approximate with junction
    ('╭', '┘', '┼'),
    ('╮', '└', '┼'),
    ('╰', '┐', '┼'),
    ('╯', '┌', '┼'),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_canvas_basic() {
        let mut canvas = mk_canvas(10, 5);
        set_char(&mut canvas, 3, 2, 'X');
        assert_eq!(get_char(&canvas, 3, 2), 'X');
        assert_eq!(get_char(&canvas, 0, 0), ' ');
    }

    #[test]
    fn test_canvas_to_string() {
        let mut canvas = mk_canvas(5, 3);
        draw_text(&mut canvas, 1, 1, "Hi");
        let s = canvas_to_string(&canvas);
        let lines: Vec<&str> = s.lines().collect();
        assert_eq!(lines[1].trim(), "Hi");
    }

    #[test]
    fn test_merge_box_chars() {
        // ─ + │ = ┼
        assert_eq!(merge_chars('─', '│'), '┼');
        // space + any = any
        assert_eq!(merge_chars(' ', '─'), '─');
        // same = same
        assert_eq!(merge_chars('┼', '┼'), '┼');
    }
}
