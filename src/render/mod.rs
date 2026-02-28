pub mod canvas;
pub mod draw;
pub mod flowchart;
pub mod pathfinder;
pub mod types;

use crate::parser::types::MermaidGraph;
use types::AsciiConfig;

/// Render a MermaidGraph to an ASCII/glyph string
pub fn render_graph(graph: &MermaidGraph, config: &AsciiConfig) -> String {
    let mut ag = crate::layout::layout(graph, config);
    flowchart::render(&mut ag)
}
