pub struct AFN {
    states: Vec<String>,
    alphabet: Vec<char>,
    transitions: Vec<(String, char, Vec<String>)>,
    initial_state: String,
    final_states: Vec<String>,
}

impl AFN {
    pub fn new(
        states: Vec<String>,
        alphabet: Vec<char>,
        transitions: Vec<(String, char, Vec<String>)>,
        initial_state: String,
        final_states: Vec<String>,
    ) -> Result<AFN, &'static str> {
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
            if !alphabet.contains(transition_symbol) {
                return Err("All transition symbols must be in the alphabet");
            }
            for to_state in to_states {
                if !states.contains(to_state) {
                    return Err("All to states in transitions must be one of the states");
                }
            }
        }

        Ok(AFN {
            states,
            alphabet,
            transitions,
            initial_state,
            final_states,
        })
    }

    pub fn accepts(&self, input: &str) -> bool {
        let mut current_states = vec![self.initial_state.clone()];
        let mut last_states = current_states.clone();

        for symbol in input.chars() {
            let mut next_states = Vec::new();
            for state in &current_states {
                for (from_state, transition_symbol, to_states) in &self.transitions {
                    if from_state == state && *transition_symbol == symbol {
                        next_states.extend(to_states.clone());
                    }
                }
            }
            last_states = current_states;
            current_states = next_states;
        }

        last_states
            .iter()
            .any(|state| self.final_states.contains(state))
    }

    pub fn from_regex(_regex: &str) -> Result<AFN, &'static str> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_accepts() {
        let states = vec!["q0".into(), "q1".into()];
        let alphabet = vec!['a', 'b'];
        let transitions = vec![
            ("q0".into(), 'a', vec!["q1".into()]),
            ("q1".into(), 'b', vec!["q0".into()]),
        ];
        let initial_state = "q0".into();
        let final_states = vec!["q1".into()];

        let afn = AFN::new(states, alphabet, transitions, initial_state, final_states)
            .expect("Invalid AFN");

        assert!(afn.accepts("abab"));
        assert!(afn.accepts("ab"));
        assert!(!afn.accepts("a"));
        assert!(!afn.accepts("b"));
    }
}
