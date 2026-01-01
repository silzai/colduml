use anyhow::Result;
use clap::{Arg, Command};
use std::fs;

mod layout;
mod parser;
mod render;
mod types;

use crate::layout::compute_column_layout;
use crate::render::render_svg;

fn main() -> Result<()> {
    let matches = Command::new("better-diagram")
        .version("0.1")
        .author("Basil Saeed basilsaeed101<..at..>gmail.com")
        .about("Make diagrams that please you.")
        .long_about(
            "
Make diagrams that use a grid to layout elements using plantuml code.

Examples:
    better-diagram -f diagram.puml
    better-diagram --file diagram.puml
            ",
        )
        .arg(
            Arg::new("file")
                .short('f')
                .long("file")
                .value_name("FILE")
                .help("plantuml file to parse")
                .long_help("Read plantuml file from file system."),
        )
        .get_matches();

    // Read file from clap arg and store in puml_content
    let puml_content = if let Some(file) = matches.get_one::<String>("file") {
        fs::read_to_string(file)
            .map_err(|e| anyhow::anyhow!("Failed to read program file '{}': {}", file, e))?
    } else {
        unreachable!("Ensure file is provided");
    };

    // Construct graph
    let graph = parser::parse_puml(&puml_content)
        .map_err(|e| anyhow::anyhow!("Failed to parse PlantUML: {}", e))?;

    // generate layout from graph
    let result = compute_column_layout(&graph, None);

    // generate svg from layout
    render_svg(&result, "graph.svg")?;
    Ok(())
}
