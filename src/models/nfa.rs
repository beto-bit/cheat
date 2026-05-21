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

    pub fn accepts(&self, input: &str) -> bool {
        let initial_state = self.initial_state.clone();

        // Empty string special case
        if input.len() == 0 {
            self.final_states.contains(&initial_state)
        } else {
            let states = input
                .chars()
                .fold(self.epsilon_closure(&[initial_state]), |states, sym| {
                    self.d_transitions(&states, sym)
                });

            self.final_states.iter().any(|sym| states.contains(sym))
        }
    }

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

    pub fn d_transitions(&self, states: &[String], symbol: char) -> Vec<String> {
        let move_result = self.move_on_symbol(states, symbol);
        self.epsilon_closure(&move_result)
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
}
