//! What a call of a behaviour written as JavaScript costs in fuel, by how
//! much it is handed and what it does with it.

use behaviour::Behaviour;
use modules::script::{FUEL, READING, reading};
use serde_json::{Value, json};

use crate::js;

/// A view with one step that gave `bytes` of text, as an agent's answer is.
fn one_long_text(bytes: usize) -> Value {
    let text: String = "a line of a screen, as a designer writes one\n".chars().cycle().take(bytes).collect();
    json!({ "about": {}, "done": [{ "key": "turn-1", "do": "agent.task", "status": "ended", "output": { "reply": text } }] })
}

/// A view with one step that gave about `bytes` of small values, as a list of records is.
fn many_small_values(bytes: usize) -> Value {
    let rows: Vec<Value> = (0..bytes / 60)
        .map(|row| json!({ "id": format!("row{row}"), "n": row, "done": row % 2 == 0, "tags": ["a", "b"] }))
        .collect();
    json!({ "about": {}, "done": [{ "key": "rows", "do": "record.list", "status": "ended", "output": { "rows": rows } }] })
}

/// A view with one step that gave `bytes` of JSON as text, as files held on a card are.
fn json_as_text(bytes: usize) -> Value {
    let one = r#"{"id":"row1","kind":"frame","style":{"padding":"{space.2}"},"props":{"text":"Line 1 of the screen"}},"#;
    let text: String = one.chars().cycle().take(bytes).collect();
    json!({ "about": {}, "done": [{ "key": "check-1", "do": "design.check", "status": "ended", "output": { "held": text } }] })
}

/// The same kept as text again, as a card keeps the files a designer made, each file's JSON a text in it.
fn json_as_text_twice(bytes: usize) -> Value {
    let one = r#"{"id":"row1","kind":"frame","style":{"padding":"{space.2}"},"props":{"text":"Line 1 of the screen"}},"#;
    let file: String = one.chars().cycle().take(bytes / 4).collect();
    let held = Value::Array(vec![json!({ "path": "design/screens/a.json", "after": file }); 4]).to_string();
    json!({ "about": {}, "done": [{ "key": "held", "do": "record.update", "status": "ended", "output": { "data": { "files": held } } }] })
}

fn size(view: &Value) -> usize {
    json!({ "call": "next", "view": view }).to_string().len()
}

fn spent(behaviour: &dyn Behaviour, view: &Value) -> u64 {
    let (answer, spent) = behaviour.next_spending(view);
    answer.unwrap();
    spent.expect("a script says what it spent")
}

#[test]
fn reading_what_it_is_handed_costs_a_script_less_than_the_fuel_given_beside_its_own_for_it() {
    let reads = modules::script(&js("return { end: \"passed\" };"), FUEL).unwrap();
    let started = spent(&*reads, &json!({}));
    for (shape, view) in [
        ("text", one_long_text(1_600_000)),
        ("JSON as text", json_as_text(1_600_000)),
        ("JSON as text twice", json_as_text_twice(1_600_000)),
        ("small values", many_small_values(1_600_000)),
    ] {
        // One letter beyond ASCII anywhere, as most of what an agent writes has, makes the whole of it read wide.
        let mut wide = view.clone();
        wide["about"]["said"] = json!("Here it is — a shop.");
        for (shape, view) in [(shape.to_string(), view), (format!("{shape}, read wide"), wide)] {
            let read = spent(&*reads, &view) - started;
            let per_byte = read / size(&view) as u64;
            assert!(
                per_byte * 2 <= READING,
                "reading {shape} cost {per_byte} a byte, and {READING} is given for each"
            );
        }
    }
}

#[test]
fn a_script_handed_more_than_its_own_fuel_would_read_is_not_run_out_of_it() {
    // 6 MB would take some 500 million instructions to read: more than all of a call's own fuel.
    let reads =
        modules::script(&js("return { end: \"passed\", said: { n: view.done.length } };"), FUEL).unwrap();
    let view = one_long_text(6_000_000);
    let spent = spent(&*reads, &view);
    assert!(spent > FUEL, "it spent {spent}");
    assert!(spent < FUEL + reading(size(&view)));
}

#[test]
fn what_a_script_does_with_what_it_is_handed_is_paid_for_from_its_own_fuel() {
    // Going over every letter of it twice: some 2,600 instructions a byte, where reading it is given 1,000.
    let scans = js("var all = view.done[0].output.reply, n = 0;
        for (var twice = 0; twice < 2; twice++) for (var at = 0; at < all.length; at++) if (all.charCodeAt(at) === 10) n++;
        return { end: \"passed\", said: { n: n } };");
    let said = modules::script(&scans, FUEL).unwrap().next(&one_long_text(1_600_000)).unwrap_err().0;
    assert_eq!(said, "its `next` ran out of fuel (400,000,000 instructions) and was stopped");
}
