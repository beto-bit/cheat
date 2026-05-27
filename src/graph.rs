use petgraph::dot::{Config, Dot};
use petgraph::graph::DiGraph;
use std::path::Path;

// Assuming AutomataGraph is defined similarly to this:
pub type AutomataGraph = DiGraph<String, char>;

pub fn generate_graph<A, P>(automata: A, initial_state: &str, end_states: &[String], path: P)
where
    A: Into<AutomataGraph>,
    P: AsRef<Path>,
{
    let graph = automata.into();
    let _path = path.as_ref();

    let binding = &|_, (_, weight)| {
        // Re-create the label from the node's String weight
        let mut attrs = vec![format!(r#"label = "{}""#, weight)];

        // Match against the initial state string
        if weight == initial_state {
            attrs.push("style = filled".to_string());
            attrs.push("fillcolor = blue".to_string());
            attrs.push("fontcolor = white".to_string());
        }

        // Match against the collection of end state strings
        if end_states.contains(weight) {
            attrs.push("shape = doublecircle".to_string());
        } else {
            attrs.push("shape = circle".to_string());
        }

        attrs.join(", ")
    };

    // Create the Graphviz DOT generator
    let dot = Dot::with_attr_getters(
        &graph,
        &[
            Config::NodeNoLabel,
            Config::RankDir(petgraph::dot::RankDir::LR),
        ], // Skip default labels to prevent duplicates
        &|_, _| String::new(), // Leave edge attributes blank/default
        &binding,
    );

    // Write the DOT file to the specified path
    if let Err(e) = std::fs::write(_path, format!("{}", dot)) {
        eprintln!("Warning: Could not write DOT file to {:?}: {}", _path, e);
    }

    // Using {} instead of {:?} is highly recommended for `Dot`
    // because it prints the actual formatted Graphviz string.
    println!("{}", dot);
}
