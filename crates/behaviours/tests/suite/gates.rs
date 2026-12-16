//! The gates of the blueprints that wait for a person in a channel (card 1550): asked in one way, wherever they are.

use behaviours::SCRIPTS;

/// What `text` says from `from` to the end of what begins with `last`, at its closing brace.
fn part<'a>(text: &'a str, from: &str, last: &str) -> &'a str {
    let at = text.find(from).unwrap_or_else(|| panic!("`{from}` is not there"));
    let end = at + text[at..].find(last).unwrap_or_else(|| panic!("`{last}` is not there"));
    let close = end + text[end..].find("\n}").expect("it ends") + 2;
    &text[at..close]
}

#[test]
fn every_blueprint_that_waits_for_an_answer_in_a_channel_asks_by_the_same_gate() {
    let waiting: Vec<(&str, &str)> =
        SCRIPTS.iter().filter(|(_, text)| text.contains("channel.decided")).copied().collect();
    let names: Vec<&str> = waiting.iter().map(|(name, _)| *name).collect();
    assert_eq!(names, ["std/guided-step", "std/simulate", "std/milestone"]);
    let gates = |text| part(text, "function Gate(", "Gate.prototype.pressed");
    let modes = |text| part(text, "function modeOf(read)", "function modeUnder(");
    let (_, first) = waiting[0];
    for (name, text) in &waiting {
        assert_eq!(gates(text), gates(first), "{name}'s gate");
        assert_eq!(modes(text), modes(first), "{name}'s mode");
        // Nothing waits for an answer but the gate, which holds it to a person and to its own message.
        let outside = text.replace(gates(text), "");
        let waits = outside.matches("do: \"wait\", with: { event: \"channel.decided\"").count();
        assert_eq!(waits, if *name == "std/guided-step" { 1 } else { 0 }, "{name}: its cases alone");
    }
}
