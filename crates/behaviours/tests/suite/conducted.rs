//! `std/conductor`: its cases, and that it can decide nothing that
//! begins, stops or says anything beside its own actions.

use behaviour::Behaviour;
use behaviours::conducts;

#[test]
fn a_conductor_answers_each_of_its_cases_as_it_says() {
    let conductor = conducts::behaviour();
    assert!(conductor.meta().cases.len() >= 5);
    conductor.meta().check_cases(&conductor).unwrap();
}

#[test]
fn a_conductor_decides_none_of_what_begins_stops_or_says_anything_but_its_own_actions() {
    let conductor = conducts::behaviour();
    let does = &conductor.meta().does;
    for never in ["start", "call", "stop", "emit"] {
        assert!(!does.iter().any(|one| one == never), "{never}");
    }
    // And no case of it answers one.
    for case in &conductor.meta().cases {
        for decided in case.answer["do"].as_array().into_iter().flatten() {
            assert!(does.contains(&decided["do"].as_str().unwrap_or_default().to_string()), "{decided}");
        }
    }
}
