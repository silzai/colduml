use crate::types::Node;
use anyhow::Result;
use pest::Parser;
use pest_derive::Parser;
use petgraph::stable_graph::NodeIndex;
use petgraph::stable_graph::StableGraph;
use std::collections::HashMap;

#[derive(Parser)]
#[grammar = "plantuml.pest"]
struct PumlParser;

// Store as pest, walk the pairs then generate graph
pub fn parse_puml(puml_content: &str) -> Result<StableGraph<Node, ()>> {
    let mut pairs = PumlParser::parse(Rule::file, &puml_content)?;
    let program_pair = pairs.next().unwrap();
    // Initialize graph
    let mut graph = StableGraph::<Node, ()>::new();
    // Initialize a node_map because nodes and edges are added in separate blocks below
    let mut node_map: HashMap<String, NodeIndex> = HashMap::new();
    // walk the pairs and add nodes and edges
    for rule_pair in program_pair.into_inner() {
        match rule_pair.as_rule() {
            Rule::deployment_element => {
                // get identifier for element to add to graph Node
                let mut inner = rule_pair.into_inner();
                let node_type = String::from(inner.next().unwrap().as_str()); // ignore the element type
                let node_id = String::from(inner.next().unwrap().as_str());
                let idx = graph.add_node(Node {
                    id: node_id.clone(),
                    node_type: node_type,
                    x: 0,
                    y: 0,
                });
                node_map.insert(node_id, idx);
            }
            Rule::relationship => {
                let mut inner = rule_pair.into_inner();
                let src_id = inner.next().unwrap().as_str();
                let _ = inner.next().unwrap(); // ignore the arrow for now
                let dest_id = inner.next().unwrap().as_str();
                // fetching the node index from node_map
                let src_idx = node_map.get(src_id).expect("unknown source node");
                let dst_idx = node_map.get(dest_id).expect("unknown destination node");

                graph.add_edge(*src_idx, *dst_idx, ());
            }
            _ => continue,
        }
    }
    Ok(graph)
}
