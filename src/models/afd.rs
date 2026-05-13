pub struct AFD {
    states: Vec<String>,
    alphabet: Vec<char>,
    transitions: Vec<(String, char, String)>,
    initial_state: String,
    final_states: Vec<String>,
}

impl AFD {
    pub fn new(
        states: Vec<String>,
        alphabet: Vec<char>,
        transitions: Vec<(String, char, String)>,
        initial_state: String,
        final_states: Vec<String>,
    ) -> Result<AFD, &'static str> {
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

        Ok(AFD {
            states,
            alphabet,
            transitions,
            initial_state,
            final_states,
        })
    }

    pub fn accepts(&self, input: &str) -> bool {
        let mut last_state = &self.initial_state;
        let mut current_state = &self.initial_state;

        for symbol in input.chars() {
            let mut found_transition = false;
            for (from_state, transition_symbol, to_state) in &self.transitions {
                if from_state == current_state && *transition_symbol == symbol {
                    last_state = current_state;
                    current_state = to_state;
                    found_transition = true;
                    break;
                }
            }
            if !found_transition {
                return false; // No valid transition found
            }
        }

        self.final_states.contains(last_state)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_accepts() {
        let afd = AFD::new(
            vec!["q0".into(), "q1".into()],
            vec!['a', 'b'],
            vec![
                ("q0".into(), 'a', "q1".into()),
                ("q1".into(), 'b', "q0".into()),
            ],
            "q0".into(),
            vec!["q1".into()],
        )
        .unwrap();

        assert!(afd.accepts("ab"));
        assert!(afd.accepts("abab"));
        assert!(!afd.accepts("a"));
        assert!(!afd.accepts("b"));
        assert!(!afd.accepts("aba"));
    }
}