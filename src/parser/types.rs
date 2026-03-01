/// Direction of the flowchart layout
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    TD, // Top-Down (default)
    TB, // Top-Bottom (same as TD)
    LR, // Left-Right
    BT, // Bottom-Top
    RL, // Right-Left
}

impl Default for Direction {
    fn default() -> Self {
        Direction::TD
    }
}

impl Direction {
    pub fn from_str(s: &str) -> Self {
        match s.to_uppercase().as_str() {
            "TD" | "TB" => Direction::TD,
            "LR" => Direction::LR,
            "BT" => Direction::BT,
            "RL" => Direction::RL,
            _ => Direction::TD,
        }
    }

    pub fn is_horizontal(&self) -> bool {
        matches!(self, Direction::LR | Direction::RL)
    }
}

/// Shape of a flowchart node
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeShape {
    Rectangle,       // [text]
    Rounded,         // (text)
    Diamond,         // {text}
    Circle,          // ((text))
    Subroutine,      // [[text]]
    Cylinder,        // [(text)]
    Hexagon,         // {{text}}
    Asymmetric,      // >text]
    ParallelogramL,  // [/text/]
    ParallelogramR,  // [\text\]
    TrapezoidT,      // [/text\]
    TrapezoidB,      // [\text/]
    StateStart,      // [*] at start
    StateEnd,        // [*] at end (double border)
}

/// Edge connection style
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdgeStyle {
    Solid,
    Dotted,
    Thick,
}

/// Arrow on edge endpoints
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArrowType {
    None,
    Arrow,   // -->
    Open,    // --o
    Cross,   // --x
    Circle,  // --)
}

/// A single node in the mermaid graph
#[derive(Debug, Clone)]
pub struct MermaidNode {
    /// Unique identifier (from Mermaid source)
    pub id: String,
    /// Display label (may differ from id)
    pub label: String,
    /// Visual shape
    pub shape: NodeShape,
    /// Class names for styling
    pub classes: Vec<String>,
}

impl MermaidNode {
    pub fn new(id: impl Into<String>, label: impl Into<String>, shape: NodeShape) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            shape,
            classes: Vec::new(),
        }
    }
}

/// A directed edge between two nodes
#[derive(Debug, Clone)]
pub struct MermaidEdge {
    pub from: String,
    pub to: String,
    pub label: Option<String>,
    pub style: EdgeStyle,
    pub arrow_start: ArrowType,
    pub arrow_end: ArrowType,
}

impl MermaidEdge {
    pub fn new(from: impl Into<String>, to: impl Into<String>) -> Self {
        Self {
            from: from.into(),
            to: to.into(),
            label: None,
            style: EdgeStyle::Solid,
            arrow_start: ArrowType::None,
            arrow_end: ArrowType::Arrow,
        }
    }
}

/// A subgraph container
#[derive(Debug, Clone)]
pub struct MermaidSubgraph {
    pub id: String,
    pub label: Option<String>,
    pub direction: Option<Direction>,
    pub node_ids: Vec<String>,
    pub children: Vec<MermaidSubgraph>,
}

/// The parsed representation of a mermaid diagram
#[derive(Debug, Clone)]
pub struct MermaidGraph {
    pub direction: Direction,
    pub nodes: Vec<MermaidNode>,
    pub edges: Vec<MermaidEdge>,
    pub subgraphs: Vec<MermaidSubgraph>,
}

impl MermaidGraph {
    pub fn new(direction: Direction) -> Self {
        Self {
            direction,
            nodes: Vec::new(),
            edges: Vec::new(),
            subgraphs: Vec::new(),
        }
    }

    pub fn get_node(&self, id: &str) -> Option<&MermaidNode> {
        self.nodes.iter().find(|n| n.id == id)
    }

    pub fn get_or_add_node(&mut self, id: &str) -> &MermaidNode {
        if !self.nodes.iter().any(|n| n.id == id) {
            self.nodes.push(MermaidNode::new(id, id, NodeShape::Rectangle));
        }
        self.nodes.iter().find(|n| n.id == id).unwrap()
    }
}

/// Diagram type detected from the header line
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiagramType {
    Flowchart,
    StateDiagram,
    SequenceDiagram,
    ClassDiagram,
    ErDiagram,
    Unknown,
}
