use cheatcmp::models::afd::AFD;

fn main() {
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

    println!("{}", afd.accepts("ab")); // true
}
