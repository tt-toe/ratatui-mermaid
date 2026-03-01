use crate::parser::types::{ArrowType, Direction, EdgeStyle, NodeShape};

/// Logical grid coordinate (each node occupies a 3×3 block)
#[derive(Debug, Clone, Copy, Default)]
pub struct GridCoord {
    pub col: usize,
    pub row: usize,
}

/// Character-level coordinate on the 2D canvas
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct DrawingCoord {
    pub x: usize,
    pub y: usize,
}

/// A node ready for ASCII rendering
#[derive(Debug, Clone)]
pub struct AsciiNode {
    pub id: String,
    pub label: String,
    pub shape: NodeShape,
    pub grid: GridCoord,
    pub draw: DrawingCoord,
    pub draw_w: usize,
    pub draw_h: usize,
    pub classes: Vec<String>,
}

/// An edge with its computed path
#[derive(Debug, Clone)]
pub struct AsciiEdge {
    pub from: String,
    pub to: String,
    pub label: Option<String>,
    pub style: EdgeStyle,
    pub arrow_end: ArrowType,
    /// Path as a series of (x, y) points (already merged/simplified)
    pub path: Vec<DrawingCoord>,
}

/// Character set mode
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CharsetMode {
    /// Pure ASCII (< 128) characters only
    Ascii,
    /// Unicode box-drawing glyphs + filled arrows
    Glyph,
}

impl Default for CharsetMode {
    fn default() -> Self {
        CharsetMode::Glyph
    }
}

/// Configuration for the ASCII renderer
#[derive(Debug, Clone)]
pub struct AsciiConfig {
    pub charset: CharsetMode,
    /// Horizontal padding inside node boxes (chars)
    pub padding_x: usize,
    /// Vertical padding inside node boxes (lines)
    pub padding_y: usize,
    /// Minimum node content width
    pub min_node_width: usize,
    /// Minimum node content height
    pub min_node_height: usize,
    /// If true, ambiguous-width Unicode characters (e.g. certain symbols)
    /// are treated as 2 terminal cells wide (CJK-compatible mode).
    /// Standard CJK characters (全角) are always 2-wide regardless of this flag.
    pub cjk_wide: bool,
}

impl Default for AsciiConfig {
    fn default() -> Self {
        Self {
            charset: CharsetMode::Glyph,
            padding_x: 1,
            padding_y: 0,
            min_node_width: 5,
            min_node_height: 1,
            cjk_wide: false,
        }
    }
}

impl AsciiConfig {
    /// Horizontal line character
    pub fn h_line(&self) -> char {
        match self.charset {
            CharsetMode::Glyph => '─',
            CharsetMode::Ascii => '-',
        }
    }

    /// Vertical line character
    pub fn v_line(&self) -> char {
        match self.charset {
            CharsetMode::Glyph => '│',
            CharsetMode::Ascii => '|',
        }
    }

    /// Dotted horizontal line
    pub fn h_dot(&self) -> char {
        match self.charset {
            CharsetMode::Glyph => '╌',
            CharsetMode::Ascii => '.',
        }
    }

    /// Dotted vertical line
    pub fn v_dot(&self) -> char {
        match self.charset {
            CharsetMode::Glyph => '╎',
            CharsetMode::Ascii => ':',
        }
    }

    /// Thick horizontal
    pub fn h_thick(&self) -> char {
        match self.charset {
            CharsetMode::Glyph => '━',
            CharsetMode::Ascii => '=',
        }
    }

    /// Thick vertical
    pub fn v_thick(&self) -> char {
        match self.charset {
            CharsetMode::Glyph => '┃',
            CharsetMode::Ascii => '#',
        }
    }

    /// Arrow pointing right
    pub fn arrow_right(&self) -> char {
        match self.charset {
            CharsetMode::Glyph => '▶',
            CharsetMode::Ascii => '>',
        }
    }

    /// Arrow pointing left
    pub fn arrow_left(&self) -> char {
        match self.charset {
            CharsetMode::Glyph => '◀',
            CharsetMode::Ascii => '<',
        }
    }

    /// Arrow pointing down
    pub fn arrow_down(&self) -> char {
        match self.charset {
            CharsetMode::Glyph => '▼',
            CharsetMode::Ascii => 'v',
        }
    }

    /// Arrow pointing up
    pub fn arrow_up(&self) -> char {
        match self.charset {
            CharsetMode::Glyph => '▲',
            CharsetMode::Ascii => '^',
        }
    }

    /// Get the line character for an edge style (horizontal)
    pub fn edge_h(&self, style: EdgeStyle) -> char {
        match style {
            EdgeStyle::Solid => self.h_line(),
            EdgeStyle::Dotted => self.h_dot(),
            EdgeStyle::Thick => self.h_thick(),
        }
    }

    /// Get the line character for an edge style (vertical)
    pub fn edge_v(&self, style: EdgeStyle) -> char {
        match style {
            EdgeStyle::Solid => self.v_line(),
            EdgeStyle::Dotted => self.v_dot(),
            EdgeStyle::Thick => self.v_thick(),
        }
    }
}

/// Corners for a node shape
#[derive(Debug, Clone, Copy)]
pub struct Corners {
    pub tl: char, // top-left
    pub tr: char, // top-right
    pub bl: char, // bottom-left
    pub br: char, // bottom-right
}

impl Corners {
    pub fn for_shape(shape: NodeShape, charset: CharsetMode) -> Self {
        match (shape, charset) {
            (NodeShape::Rounded, CharsetMode::Glyph) => Self { tl: '╭', tr: '╮', bl: '╰', br: '╯' },
            (NodeShape::StateEnd, CharsetMode::Glyph) => Self { tl: '╔', tr: '╗', bl: '╚', br: '╝' },
            (NodeShape::Circle, CharsetMode::Glyph) => Self { tl: '╭', tr: '╮', bl: '╰', br: '╯' },
            (NodeShape::Cylinder, CharsetMode::Glyph) => Self { tl: '╭', tr: '╮', bl: '╰', br: '╯' },
            // Default: rectangle corners (works for ASCII too)
            _ => match charset {
                CharsetMode::Glyph => Self { tl: '┌', tr: '┐', bl: '└', br: '┘' },
                CharsetMode::Ascii => Self { tl: '+', tr: '+', bl: '+', br: '+' },
            },
        }
    }
}

/// The complete ASCII graph ready for rendering
#[derive(Debug)]
pub struct AsciiGraph {
    pub direction: Direction,
    pub nodes: Vec<AsciiNode>,
    pub edges: Vec<AsciiEdge>,
    pub config: AsciiConfig,
    /// Width of each logical grid column in characters
    pub col_widths: Vec<usize>,
    /// Height of each logical grid row in lines
    pub row_heights: Vec<usize>,
}

impl AsciiGraph {
    pub fn total_width(&self) -> usize {
        self.col_widths.iter().sum()
    }

    pub fn total_height(&self) -> usize {
        self.row_heights.iter().sum()
    }

    pub fn find_node(&self, id: &str) -> Option<&AsciiNode> {
        self.nodes.iter().find(|n| n.id == id)
    }
}
