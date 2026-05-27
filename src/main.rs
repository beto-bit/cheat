use cheatcmp::{
    models::{dfa::DFA, nfa::NFA},
    nfa,
};

fn main() {
    env_logger::init();

    let nfa = nfa! {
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
    };

    let dfa: DFA = nfa.into();
    dfa.generate_graph("tmp/dfa.dot");
}
