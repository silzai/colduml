pub mod metrics;
pub mod shape;
pub mod topology;

use crate::types::*;
use petgraph::stable_graph::StableGraph;

pub fn compute_column_layout(
    graph: &StableGraph<Node, ()>,
    config: Option<LayoutConfig>,
) -> LayoutResult {
    let config = config.unwrap_or_default();

    // Step 1: Topology - Upward planarization with crossing minimization
    let upward_repr = topology::compute_upward_planarization(graph);

    // Step 2: Shape - Column assignment with local symmetry
    let column_assignment = shape::compute_column_assignment(&upward_repr);

    // Step 3: Metrics - Coordinate assignment (vertical then horizontal)
    let layout = metrics::compute_coordinates(&upward_repr, &column_assignment, &config);

    layout
}
