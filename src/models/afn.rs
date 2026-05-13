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
}
