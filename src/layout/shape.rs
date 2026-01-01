// ============================================================================
// shape.rs - Step 2: Column assignment (Algorithm 1)
// ============================================================================

use crate::types::*;
use petgraph::Direction;
use petgraph::stable_graph::NodeIndex;
use petgraph::visit::EdgeRef;
use std::collections::HashMap;

/// Compute column assignment using Algorithm 1 from the paper
pub fn compute_column_assignment(upward_repr: &UpwardPlanarRepr) -> ColumnAssignment {
    let mut node_columns = HashMap::new();
    let mut edge_columns = HashMap::new();

    // Topological order starting from super source
    let topo_order = topological_order(upward_repr);

    // Column list - using doubly linked list concept via HashMap
    let mut columns = ColumnList::new();

    // Process nodes in topological order
    for node_idx in topo_order {
        // Skip super source/sink in final assignment
        match upward_repr.graph[node_idx] {
            NodeType::SuperSource => {
                node_columns.insert(node_idx, 0);
                // Initialize outgoing edges around column 0
                let outgoing = &upward_repr.outgoing_order[&node_idx];
                let count = outgoing.len() as i32;
                let left = count / 2;

                for (i, &target) in outgoing.iter().enumerate() {
                    let col = (i as i32) - left;
                    edge_columns.insert((node_idx, target), col);
                    columns.ensure_column(col);
                }
                continue;
            }
            NodeType::SuperSink => continue,
            _ => {}
        }

        // Get columns of incoming edges
        let incoming_cols: Vec<i32> = upward_repr
            .incoming_order
            .get(&node_idx)
            .map(|sources| {
                sources
                    .iter()
                    .filter_map(|&src| edge_columns.get(&(src, node_idx)).copied())
                    .collect()
            })
            .unwrap_or_default();

        // Compute median column
        let median_col = compute_median(&incoming_cols);
        node_columns.insert(node_idx, median_col);

        // Get outgoing edges count
        let out_degree = upward_repr
            .outgoing_order
            .get(&node_idx)
            .map(|v| v.len())
            .unwrap_or(0);

        if out_degree > 0 {
            // Shift columns to make space
            let left_shift = out_degree / 2;
            let right_shift = out_degree - left_shift - 1;

            columns.shift_left(median_col, left_shift as i32);
            columns.shift_right(median_col, right_shift as i32);

            // Assign outgoing edges to columns symmetrically
            let start_col = median_col - (left_shift as i32);

            if let Some(outgoing) = upward_repr.outgoing_order.get(&node_idx) {
                for (i, &target) in outgoing.iter().enumerate() {
                    let edge_col = start_col + (i as i32);
                    edge_columns.insert((node_idx, target), edge_col);
                    columns.ensure_column(edge_col);
                }
            }
        }
    }

    // Normalize columns to start from 0
    normalize_columns(&mut node_columns, &mut edge_columns);

    ColumnAssignment {
        node_columns,
        edge_columns,
    }
}

/// Topological order using BFS from super source
fn topological_order(upward_repr: &UpwardPlanarRepr) -> Vec<NodeIndex> {
    let mut in_degree: HashMap<NodeIndex, usize> = HashMap::new();
    let mut queue = std::collections::VecDeque::new();
    let mut result = Vec::new();

    // Calculate in-degrees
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

/// Compute median of a list of integers
fn compute_median(values: &[i32]) -> i32 {
    if values.is_empty() {
        return 0;
    }
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    sorted[sorted.len() / 2]
}

/// Column list for efficient shifting operations
struct ColumnList {
    columns: HashMap<i32, bool>,
}

impl ColumnList {
    fn new() -> Self {
        ColumnList {
            columns: HashMap::new(),
        }
    }

    fn ensure_column(&mut self, col: i32) {
        self.columns.insert(col, true);
    }

    fn shift_left(&mut self, from_col: i32, amount: i32) {
        let mut to_shift: Vec<i32> = self
            .columns
            .keys()
            .filter(|&&c| c < from_col)
            .copied()
            .collect();
        to_shift.sort_unstable();
        to_shift.reverse();

        for col in to_shift {
            self.columns.remove(&col);
            self.columns.insert(col - amount, true);
        }
    }

    fn shift_right(&mut self, from_col: i32, amount: i32) {
        let mut to_shift: Vec<i32> = self
            .columns
            .keys()
            .filter(|&&c| c > from_col)
            .copied()
            .collect();
        to_shift.sort_unstable();

        for col in to_shift {
            self.columns.remove(&col);
            self.columns.insert(col + amount, true);
        }
    }
}

/// Normalize columns to start from 0
fn normalize_columns(
    node_columns: &mut HashMap<NodeIndex, i32>,
    edge_columns: &mut HashMap<(NodeIndex, NodeIndex), i32>,
) {
    let min_col = node_columns
        .values()
        .chain(edge_columns.values())
        .min()
        .copied()
        .unwrap_or(0);

    if min_col < 0 {
        for col in node_columns.values_mut() {
            *col -= min_col;
        }
        for col in edge_columns.values_mut() {
            *col -= min_col;
        }
    }
}

// ============================================================================
