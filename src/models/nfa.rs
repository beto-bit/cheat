use std::collections::HashMap;
use std::path::Path;

use log::debug;
use petgraph::Graph;

use crate::graph::AutomataGraph;
use crate::models::dfa::DFA;
use crate::utils::calculate_hash;

#[derive(Debug, Clone)]
pub struct NFA {
    states: Vec<String>,
    alphabet: Vec<char>,
    transitions: Vec<(String, char, Vec<String>)>,
    initial_state: String,
    final_states: Vec<String>,
}

#[macro_export]
macro_rules! nfa {
    (
        // Initial state
        start($start:ident),

        // Final states
        final($($fin:ident),* $(,)?),

        // Transitions
        $(
            $src:ident => $sym:expr => $dst:ident
        ),* $(,)?
    ) => {{
        let mut states = std::collections::HashSet::new();
        let mut alphabet = std::collections::HashSet::new();
        let mut final_states = std::collections::HashSet::new();
        let mut transitions_map = std::collections::HashMap::<(String, char), Vec<String>>::new();

        let initial_state = stringify!($start).to_string();
        states.insert(initial_state.clone());

        // Register final states
        $(
            let final_state = stringify!($fin).to_string();
            states.insert(final_state.clone());
            final_states.insert(final_state);
        )*

        // Register transitions
        $(
            let src = stringify!($src).to_string();
            let dst = stringify!($dst).to_string();
            states.insert(src.clone());
            states.insert(dst.clone());

            let sym = match $sym.to_string().as_str() {
                "ε" => 'ε',
                s if s.len() == 1 => s.chars().next().unwrap(),
                _ => panic!("Transition symbol must be a single character or ε"),
            };

            if sym != 'ε' {
                alphabet.insert(sym);
            }

            transitions_map
                .entry((src, sym))
                .or_insert_with(Vec::new)
                .push(dst);
        )*

        let transitions = transitions_map
            .into_iter()
            .map(|((from_state, transition_symbol), to_states)| {
                (from_state, transition_symbol, to_states)
            })
            .collect();

        // This is just style
        let mut states: Vec<_> = states.into_iter().collect();
        states.sort();

        let mut alphabet: Vec<_> = alphabet.into_iter().collect();
        alphabet.sort();

        let mut final_states: Vec<_> = final_states.into_iter().collect();
        final_states.sort();

        NFA::new(
            states,
            alphabet,
            transitions,
            initial_state,
            final_states,
        ).expect("Invalid NFA")
    }};
}

impl NFA {
    /// # Errors
    ///
    /// Will return `Err` if there is a malformation of states, alphabet or transitions.
    pub fn new(
        states: Vec<String>,
        alphabet: Vec<char>,
        transitions: Vec<(String, char, Vec<String>)>,
        initial_state: String,
        final_states: Vec<String>,
    ) -> Result<NFA, &'static str> {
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
        for (from_state, transition_symbol, to_states) in &transitions {
            if !states.contains(from_state) {
                return Err("All from states in transitions must be one of the states");
            }
            if !alphabet.contains(transition_symbol) && *transition_symbol != 'ε' {
                return Err("All transition symbols must be in the alphabet");
            }
            for to_state in to_states {
                if !states.contains(to_state) {
                    return Err("All to states in transitions must be one of the states");
                }
            }
        }

        Ok(NFA {
            states,
            alphabet,
            transitions,
            initial_state,
            final_states,
        })
    }

    #[must_use]
    pub fn initial_state(&self) -> &str {
        &self.initial_state
    }

    #[must_use]
    pub fn final_states(&self) -> &[String] {
        &self.final_states
    }

    #[must_use]
    pub fn accepts(&self, input: &str) -> bool {
        let initial_state = self.initial_state.clone();
        let states = input
            .chars()
            .fold(self.epsilon_closure(&[initial_state]), |states, sym| {
                self.d_transitions(&states, sym)
            });

        // S ∩ F != Ø
        self.final_states.iter().any(|sym| states.contains(sym))
    }

    #[must_use]
    pub fn epsilon_closure(&self, states: &[String]) -> Vec<String> {
        let mut closure = states.to_vec();
        let mut stack = states.to_vec();

        while let Some(state) = stack.pop() {
            for (from_state, transition_symbol, to_states) in &self.transitions {
                if from_state == &state && *transition_symbol == 'ε' {
                    for to_state in to_states {
                        if !closure.contains(to_state) {
                            closure.push(to_state.clone());
                            stack.push(to_state.clone());
                        }
                    }
                }
            }
        }

        closure.sort();
        closure
    }

    #[must_use]
    pub fn move_on_symbol(&self, states: &[String], symbol: char) -> Vec<String> {
        let mut result = Vec::new();

        for state in states {
            for (from_state, transition_symbol, to_states) in &self.transitions {
                if from_state == state && *transition_symbol == symbol {
                    for to_state in to_states {
                        if !result.contains(to_state) {
                            result.push(to_state.clone());
                        }
                    }
                }
            }
        }

        result.sort();
        result
    }

    #[must_use]
    pub fn d_transitions(&self, states: &[String], symbol: char) -> Vec<String> {
        let move_result = self.move_on_symbol(states, symbol);
        self.epsilon_closure(&move_result)
    }

    pub fn generate_graph(&self, path: impl AsRef<Path>) {
        crate::graph::generate_graph(self.clone(), &self.initial_state, &self.final_states, path);
    }
}

impl From<NFA> for DFA {
    fn from(nfa: NFA) -> Self {
        let initial_subset = nfa.epsilon_closure(std::slice::from_ref(&nfa.initial_state));

        // Names to state labels
        let mut state_dictionary = HashMap::new();
        state_dictionary.insert(calculate_hash(&initial_subset), "S0".to_string());

        let mut final_states = vec![];

        // Check if initial state is also a final state
        if initial_subset
            .iter()
            .any(|st| nfa.final_states.contains(st))
        {
            final_states.push("S0".to_string());
        }

        let mut subsets = vec![(initial_subset, false)];
        let mut transitions = vec![];

        while subsets.iter().any(|(_, mark)| !mark) {
            // Find first unmarked subset
            let (idx, subset) = subsets
                .iter()
                .enumerate()
                .find(|(_, (_, mark))| !mark)
                .map(|(idx, (val, _))| (idx, val.clone()))
                .unwrap();

            // Mark it
            subsets[idx].1 = true;

            for sym in &nfa.alphabet {
                let new_subset = nfa.d_transitions(&subset, *sym);

                // Ignore empty states
                if new_subset.is_empty() {
                    continue;
                }

                // Create labels to avoid reference issues later
                let start_state = state_dictionary
                    .get(&calculate_hash(&subset))
                    .expect("This shouldn't be possible")
                    .clone();

                let label = format!("S{}", state_dictionary.len());
                let end_state = state_dictionary
                    .entry(calculate_hash(&new_subset))
                    .or_insert(label)
                    .clone();

                // Check for final states
                if new_subset.iter().any(|st| nfa.final_states.contains(st)) {
                    final_states.push(end_state.clone());
                }

                // Is not contained
                if !subsets
                    .iter()
                    .map(|(sub, _)| sub)
                    .any(|sub| sub == &new_subset)
                {
                    subsets.push((new_subset, false));
                }

                transitions.push((start_state, *sym, end_state));
            }
        }

        // New Transitions vs. Subsets
        for (subset, _) in subsets {
            let tran = state_dictionary
                .get(&calculate_hash(&subset))
                .expect("Subset not found");
            debug!("{tran:4} := {subset:?}");
        }

        // Transitions debug
        for (start, sym, end) in &transitions {
            debug!("{start} -> {sym} -> {end}");
        }

        let alphabet = nfa.alphabet;

        DFA::new(
            state_dictionary.into_values().collect(),
            alphabet,
            transitions,
            "S0".to_string(),
            final_states,
        )
        .expect("Somehow, this failed")
    }
}

impl From<NFA> for AutomataGraph {
    fn from(nfa: NFA) -> Self {
        let mut graph = Graph::new();

        let map: HashMap<_, _> = nfa
            .states
            .into_iter()
            .map(|st| (st.clone(), graph.add_node(st)))
            .collect();

        for (start, sym, ends) in nfa.transitions {
            for end in ends {
                graph.add_edge(*map.get(&start).unwrap(), *map.get(&end).unwrap(), sym);
            }
        }

        graph
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get_test_nfa() -> NFA {
        nfa! {
            start(q0),
            final(q10),

            q0 => 'ε' => q1,
            q0 => 'ε' => q7,

            q1 => 'ε' => q2,
            q1 => 'ε' => q4,

            q2 => 'a' => q3,

            q3 => 'ε' => q6,

            q4 => 'b' => q5,

            q5 => 'ε' => q6,

            q6 => 'ε' => q1,
            q6 => 'ε' => q7,

            q7 => 'a' => q8,

            q8 => 'b' => q9,

            q9 => 'b' => q10,
        }
    }

    #[test]
    fn test_accepts() {
        let nfa = get_test_nfa();

        assert!(nfa.accepts("abb"));
        assert!(nfa.accepts("bbbbbbbabb"));
        assert!(nfa.accepts("aaaaaababb"));
        assert!(nfa.accepts("bbaaaaaabaaaaabb"));
        assert!(nfa.accepts("bababbabb"));
        assert!(!nfa.accepts(""));
    }

    #[test]
    fn test_epsilon_closure() {
        let nfa = get_test_nfa();

        assert_eq!(
            nfa.epsilon_closure(&["q0".into()]),
            ["q0", "q1", "q2", "q4", "q7"]
        );

        assert_eq!(
            nfa.epsilon_closure(&["q3".into(), "q8".into()]),
            ["q1", "q2", "q3", "q4", "q6", "q7", "q8"]
        );

        assert_eq!(
            nfa.epsilon_closure(&["q5".into()]),
            ["q1", "q2", "q4", "q5", "q6", "q7"]
        );
    }

    #[test]
    fn test_move_on_symbol() {
        let nfa = get_test_nfa();

        let t0 = nfa.epsilon_closure(&["q0".into()]);
        let m0 = nfa.move_on_symbol(&t0, 'a');
        assert_eq!(m0, ["q3", "q8"]);

        let m1 = nfa.move_on_symbol(&t0, 'b');
        assert_eq!(m1, ["q5"]);
    }

    #[test]
    fn test_d_transitions() {
        let nfa = get_test_nfa();

        let cl0 = nfa.epsilon_closure(&["q0".into()]);
        let d0 = nfa.d_transitions(&cl0, 'a');
        assert_eq!(d0, ["q1", "q2", "q3", "q4", "q6", "q7", "q8"]);

        let d1 = nfa.d_transitions(&cl0, 'b');
        assert_eq!(d1, ["q1", "q2", "q4", "q5", "q6", "q7"]);
    }

    #[test]
    fn test_nfa_to_dfa() {
        let dfa: DFA = get_test_nfa().into();

        assert!(dfa.accepts("abb"));
        assert!(dfa.accepts("bbbbbbbabb"));
        assert!(dfa.accepts("aaaaaababb"));
        assert!(dfa.accepts("bbaaaaaabaaaaabb"));
        assert!(dfa.accepts("bababbabb"));
        assert!(!dfa.accepts(""));
    }
}
