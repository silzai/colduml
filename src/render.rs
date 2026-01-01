// ============================================================================
// render.rs - SVG rendering for LayoutResult (svg crate only)
// ============================================================================

use std::fs::File;
use std::io::Write;

use svg::Document;
use svg::node::element::path::Data;
use svg::node::element::*;

use crate::types::{LayoutEdge, LayoutNode, LayoutResult};

// ----------------------------------------------------------------------------
// Public API
// ----------------------------------------------------------------------------

pub fn render_svg(layout: &LayoutResult, output_path: &str) -> std::io::Result<()> {
    let mut document = Document::new()
        .set("viewBox", (0, 0, layout.width, layout.height))
        .set("width", layout.width)
        .set("height", layout.height);

    document = document.add(build_defs());

    // Background
    document = document.add(
        Rectangle::new()
            .set("x", 0)
            .set("y", 0)
            .set("width", layout.width)
            .set("height", layout.height)
            .set("fill", "#FAFAFA"),
    );

    // Edges first
    for edge in &layout.edges {
        document = document.add(render_edge(edge));
    }

    // Nodes
    for node in layout.nodes.values() {
        document = document.add(render_node(node));
    }

    let mut file = File::create(output_path)?;
    write!(file, "{document}")?;
    Ok(())
}

// ----------------------------------------------------------------------------
// SVG Definitions
// ----------------------------------------------------------------------------

fn build_defs() -> Definitions {
    // ----- Drop shadow filter (manual composition) -----
    let shadow_filter = Filter::new()
        .set("id", "shadow")
        .set("x", "-20%")
        .set("y", "-20%")
        .set("width", "140%")
        .set("height", "140%")
        .add(
            FilterEffectGaussianBlur::new()
                .set("in", "SourceAlpha")
                .set("stdDeviation", 3)
                .set("result", "blur"),
        )
        .add(
            FilterEffectOffset::new()
                .set("in", "blur")
                .set("dx", 2)
                .set("dy", 2)
                .set("result", "offsetBlur"),
        )
        .add(
            FilterEffectFlood::new()
                .set("flood-color", "#000")
                .set("flood-opacity", 0.2)
                .set("result", "shadowColor"),
        )
        .add(
            FilterEffectComposite::new()
                .set("in", "shadowColor")
                .set("in2", "offsetBlur")
                .set("operator", "in")
                .set("result", "shadow"),
        )
        .add(
            FilterEffectMerge::new()
                .add(FilterEffectMergeNode::new().set("in", "shadow"))
                .add(FilterEffectMergeNode::new().set("in", "SourceGraphic")),
        );

    // ----- Node gradient -----
    let gradient = LinearGradient::new()
        .set("id", "nodeGradient")
        .set("x1", "0%")
        .set("y1", "0%")
        .set("x2", "0%")
        .set("y2", "100%")
        .add(Stop::new().set("offset", "0%").set("stop-color", "#E3F2FD"))
        .add(
            Stop::new()
                .set("offset", "100%")
                .set("stop-color", "#BBDEFB"),
        );

    // ----- Arrow marker -----
    let marker = Marker::new()
        .set("id", "arrow")
        .set("markerWidth", 10)
        .set("markerHeight", 10)
        .set("refX", 8)
        .set("refY", 3)
        .set("orient", "auto")
        .set("markerUnits", "strokeWidth")
        .add(
            Polygon::new()
                .set("points", "0,0 0,6 9,3")
                .set("fill", "#555"),
        );

    Definitions::new()
        .add(shadow_filter)
        .add(gradient)
        .add(marker)
}

// ----------------------------------------------------------------------------
// Nodes
// ----------------------------------------------------------------------------

fn render_node(node: &LayoutNode) -> Group {
    let rect = Rectangle::new()
        .set("x", node.x)
        .set("y", node.y)
        .set("width", node.width)
        .set("height", node.height)
        .set("rx", 6)
        .set("ry", 6)
        .set("fill", "url(#nodeGradient)")
        .set("stroke", "#1E88E5")
        .set("stroke-width", 1.2)
        .set("filter", "url(#shadow)");

    let label = Text::new(node.id.clone())
        .set("x", node.x + node.width / 2.0)
        .set("y", node.y + node.height / 2.0 + 4.0)
        .set("text-anchor", "middle")
        .set("font-family", "Inter, Arial, sans-serif")
        .set("font-size", 12)
        .set("fill", "#0D47A1");

    Group::new().add(rect).add(label)
}

// ----------------------------------------------------------------------------
// Edges
// ----------------------------------------------------------------------------

fn render_edge(edge: &LayoutEdge) -> Path {
    let mut data = Data::new();

    if let Some(first) = edge.segments.first() {
        data = data.move_to((first.from_x, first.from_y));
        for seg in &edge.segments {
            data = data.line_to((seg.to_x, seg.to_y));
        }
    }

    Path::new()
        .set("d", data)
        .set("fill", "none")
        .set("stroke", "#555")
        .set("stroke-width", 1.4)
        .set("marker-end", "url(#arrow)")
}
