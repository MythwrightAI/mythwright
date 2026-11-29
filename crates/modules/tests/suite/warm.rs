//! Functions written as JavaScript called warm: many calls on one engine,
//! for what is asked thousands of times a second. Not a behaviour's
//! `next`, which is always asked fresh.

const RULE: &str = r#"
function step(state, t, inbox) {
  let x = state.x;
  for (const [from, [what, n]] of inbox) { if (what === 0) { x = x * 48271 % 2147483647; } }
  return { state: { ...state, x, t }, sends: inbox.map(([from, m]) => [from, m]), due: [t + 1] };
}
"#;

#[test]
fn a_function_called_warm_gives_what_it_is_asked_again_and_again() {
    let warm = modules::warm::warm(RULE, &["step"], modules::warm::FUEL).unwrap();
    let args = r#"[{"x": 5, "kind": 2}, 7, [[3, [0, 11]], [4, [1, 2]]]]"#;
    for _ in 0..200 {
        let out: serde_json::Value = serde_json::from_slice(&warm.call("step", args).unwrap()).unwrap();
        assert_eq!(out["state"]["x"], serde_json::json!(241355));
        assert_eq!(out["due"], serde_json::json!([8]));
    }
}

#[test]
fn a_text_that_lacks_a_function_asked_for_is_refused_and_a_warm_call_is_held_to_its_fuel() {
    let refused = modules::warm::warm("function other() {}", &["step"], modules::warm::FUEL).err().unwrap();
    assert!(refused.contains("`step`"), "{refused}");
    let spins =
        modules::warm::warm("function step() { for (;;) {} }", &["step"], modules::warm::FUEL).unwrap();
    let said = spins.call("step", "[]").unwrap_err();
    assert!(said.contains("ran out of fuel (50,000,000 instructions)"), "{said}");
    let again = spins.call("step", "[]").unwrap_err();
    assert!(again.contains("ran out of fuel"), "an engine a call failed in is started again: {again}");
}
