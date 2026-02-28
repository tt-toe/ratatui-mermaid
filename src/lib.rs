pub mod layout;
pub mod parser;
pub mod render;
pub mod widget;

use render::types::AsciiConfig;

/// Parse and render a Mermaid diagram to an ASCII/glyph string.
/// Returns an error string if the diagram type is not supported.
pub fn render_mermaid(text: &str, config: &AsciiConfig) -> Result<String, String> {
    let graph = parser::parse(text)?;
    Ok(render::render_graph(&graph, config))
}

/// Render with default config (Unicode glyph mode)
pub fn render_mermaid_default(text: &str) -> Result<String, String> {
    render_mermaid(text, &AsciiConfig::default())
}

#[cfg(test)]
mod integration_tests {
    use super::*;

    #[test]
    fn test_render_simple_flowchart() {
        let input = r#"flowchart TD
    A[Start] --> B{Is it?}
    B -->|Yes| C[OK]
    B -->|No| D[End]"#;
        let result = render_mermaid_default(input);
        assert!(result.is_ok(), "Render failed: {:?}", result);
        let output = result.unwrap();
        println!("\n{}\n", output);
        // Should contain box-drawing characters
        assert!(output.contains('┌') || output.contains('+'), "No box characters found");
    }

    #[test]
    fn test_render_lr_flowchart() {
        let input = r#"flowchart LR
    A[Input] --> B(Process)
    B --> C{Done?}
    C -->|Yes| D[Output]
    C -->|No| B"#;
        let result = render_mermaid_default(input);
        assert!(result.is_ok(), "Render failed: {:?}", result);
        println!("\n{}\n", result.unwrap());
    }
}

