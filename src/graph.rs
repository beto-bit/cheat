use std::path::Path;

use petgraph::Graph;
use petgraph::dot::Dot;

pub type AutomataGraph = Graph<String, char>;

pub fn generate_graph<A, P>(automata: A, path: P)
where
    A: Into<AutomataGraph>,
    P: AsRef<Path>,
{
    let graph = automata.into();
    let _path = path.as_ref();

    let dot = Dot::new(&graph);
    println!("{dot:?}");
}
