//! Who sits in each seat of a council's session (`deciding::drawn`): its cases.

use deciding::drawn::{Drawn, drawn};

fn seats(said: &[(&str, &str)]) -> Vec<(String, String)> {
    said.iter().map(|(kind, who)| (kind.to_string(), who.to_string())).collect()
}

fn names(said: &[&str]) -> Vec<String> {
    said.iter().map(|one| one.to_string()).collect()
}

#[test]
fn seats_of_a_role_or_a_list_are_drawn_never_the_same_agent_twice_nor_a_named_one_nor_one_passed_over() {
    let asked = seats(&[
        ("role", "reviewer"),
        ("agent", "r1"),
        ("among", "r1 r2 r3"),
        ("person", "ada"),
        ("role", "reviewer"),
    ]);
    let could = |at: usize| match at {
        0 | 4 => names(&["r1", "r2", "r3", "cleo"]),
        _ => names(&["r1", "r2", "r3"]),
    };
    // Always the first left: r1 is named, cleo is passed over.
    let came = drawn(&asked, &names(&["cleo"]), could, |_| 0);
    let sits = |who: &str| Drawn::Sits(who.into());
    assert_eq!(
        came,
        [
            sits("r2"),
            sits("r1"),
            sits("r3"),
            Drawn::AsSaid,
            Drawn::Nobody("no agent of `reviewer` apart from the other seats".into())
        ]
    );
}

#[test]
fn where_nobody_is_left_a_seat_has_nobody_at_once_and_says_why() {
    let asked = seats(&[("among", "ann bo"), ("among", "ann bo"), ("among", "ann bo")]);
    let came = drawn(&asked, &[], |_| names(&["ann", "bo"]), |left| left - 1);
    assert_eq!(
        came,
        [
            Drawn::Sits("bo".into()),
            Drawn::Sits("ann".into()),
            Drawn::Nobody("none of `ann` or `bo` apart from the other seats".into())
        ]
    );
    // A pick past the end is the last there is.
    let came = drawn(&seats(&[("role", "r")]), &[], |_| names(&["x"]), |_| 9);
    assert_eq!(came, [Drawn::Sits("x".into())]);
}
