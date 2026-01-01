// ============================================================================
// metrics.rs - Step 3: Coordinate assignment (Updated for 4-sided routing)
// ============================================================================

use crate::types::*;
use petgraph::Direction;
use petgraph::stable_graph::NodeIndex;
use petgraph::visit::{EdgeRef, IntoEdgeReferences};
use std::collections::{HashMap, HashSet};

pub fn compute_coordinates(
    upward_repr: &UpwardPlanarRepr,
    column_assignment: &ColumnAssignment,
    config: &LayoutConfig,
) -> LayoutResult {
    // Step 3a: Vertical edge length minimization with grouping
    let y_positions = compute_y_coordinates(upward_repr, column_assignment, config);

    // Build layout nodes
    let layout_nodes = build_layout_nodes(upward_repr, column_assignment, &y_positions, config);

    // Build layout edges with 4-sided routing
    let layout_edges = build_layout_edges(upward_repr, column_assignment, &layout_nodes, config);

    // Calculate dimensions
    let width = layout_nodes
        .values()
        .map(|n| n.x + n.width)
        .fold(0.0, f64::max)
        + config.spacing_box_box;

    let height = layout_nodes
        .values()
        .map(|n| n.y + n.height)
        .fold(0.0, f64::max)
        + config.spacing_box_box;

    LayoutResult {
        nodes: layout_nodes,
        edges: layout_edges,
        width,
        height,
    }
}

/// Compute Y coordinates using grouping algorithm (Algorithm 2)
fn compute_y_coordinates(
    upward_repr: &UpwardPlanarRepr,
    column_assignment: &ColumnAssignment,
    config: &LayoutConfig,
) -> HashMap<NodeIndex, f64> {
    let topo_order = get_topological_order(upward_repr);
    let groups = compute_node_groups(upward_repr, &topo_order);

    let mut y_positions = HashMap::new();
    let mut current_y = config.spacing_box_box;

    // Process groups in order
    for group in groups {
        let mut max_required_y = current_y;

        // Find minimum Y for this group based on predecessors
        for &node_idx in &group {
            match upward_repr.graph[node_idx] {
                NodeType::SuperSource | NodeType::SuperSink => continue,
                _ => {}
            }

            for edge in upward_repr
                .graph
                .edges_directed(node_idx, Direction::Incoming)
            {
                let source = edge.source();
                if let Some(&source_y) = y_positions.get(&source) {
                    let required_y = source_y + config.min_node_height + config.spacing_box_box;
                    max_required_y = max_required_y.max(required_y);
                }
            }
        }

        // Assign Y to all nodes in group (aligned at top)
        for &node_idx in &group {
            y_positions.insert(node_idx, max_required_y);
        }

        current_y = max_required_y + config.min_node_height + config.spacing_box_box;
    }

    y_positions
}

/// Compute node groups for vertical alignment (simplified Algorithm 2)
fn compute_node_groups(
    upward_repr: &UpwardPlanarRepr,
    topo_order: &[NodeIndex],
) -> Vec<HashSet<NodeIndex>> {
    let mut groups = Vec::new();
    let mut assigned = HashSet::new();

    for &node_idx in topo_order {
        match upward_repr.graph[node_idx] {
            NodeType::SuperSource | NodeType::SuperSink => {
                assigned.insert(node_idx);
                continue;
            }
            _ => {}
        }

        if assigned.contains(&node_idx) {
            continue;
        }

        let mut group = HashSet::new();
        group.insert(node_idx);
        assigned.insert(node_idx);

        // Try to add nodes with shared successors
        let successors: HashSet<NodeIndex> = upward_repr
            .graph
            .edges_directed(node_idx, Direction::Outgoing)
            .map(|e| e.target())
            .collect();

        for &succ in &successors {
            for edge in upward_repr.graph.edges_directed(succ, Direction::Incoming) {
                let pred = edge.source();
                if !assigned.contains(&pred) && pred != node_idx {
                    let would_cycle = group.iter().any(|&g_node| {
                        has_path(&upward_repr.graph, pred, g_node)
                            || has_path(&upward_repr.graph, g_node, pred)
                    });

                    if !would_cycle {
                        group.insert(pred);
                        assigned.insert(pred);
                    }
                }
            }
        }

        groups.push(group);
    }

    groups
}

fn has_path(
    graph: &petgraph::stable_graph::StableGraph<NodeType, ()>,
    from: NodeIndex,
    to: NodeIndex,
) -> bool {
    let mut visited = HashSet::new();
    let mut queue = std::collections::VecDeque::new();
    queue.push_back(from);
    visited.insert(from);

    while let Some(node) = queue.pop_front() {
        if node == to {
            return true;
        }
        for edge in graph.edges_directed(node, Direction::Outgoing) {
            let target = edge.target();
            if !visited.contains(&target) {
                visited.insert(target);
                queue.push_back(target);
            }
        }
    }
    false
}

fn get_topological_order(upward_repr: &UpwardPlanarRepr) -> Vec<NodeIndex> {
    let mut in_degree: HashMap<NodeIndex, usize> = HashMap::new();
    let mut queue = std::collections::VecDeque::new();
    let mut result = Vec::new();

    for node_idx in upward_repr.graph.node_indices() {
        let degree = upward_repr
            .graph
            .edges_directed(node_idx, Direction::Incoming)
            .count();
        in_degree.insert(node_idx, degree);
        if degree == 0 {
            queue.push_back(node_idx);
        }
    }

    while let Some(node) = queue.pop_front() {
        result.push(node);

        for edge in upward_repr.graph.edges_directed(node, Direction::Outgoing) {
            let target = edge.target();
            let degree = in_degree.get_mut(&target).unwrap();
            *degree -= 1;
            if *degree == 0 {
                queue.push_back(target);
            }
        }
    }

    result
}

fn build_layout_nodes(
    upward_repr: &UpwardPlanarRepr,
    column_assignment: &ColumnAssignment,
    y_positions: &HashMap<NodeIndex, f64>,
    config: &LayoutConfig,
) -> HashMap<NodeIndex, LayoutNode> {
    let mut layout_nodes = HashMap::new();

    for (node_idx, node_type) in upward_repr.graph.node_weights().enumerate() {
        let node_idx = NodeIndex::new(node_idx);

        let original_node = match node_type {
            NodeType::Original(node) => node,
            _ => continue,
        };

        let column = *column_assignment.node_columns.get(&node_idx).unwrap_or(&0);
        let y = *y_positions.get(&node_idx).unwrap_or(&0.0);
        let x = column as f64 * (config.node_width + config.spacing_box_box);

        layout_nodes.insert(
            node_idx,
            LayoutNode {
                id: original_node.id.clone(),
                node_type: original_node.node_type.clone(),
                x,
                y,
                width: config.node_width,
                height: config.min_node_height,
                column,
            },
        );
    }

    layout_nodes
}

fn build_layout_edges(
    upward_repr: &UpwardPlanarRepr,
    column_assignment: &ColumnAssignment,
    layout_nodes: &HashMap<NodeIndex, LayoutNode>,
    config: &LayoutConfig,
) -> Vec<LayoutEdge> {
    let mut layout_edges = Vec::new();

    for edge in upward_repr.graph.edge_references() {
        let source_idx = edge.source();
        let target_idx = edge.target();

        let source_node = match layout_nodes.get(&source_idx) {
            Some(n) => n,
            None => continue,
        };
        let target_node = match layout_nodes.get(&target_idx) {
            Some(n) => n,
            None => continue,
        };

        let edge_col = *column_assignment
            .edge_columns
            .get(&(source_idx, target_idx))
            .unwrap_or(&source_node.column);

        // Build edge segments with smart port selection
        let segments = build_smart_edge_segments(source_node, target_node, edge_col, config);

        layout_edges.push(LayoutEdge {
            source: source_idx,
            target: target_idx,
            segments,
            column: edge_col,
        });
    }

    layout_edges
}

#[derive(Debug, PartialEq)]
enum PortSide {
    Top,
    Bottom,
    Left,
    Right,
}

/// Router that selects the best side for entry/exit based on column geometry
fn build_smart_edge_segments(
    source: &LayoutNode,
    target: &LayoutNode,
    edge_col: i32,
    config: &LayoutConfig,
) -> Vec<EdgeSegment> {
    let mut segments = Vec::new();

    // 1. Determine Source Exit Port
    let src_side = if edge_col > source.column {
        PortSide::Right
    } else if edge_col < source.column {
        PortSide::Left
    } else {
        PortSide::Bottom
    };

    // 2. Determine Target Entry Port
    let tgt_side = if edge_col > target.column {
        PortSide::Right
    } else if edge_col < target.column {
        PortSide::Left
    } else {
        PortSide::Top
    };

    // Calculate Port Coordinates
    let (start_x, start_y) = get_port_coords(source, &src_side);
    let (end_x, end_y) = get_port_coords(target, &tgt_side);

    let edge_x =
        edge_col as f64 * (config.node_width + config.spacing_box_box) + config.node_width / 2.0;

    // Define vertical routing range
    // We start routing a bit below the source (or at its Y center) and end a bit above the target
    let route_start_y = match src_side {
        PortSide::Bottom => start_y + config.spacing_edge_box, // Drop down
        _ => start_y,                                          // Horizontal exit
    };

    let route_end_y = match tgt_side {
        PortSide::Top => end_y - config.spacing_edge_box, // Come from above
        _ => end_y,                                       // Horizontal entry
    };

    // --- Build Segments ---

    let mut curr_x = start_x;
    let mut curr_y = start_y;

    // Segment 1: Stub leaving the source
    match src_side {
        PortSide::Bottom => {
            segments.push(EdgeSegment {
                from_x: curr_x,
                from_y: curr_y,
                to_x: curr_x,
                to_y: route_start_y,
            });
            curr_y = route_start_y;
        }
        PortSide::Right => {
            let stub_x = source.x + source.width + config.spacing_edge_box;
            segments.push(EdgeSegment {
                from_x: curr_x,
                from_y: curr_y,
                to_x: stub_x,
                to_y: curr_y,
            });
            curr_x = stub_x;
        }
        PortSide::Left => {
            let stub_x = source.x - config.spacing_edge_box;
            segments.push(EdgeSegment {
                from_x: curr_x,
                from_y: curr_y,
                to_x: stub_x,
                to_y: curr_y,
            });
            curr_x = stub_x;
        }
        _ => {}
    }

    // Segment 2: Horizontal move to Edge Column
    if (curr_x - edge_x).abs() > 0.1 {
        segments.push(EdgeSegment {
            from_x: curr_x,
            from_y: curr_y,
            to_x: edge_x,
            to_y: curr_y,
        });
        curr_x = edge_x;
    }

    // Segment 3: Vertical move along Edge Column
    // Move from current Y (source level) to target level
    if (curr_y - route_end_y).abs() > 0.1 {
        segments.push(EdgeSegment {
            from_x: curr_x,
            from_y: curr_y,
            to_x: curr_x,
            to_y: route_end_y,
        });
        curr_y = route_end_y;
    }

    // Segment 4: Horizontal move to Target
    let target_entry_x = match tgt_side {
        PortSide::Right => target.x + target.width + config.spacing_edge_box,
        PortSide::Left => target.x - config.spacing_edge_box,
        _ => end_x, // For Top port, we align with the port X
    };

    if (curr_x - target_entry_x).abs() > 0.1 {
        segments.push(EdgeSegment {
            from_x: curr_x,
            from_y: curr_y,
            to_x: target_entry_x,
            to_y: curr_y,
        });
        curr_x = target_entry_x;
    }

    // Segment 5: Stub entering the target
    segments.push(EdgeSegment {
        from_x: curr_x,
        from_y: curr_y,
        to_x: end_x,
        to_y: end_y,
    });

    segments
}

fn get_port_coords(node: &LayoutNode, side: &PortSide) -> (f64, f64) {
    match side {
        PortSide::Top => (node.x + node.width / 2.0, node.y),
        PortSide::Bottom => (node.x + node.width / 2.0, node.y + node.height),
        PortSide::Left => (node.x, node.y + node.height / 2.0),
        PortSide::Right => (node.x + node.width, node.y + node.height / 2.0),
    }
}
