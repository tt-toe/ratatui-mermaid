use ratatui::{
    buffer::Buffer,
    layout::Rect,
    text::{Line, Text},
    widgets::{Paragraph, Widget},
};

use crate::render::types::{AsciiConfig, CharsetMode};

/// State for the MermaidWidget (scroll position)
#[derive(Debug, Default, Clone)]
pub struct MermaidState {
    pub scroll_x: u16,
    pub scroll_y: u16,
}

impl MermaidState {
    pub fn scroll_down(&mut self, n: u16) {
        self.scroll_y = self.scroll_y.saturating_add(n);
    }

    pub fn scroll_up(&mut self, n: u16) {
        self.scroll_y = self.scroll_y.saturating_sub(n);
    }

    pub fn scroll_right(&mut self, n: u16) {
        self.scroll_x = self.scroll_x.saturating_add(n);
    }

    pub fn scroll_left(&mut self, n: u16) {
        self.scroll_x = self.scroll_x.saturating_sub(n);
    }
}

/// A ratatui widget that renders a Mermaid diagram as ASCII/glyph text
pub struct MermaidWidget {
    /// The rendered ASCII diagram string
    rendered: String,
    /// Scroll offset
    scroll_x: u16,
    scroll_y: u16,
}

impl MermaidWidget {
    /// Create from pre-rendered string
    pub fn from_rendered(rendered: String) -> Self {
        Self {
            rendered,
            scroll_x: 0,
            scroll_y: 0,
        }
    }

    /// Parse and render a mermaid diagram string
    pub fn from_mermaid(text: &str) -> Result<Self, String> {
        let config = AsciiConfig::default();
        let rendered = crate::render_mermaid(text, &config)?;
        Ok(Self::from_rendered(rendered))
    }

    /// Parse and render with explicit charset mode
    pub fn from_mermaid_with_charset(text: &str, mode: CharsetMode) -> Result<Self, String> {
        let mut config = AsciiConfig::default();
        config.charset = mode;
        let rendered = crate::render_mermaid(text, &config)?;
        Ok(Self::from_rendered(rendered))
    }

    pub fn scroll(mut self, x: u16, y: u16) -> Self {
        self.scroll_x = x;
        self.scroll_y = y;
        self
    }

    pub fn with_state(mut self, state: &MermaidState) -> Self {
        self.scroll_x = state.scroll_x;
        self.scroll_y = state.scroll_y;
        self
    }
}

impl Widget for MermaidWidget {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let lines: Vec<Line> = self
            .rendered
            .lines()
            .map(|l| Line::raw(l.to_string()))
            .collect();
        let text = Text::from(lines);
        let para = Paragraph::new(text).scroll((self.scroll_y, self.scroll_x));
        para.render(area, buf);
    }
}
