use regex::Regex;
use std::collections::HashMap;

use super::types::*;

/// Parse a flowchart or graph diagram
pub fn parse_flowchart(text: &str) -> MermaidGraph {
    let mut lines = text.lines().peekable();

    // Skip blank/comment lines to find the header
    let direction = loop {
        match lines.next() {
            None => break Direction::TD,
            Some(line) => {
                let t = line.trim();
                if t.is_empty() || t.starts_with("%%") {
                    continue;
                }
                // This is the header line: "graph TD", "flowchart LR", etc.
                break parse_direction(t);
            }
        }
    };

    let mut graph = MermaidGraph::new(direction);
    // Map from id -> index in graph.nodes for dedup
    let mut node_map: HashMap<String, usize> = HashMap::new();
    // class definitions: name -> style string
    let mut class_defs: HashMap<String, String> = HashMap::new();
    // subgraph stack: (id, label, direction, node_ids)
    let mut subgraph_stack: Vec<(String, Option<String>, Option<Direction>, Vec<String>)> = Vec::new();
    // pseudo-state counters
    let mut state_start_count = 0u32;
    let mut state_end_count = 0u32;

    // Regexes
    let re_classdef = Regex::new(r"^\s*classDef\s+(\S+)\s+(.+)$").unwrap();
    let re_class_assign = Regex::new(r"^\s*class\s+(\S+(?:\s*,\s*\S+)*)\s+(\S+)\s*$").unwrap();
    let re_subgraph = Regex::new(r"^\s*subgraph\s*(.*?)\s*$").unwrap();
    let re_subgraph_dir = Regex::new(r"^\s*direction\s+(\S+)\s*$").unwrap();
    let re_linkstyle = Regex::new(r"^\s*linkStyle\b").unwrap();
    let re_style = Regex::new(r"^\s*style\s+").unwrap();

    for raw_line in lines {
        let line = raw_line.trim();

        // Skip empty lines and comments
        if line.is_empty() || line.starts_with("%%") {
            continue;
        }

        // classDef
        if let Some(cap) = re_classdef.captures(line) {
            class_defs.insert(cap[1].to_string(), cap[2].to_string());
            continue;
        }

        // class assignment
        if let Some(cap) = re_class_assign.captures(line) {
            let ids: Vec<&str> = cap[1].split(',').map(|s| s.trim()).collect();
            let class_name = &cap[2];
            for id in ids {
                if let Some(&idx) = node_map.get(id) {
                    graph.nodes[idx].classes.push(class_name.to_string());
                }
            }
            continue;
        }

        // subgraph start
        if let Some(cap) = re_subgraph.captures(line) {
            let raw = cap[1].trim();
            // format: "id[label]" or "id label" or just "id" or "[label]"
            let (sg_id, sg_label) = parse_subgraph_header(raw);
            subgraph_stack.push((sg_id, sg_label, None, Vec::new()));
            continue;
        }

        // direction inside subgraph
        if let Some(cap) = re_subgraph_dir.captures(line) {
            if let Some(top) = subgraph_stack.last_mut() {
                top.2 = Some(Direction::from_str(&cap[1]));
            }
            continue;
        }

        // end of subgraph
        if line == "end" {
            if let Some((id, label, dir, node_ids)) = subgraph_stack.pop() {
                let sg = MermaidSubgraph {
                    id,
                    label,
                    direction: dir,
                    node_ids,
                    children: Vec::new(),
                };
                if subgraph_stack.is_empty() {
                    graph.subgraphs.push(sg);
                } else {
                    // nest into parent - simplified: just record node_ids in parent
                    let parent = subgraph_stack.last_mut().unwrap();
                    parent.3.extend(sg.node_ids.iter().cloned());
                    // TODO: proper nesting
                }
            }
            continue;
        }

        // Skip linkStyle and style lines
        if re_linkstyle.is_match(line) || re_style.is_match(line) {
            continue;
        }

        // Parse edge/node line
        parse_edge_line(
            line,
            &mut graph,
            &mut node_map,
            &mut subgraph_stack,
            &mut state_start_count,
            &mut state_end_count,
        );
    }

    graph
}

fn parse_direction(header: &str) -> Direction {
    let header = header.trim();
    // "graph TD", "graph LR", "flowchart LR", etc.
    let parts: Vec<&str> = header.split_whitespace().collect();
    if parts.len() >= 2 {
        Direction::from_str(parts[1])
    } else {
        Direction::TD
    }
}

fn parse_subgraph_header(raw: &str) -> (String, Option<String>) {
    // Format options:
    //   id[label]
    //   id label
    //   [label]  (anonymous)
    //   id
    let re = Regex::new(r"^([^\[]*)\[([^\]]*)\]$").unwrap();
    if let Some(cap) = re.captures(raw) {
        let id = cap[1].trim();
        let label = cap[2].trim();
        if id.is_empty() {
            (format!("__sg_{}", label), Some(label.to_string()))
        } else {
            (id.to_string(), Some(label.to_string()))
        }
    } else if raw.is_empty() {
        (format!("__sg_anon"), None)
    } else {
        // id only or "id label"
        let mut parts = raw.splitn(2, ' ');
        let id = parts.next().unwrap_or("").trim().to_string();
        let label = parts.next().map(|s| s.trim().to_string());
        (id, label)
    }
}

/// Parse a line that may contain nodes and edges (chained with -->)
fn parse_edge_line(
    line: &str,
    graph: &mut MermaidGraph,
    node_map: &mut HashMap<String, usize>,
    subgraph_stack: &mut Vec<(String, Option<String>, Option<Direction>, Vec<String>)>,
    state_start_count: &mut u32,
    state_end_count: &mut u32,
) {
    let _ = state_end_count; // reserved for future use
    let mut remaining = line;

    // Parse the initial source node group
    remaining = remaining.trim_start();
    if remaining.is_empty() {
        return;
    }

    let (mut current_nodes, mut rest) = parse_node_group(
        remaining,
        graph,
        node_map,
        subgraph_stack,
        state_start_count,
        state_end_count,
    );

    if current_nodes.is_empty() {
        return;
    }

    // Now iteratively consume edge-operator + target-node-group
    loop {
        rest = rest.trim_start();
        if rest.is_empty() {
            break;
        }

        // Try to parse an edge operator
        let Some((edge_style, arrow_end, label, after_edge)) = parse_edge_operator(rest) else {
            break;
        };

        // Parse the target node group
        let (target_nodes, final_rest) = parse_node_group(
            after_edge.trim_start(),
            graph,
            node_map,
            subgraph_stack,
            state_start_count,
            state_end_count,
        );

        if target_nodes.is_empty() {
            break;
        }

        // Create edges: current_nodes → target_nodes
        let sources = current_nodes.clone();
        for src in &sources {
            for dst in &target_nodes {
                let mut edge = MermaidEdge::new(src, dst);
                edge.style = edge_style;
                edge.arrow_end = arrow_end;
                if let Some(ref lbl) = label {
                    edge.label = Some(lbl.clone());
                }
                graph.edges.push(edge);
            }
        }

        current_nodes = target_nodes;
        rest = final_rest;
    }
}

/// Parse a group of nodes connected by & (AND)
/// Returns (node_ids, remaining_str)
fn parse_node_group<'a>(
    input: &'a str,
    graph: &mut MermaidGraph,
    node_map: &mut HashMap<String, usize>,
    subgraph_stack: &mut Vec<(String, Option<String>, Option<Direction>, Vec<String>)>,
    state_start_count: &mut u32,
    state_end_count: &mut u32,
) -> (Vec<String>, &'a str) {
    let mut nodes = Vec::new();
    let mut rest = input;

    loop {
        let (node_opt, after) = parse_single_node(
            rest,
            graph,
            node_map,
            subgraph_stack,
            state_start_count,
            state_end_count,
        );
        if let Some(node_id) = node_opt {
            nodes.push(node_id);
            rest = after.trim_start();
            if rest.starts_with('&') {
                rest = &rest[1..].trim_start();
            } else {
                break;
            }
        } else {
            break;
        }
    }

    (nodes, rest)
}

/// Try to parse a single node from the start of `input`.
/// Returns (Some(node_id), remaining) or (None, input) if no node found.
fn parse_single_node<'a>(
    input: &'a str,
    graph: &mut MermaidGraph,
    node_map: &mut HashMap<String, usize>,
    subgraph_stack: &mut Vec<(String, Option<String>, Option<Direction>, Vec<String>)>,
    state_start_count: &mut u32,
    state_end_count: &mut u32,
) -> (Option<String>, &'a str) {
    let input = input.trim_start();

    // Special case: [*] pseudo-state
    if input.starts_with("[*]") {
        let rest = &input[3..];
        // Determine if this is a start or end pseudo-state by looking at context
        // We'll generate unique IDs and decide later during layout
        let id = format!("__state_start_{}", state_start_count);
        *state_start_count += 1;
        ensure_node(graph, node_map, subgraph_stack, &id, "[*]", NodeShape::StateStart);
        return (Some(id), rest);
    }

    // Extract the node id (identifier before any shape delimiter)
    let id_end = find_id_end(input);
    if id_end == 0 {
        return (None, input);
    }
    let id = &input[..id_end];
    let after_id = &input[id_end..];

    // Try to match shape delimiters — try multi-char first
    // Order matters: longer patterns before shorter
    let shape_patterns: &[(&str, &str, NodeShape)] = &[
        // multi-char openers must be tried before single-char to avoid false matches
        ("([",  "])", NodeShape::Cylinder),
        ("[[",  "]]", NodeShape::Subroutine),
        ("{{",  "}}", NodeShape::Hexagon),
        ("((",  "))", NodeShape::Circle),   // double-paren circle: ((text))
        ("(/",  "/)", NodeShape::ParallelogramL),
        ("(\\", "\\)", NodeShape::ParallelogramR),
        ("[/",  "\\]", NodeShape::TrapezoidT),
        ("[\\", "/]",  NodeShape::TrapezoidB),
        ("[/",  "/]", NodeShape::ParallelogramL),
        ("[\\", "\\]", NodeShape::ParallelogramR),
        // single-char (after all multi-char variants)
        ("{",   "}",  NodeShape::Diamond),
        ("(",   ")",  NodeShape::Rounded),
        ("[",   "]",  NodeShape::Rectangle),
        (">",   "]",  NodeShape::Asymmetric),
    ];

    for (open, close, shape) in shape_patterns {
        if after_id.starts_with(open) {
            let content_start = id_end + open.len();
            if let Some(close_pos) = find_closing(input, content_start, open, close) {
                let label = &input[content_start..close_pos];
                let label = strip_quotes(label.trim());
                let end = close_pos + close.len();
                let rest = &input[end..];
                let node_id = ensure_node(graph, node_map, subgraph_stack, id, &label, *shape);
                return (Some(node_id), rest);
            }
        }
    }

    // No shape delimiter — bare node id
    let node_id = ensure_node(graph, node_map, subgraph_stack, id, id, NodeShape::Rectangle);
    (Some(node_id), after_id)
}

/// Find the end of a node identifier (alphanumeric + underscore only)
/// Hyphens are excluded to avoid ambiguity with edge operators like `-->`
fn find_id_end(s: &str) -> usize {
    s.char_indices()
        .take_while(|(_, c)| c.is_alphanumeric() || *c == '_')
        .map(|(i, c)| i + c.len_utf8())
        .last()
        .unwrap_or(0)
}

/// Find the matching close delimiter after `start` index
fn find_closing(input: &str, start: usize, _open: &str, close: &str) -> Option<usize> {
    let search = &input[start..];
    // Simple linear search for close (doesn't handle nesting)
    search.find(close).map(|pos| start + pos)
}

fn strip_quotes(s: &str) -> String {
    if (s.starts_with('"') && s.ends_with('"'))
        || (s.starts_with('\'') && s.ends_with('\''))
    {
        s[1..s.len() - 1].to_string()
    } else {
        s.to_string()
    }
}

/// Ensure a node exists in the graph; register it if not
fn ensure_node(
    graph: &mut MermaidGraph,
    node_map: &mut HashMap<String, usize>,
    subgraph_stack: &mut Vec<(String, Option<String>, Option<Direction>, Vec<String>)>,
    id: &str,
    label: &str,
    shape: NodeShape,
) -> String {
    if let Some(&idx) = node_map.get(id) {
        // Update label and shape if previously inserted as bare node
        if graph.nodes[idx].shape == NodeShape::Rectangle
            && graph.nodes[idx].label == graph.nodes[idx].id
        {
            graph.nodes[idx].label = label.to_string();
            graph.nodes[idx].shape = shape;
        }
    } else {
        let idx = graph.nodes.len();
        graph.nodes.push(MermaidNode::new(id, label, shape));
        node_map.insert(id.to_string(), idx);
        // Register in current subgraph
        if let Some(top) = subgraph_stack.last_mut() {
            top.3.push(id.to_string());
        }
    }
    id.to_string()
}

/// Try to parse an edge operator at the start of `input`.
/// Returns (EdgeStyle, ArrowType, Option<label>, remaining) or None.
fn parse_edge_operator(input: &str) -> Option<(EdgeStyle, ArrowType, Option<String>, &str)> {
    let input = input.trim_start();

    // Patterns to try (longest first):
    // Labeled edges: -- label --> or -- label --- or |label|
    // Thick: ==> ==o ==x
    // Dotted: -.-> -.-o -.-
    // Solid: --> --o --x --- --

    // Check for |label| style (after --): "-- label -->", "|label|"
    // Actually Mermaid supports: A -->|label| B  and A -- label --> B

    // Try labeled: "|label|" immediately
    if input.starts_with('|') {
        if let Some(end) = input[1..].find('|') {
            let label = &input[1..end + 1];
            let rest = &input[end + 2..];
            // The actual edge style comes after, but in Mermaid |label| appears after the arrow
            // This is "arrow |label|" already consumed — the label is the next part
            // Actually in Mermaid: A --> |label| B, the | comes AFTER the arrow
            // So this path is for when we see |..| after an arrow was already parsed
            // For now, skip this case here; handle it in the arrow detection
            let _ = (label, rest);
        }
    }

    // Thick edge: ==> ==o ==x ==
    if let Some(rest) = input.strip_prefix("==>") {
        return Some((EdgeStyle::Thick, ArrowType::Arrow, None, rest));
    }
    if let Some(rest) = input.strip_prefix("==o") {
        return Some((EdgeStyle::Thick, ArrowType::Open, None, rest));
    }
    if let Some(rest) = input.strip_prefix("==x") {
        return Some((EdgeStyle::Thick, ArrowType::Cross, None, rest));
    }
    if let Some(rest) = input.strip_prefix("==>") {
        return Some((EdgeStyle::Thick, ArrowType::Arrow, None, rest));
    }

    // Dotted: -.- forms
    if let Some(rest) = input.strip_prefix("-.->") {
        return Some((EdgeStyle::Dotted, ArrowType::Arrow, None, rest));
    }
    if let Some(rest) = input.strip_prefix("-.-o") {
        return Some((EdgeStyle::Dotted, ArrowType::Open, None, rest));
    }
    if let Some(rest) = input.strip_prefix("-.-x") {
        return Some((EdgeStyle::Dotted, ArrowType::Cross, None, rest));
    }
    if let Some(rest) = input.strip_prefix("-.--") {
        return Some((EdgeStyle::Dotted, ArrowType::None, None, rest));
    }
    if let Some(rest) = input.strip_prefix("-.-") {
        return Some((EdgeStyle::Dotted, ArrowType::None, None, rest));
    }

    // Solid with label: "-- label -->" or "-- label ---" etc.
    // Pattern: "-- text -->" or "-- text ---"
    if input.starts_with("--") && !input.starts_with("-->") && !input.starts_with("---") {
        // Try labeled edge: "-- label -->" form
        let after_dashes = &input[2..];
        // Find closing "-->" or "---" or "--o" or "--x"
        for close_arrow in &["-->", "---", "--o", "--x"] {
            if let Some(pos) = after_dashes.find(close_arrow) {
                let label = after_dashes[..pos].trim().to_string();
                let after = &after_dashes[pos + close_arrow.len()..];
                let arrow = match *close_arrow {
                    "-->" => ArrowType::Arrow,
                    "--o" => ArrowType::Open,
                    "--x" => ArrowType::Cross,
                    _ => ArrowType::None,
                };
                let style = EdgeStyle::Solid;
                let lbl = if label.is_empty() { None } else { Some(label) };
                return Some((style, arrow, lbl, after));
            }
        }
    }

    // Solid: --> --o --x ---
    if let Some(rest) = input.strip_prefix("-->") {
        // Check for |label| after arrow
        let rest = rest.trim_start();
        if rest.starts_with('|') {
            if let Some(end) = rest[1..].find('|') {
                let label = rest[1..end + 1].to_string();
                let after = &rest[end + 2..];
                return Some((EdgeStyle::Solid, ArrowType::Arrow, Some(label), after));
            }
        }
        return Some((EdgeStyle::Solid, ArrowType::Arrow, None, rest));
    }
    if let Some(rest) = input.strip_prefix("--o") {
        return Some((EdgeStyle::Solid, ArrowType::Open, None, rest));
    }
    if let Some(rest) = input.strip_prefix("--x") {
        return Some((EdgeStyle::Solid, ArrowType::Cross, None, rest));
    }
    if let Some(rest) = input.strip_prefix("---") {
        return Some((EdgeStyle::Solid, ArrowType::None, None, rest));
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_flowchart() {
        let input = r#"
flowchart TD
    A[Start] --> B{Is it?}
    B -->|Yes| C[OK]
    B -->|No| D[End]
"#;
        let graph = parse_flowchart(input);
        assert_eq!(graph.direction, Direction::TD);
        assert_eq!(graph.nodes.len(), 4);
        assert_eq!(graph.edges.len(), 3);

        let start = graph.nodes.iter().find(|n| n.id == "A").unwrap();
        assert_eq!(start.label, "Start");
        assert_eq!(start.shape, NodeShape::Rectangle);

        let diamond = graph.nodes.iter().find(|n| n.id == "B").unwrap();
        assert_eq!(diamond.shape, NodeShape::Diamond);
    }

    #[test]
    fn test_lr_flowchart() {
        let input = "graph LR\n    A --> B --> C";
        let graph = parse_flowchart(input);
        assert_eq!(graph.direction, Direction::LR);
        assert_eq!(graph.nodes.len(), 3);
        assert_eq!(graph.edges.len(), 2);
    }

    #[test]
    fn test_node_shapes() {
        let input = "flowchart TD\n    A[rect] --> B(round) --> C{diamond} --> D((circle))";
        let graph = parse_flowchart(input);
        let shapes: Vec<_> = graph.nodes.iter().map(|n| n.shape).collect();
        assert!(shapes.contains(&NodeShape::Rectangle));
        assert!(shapes.contains(&NodeShape::Rounded));
        assert!(shapes.contains(&NodeShape::Diamond));
        assert!(shapes.contains(&NodeShape::Circle));
    }
}
