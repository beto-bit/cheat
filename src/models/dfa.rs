use std::{collections::HashMap, path::Path};

use petgraph::Graph;

use crate::graph::AutomataGraph;

#[derive(Debug, Clone)]
pub struct DFA {
    states: Vec<String>,
    alphabet: Vec<char>,
    transitions: Vec<(String, char, String)>,
    initial_state: String,
    final_states: Vec<String>,
}

impl DFA {
    /// # Errors
    ///
    /// Will return `Err` if there is a malformation of states, alphabet or transitions.
    pub fn new(
        states: Vec<String>,
        alphabet: Vec<char>,
        transitions: Vec<(String, char, String)>,
        initial_state: String,
        final_states: Vec<String>,
    ) -> Result<DFA, &'static str> {
        // Check that the initial state is in the set of states
        if !states.contains(&initial_state) {
            return Err("Initial state must be one of the states");
        }

        // Check that all final states are in the set of states
        for final_state in &final_states {
            if !states.contains(final_state) {
                return Err("All final states must be one of the states");
            }
        }

        // Check that all transitions are valid
        for (from_state, transition_symbol, to_state) in &transitions {
            if !states.contains(from_state) {
                return Err("All from states in transitions must be one of the states");
            }
            if !alphabet.contains(transition_symbol) {
                return Err("All transition symbols must be in the alphabet");
            }
            if !states.contains(to_state) {
                return Err("All to states in transitions must be one of the states");
            }
        }

        Ok(DFA {
            states,
            alphabet,
            transitions,
            initial_state,
            final_states,
        })
    }

    #[must_use]
    pub fn accepts(&self, input: &str) -> bool {
        let mut current_state = &self.initial_state;

        for symbol in input.chars() {
            let transition = self
                .transitions
                .iter()
                .find(|(from_state, transition_symbol, _)| {
                    from_state == current_state && *transition_symbol == symbol
                });

            if let Some((_, _, to_state)) = transition {
                current_state = to_state;
            } else {
                return false;
            }
        }

        self.final_states.contains(current_state)
    }

    pub fn generate_graph(&self, path: impl AsRef<Path>) {
        crate::graph::generate_graph(self.clone(), &self.initial_state, &self.final_states, path);
    }
}

impl From<DFA> for AutomataGraph {
    fn from(dfa: DFA) -> Self {
        let mut graph = Graph::new();

        let map: HashMap<_, _> = dfa
            .states
            .into_iter()
            .map(|st| (st.clone(), graph.add_node(st)))
            .collect();

        for (start, sym, end) in dfa.transitions {
            graph.add_edge(*map.get(&start).unwrap(), *map.get(&end).unwrap(), sym);
        }

        graph
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_accepts() {
        let afd = DFA::new(
            vec!["q0".into(), "q1".into()],
            vec!['a', 'b'],
            vec![
                ("q0".into(), 'a', "q1".into()),
                ("q1".into(), 'b', "q0".into()),
            ],
            "q0".into(),
            vec!["q0".into()],
        )
        .expect("Invalid AFD");

        assert!(afd.accepts("ab"));
        assert!(afd.accepts("abab"));
        assert!(!afd.accepts("a"));
        assert!(!afd.accepts("b"));
        assert!(!afd.accepts("aba"));
    }

    #[test]
    fn test_accepts2() {
        let states = vec!["q0".into(), "q1".into(), "q2".into()];
        let alphabet = vec!['a', 'b'];
        let transitions = vec![
            ("q0".into(), 'a', "q1".into()),
            ("q0".into(), 'b', "q2".into()),
            ("q1".into(), 'a', "q1".into()),
            ("q2".into(), 'b', "q2".into()),
        ];
        let initial_state = "q0".into();
        let final_states = vec!["q1".into(), "q2".into()];

        let afd = DFA::new(states, alphabet, transitions, initial_state, final_states)
            .expect("Invalid AFD");

        assert!(afd.accepts("a"));
        assert!(afd.accepts("aaaaaa"));
        assert!(afd.accepts("b"));
        assert!(afd.accepts("bbbbbb"));
        assert!(!afd.accepts("ab"));
    }

    #[test]
    fn test_accepts_empty_string() {
        let afd = DFA::new(
            vec!["q0".into(), "q1".into()],
            vec!['a', 'b'],
            vec![
                ("q0".into(), 'a', "q1".into()),
                ("q1".into(), 'b', "q0".into()),
            ],
            "q0".into(),
            vec!["q1".into()],
        )
        .expect("Invalid AFD");

        assert!(!afd.accepts(""));
    }
}
