// ============================================================================
// types.rs - Core data structures
// ============================================================================

use petgraph::stable_graph::NodeIndex;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct Node {
    pub id: String,
    pub node_type: String,
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone)]
pub struct LayoutNode {
    pub id: String,
    pub node_type: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub column: i32,
}

#[derive(Debug, Clone)]
pub struct EdgeSegment {
    pub from_x: f64,
    pub from_y: f64,
    pub to_x: f64,
    pub to_y: f64,
}

#[derive(Debug, Clone)]
pub struct LayoutEdge {
    pub source: NodeIndex,
    pub target: NodeIndex,
    pub segments: Vec<EdgeSegment>,
    pub column: i32,
}

#[derive(Debug)]
pub struct LayoutResult {
    pub nodes: HashMap<NodeIndex, LayoutNode>,
    pub edges: Vec<LayoutEdge>,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone)]
pub struct LayoutConfig {
    pub node_width: f64,
    pub min_node_height: f64,
    pub spacing_box_box: f64,
    pub spacing_edge_box: f64,
    pub spacing_port_corner: f64,
    pub spacing_edge_edge: f64,
    pub spacing_edge_edge_bundled: f64,
}

impl Default for LayoutConfig {
    fn default() -> Self {
        LayoutConfig {
            node_width: 70.0,
            min_node_height: 70.0,
            spacing_box_box: 20.0,
            spacing_edge_box: 10.0,
            spacing_port_corner: 5.0,
            spacing_edge_edge: 15.0,
            spacing_edge_edge_bundled: 5.0,
        }
    }
}

/// Upward planar representation - result of topology step
#[derive(Debug, Clone)]
pub struct UpwardPlanarRepr {
    /// Original graph with crossing dummies added
    pub graph: petgraph::stable_graph::StableGraph<NodeType, ()>,
    /// Left-to-right order of outgoing edges for each node
    pub outgoing_order: HashMap<NodeIndex, Vec<NodeIndex>>,
    /// Left-to-right order of incoming edges for each node
    pub incoming_order: HashMap<NodeIndex, Vec<NodeIndex>>,
    /// Mapping from new graph to original nodes
    pub original_nodes: HashMap<NodeIndex, NodeIndex>,
    /// Super source and sink
    pub super_source: NodeIndex,
    pub super_sink: NodeIndex,
}

#[derive(Debug, Clone)]
pub enum NodeType {
    Original(Node),
    CrossingDummy,
    SuperSource,
    SuperSink,
}

/// Column assignment - result of shape step
#[derive(Debug, Clone)]
pub struct ColumnAssignment {
    pub node_columns: HashMap<NodeIndex, i32>,
    pub edge_columns: HashMap<(NodeIndex, NodeIndex), i32>,
}

// ============================================================================
