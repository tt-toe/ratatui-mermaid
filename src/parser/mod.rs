pub mod flowchart;
pub mod types;

pub use types::*;

use flowchart::parse_flowchart;

/// Detect the diagram type from the first non-empty line
pub fn detect_diagram_type(text: &str) -> DiagramType {
    for line in text.lines() {
        let trimmed = line.trim().to_lowercase();
        if trimmed.is_empty() || trimmed.starts_with("%%") {
            continue;
        }
        if trimmed.starts_with("graph ") || trimmed.starts_with("flowchart ") {
            return DiagramType::Flowchart;
        }
        if trimmed.starts_with("statediagram") {
            return DiagramType::StateDiagram;
        }
        if trimmed.starts_with("sequencediagram") {
            return DiagramType::SequenceDiagram;
        }
        if trimmed.starts_with("classdiagram") {
            return DiagramType::ClassDiagram;
        }
        if trimmed.starts_with("erdiagram") {
            return DiagramType::ErDiagram;
        }
        break;
    }
    DiagramType::Unknown
}

/// Parse mermaid text into a MermaidGraph
pub fn parse(text: &str) -> Result<MermaidGraph, String> {
    match detect_diagram_type(text) {
        DiagramType::Flowchart | DiagramType::StateDiagram => {
            Ok(parse_flowchart(text))
        }
        t => Err(format!("Diagram type {:?} is not yet supported", t)),
    }
}
