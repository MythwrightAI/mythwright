//! A card worked here before is given again where there is nobody to give it
//! to: its round leaves it with nobody's words, and the stage writes down
//! which giving this is and says why it is left, each a step of the same run
//! with a name of its own.

use super::*;

/// Each version of the stage that works cards that ships: what a grant comes to is shared by all of them.
fn versions() -> Vec<String> {
    let shipped = behaviours::shipped();
    let all = shipped.all().map(|one| one.meta());
    all.filter(|meta| meta.name == "std/working").map(|meta| meta.version.clone()).collect()
}

/// The turn of the card `is` come, and its round leaving it for a person, with nobody's words: every step until the
/// run ends, in order, each with what it was decided with; or why the runner refuses what was decided.
fn left(version: &str, is: Value) -> Result<Vec<(String, Value)>, String> {
    let why = "Nobody has the role worker: it is left for a person.";
    let gave = json!({
        "available": false, "left": true, "leaves": "there was nobody to give it to", "left_as": "nobody",
        "says": why, "by": "", "posts": "card",
    });
    let mut asked = asked("std/working", "go", event("pool.granted", json!({ "as": "shop-1", "pool": "" })));
    let mut all = Vec::new();
    let found = behaviours::shipped().find("std/working", Some(version)).unwrap();
    loop {
        let (_, view) = asked.view();
        let answer = found.next(&view.to_value()).unwrap();
        read(found.meta(), &view, &answer).map_err(|why| why.to_string())?;
        let Some(decided) = answer["do"].as_array() else { return Ok(all) };
        let fresh: Vec<&Value> =
            decided.iter().filter(|one| !asked.done.iter().any(|done| done.key == one["key"])).collect();
        assert!(!fresh.is_empty(), "it waits for nothing");
        for one in fresh {
            let (key, does) = (one["key"].as_str().unwrap(), one["do"].as_str().unwrap());
            let output = match key {
                "card" => is.clone(),
                // Its round took it in hand.
                "now" => card("doing", json!({ "taken": "ready" })),
                "round" => gave.clone(),
                _ => json!({}),
            };
            all.push((format!("{key} {does}"), one["with"].clone()));
            asked.done.push(ended(key, does, output));
        }
    }
}

/// How often `does` was decided with a `key` that says `says`.
fn times(played: &[(String, Value)], does: &str, key: &str, says: &str) -> usize {
    played.iter().filter(|(one, with)| one.ends_with(does) && with[key] == says).count()
}

/// The cards worked here before that are given again: put back in the column with words, given to somebody else,
/// sent back, and answered, each where it is.
fn given_again() -> [Value; 4] {
    [
        card("ready", json!({ "taken": "ready", "again": ["heard", "1"] })),
        card("doing", json!({ "taken": "ready", "again": ["given", "shop-worker-2"] })),
        card("doing", json!({ "taken": "ready", "again": ["back", "Not yet."] })),
        card("doing", json!({ "taken": "ready", "again": ["answer", "Yes."] })),
    ]
}

#[test]
fn a_card_given_again_that_nobody_can_take_is_left_for_a_person_and_said_to_be_once() {
    for version in versions() {
        for is in given_again() {
            let played = left(&version, is.clone()).unwrap_or_else(|why| panic!("{version}: {is}: {why}"));
            let keys: Vec<&str> = played.iter().map(|(key, _)| key.as_str()).collect();
            // Which giving this is keeps the name it has, and what is said is said under one of its own.
            assert!(keys.contains(&"told board.update"), "{version}: {is}: {keys:?}");
            assert_eq!(times(&played, "emit", "topic", "card.left"), 1, "{version}: {is}: {keys:?}");
            assert_eq!(times(&played, "channel.post", "channel", "shop"), 1, "{version}: {is}: {keys:?}");
            let left = played.iter().find(|(key, _)| key == "left emit").unwrap();
            assert_eq!(left.1["as"], "nobody");
        }
    }
}

#[test]
fn a_card_newly_taken_that_nobody_can_take_is_left_by_steps_named_as_they_were() {
    // A round may be in hand as the program is changed: what comes after it finds the names it had.
    for version in versions() {
        let played = left(&version, card("ready", json!({}))).unwrap();
        let keys: Vec<&str> = played.iter().map(|(key, _)| key.as_str()).collect();
        assert!(keys.contains(&"mine board.update"), "{version}: {keys:?}");
        assert!(keys.contains(&"told channel.post"), "{version}: {keys:?}");
        assert_eq!(times(&played, "emit", "topic", "card.left"), 1, "{version}: {keys:?}");
    }
}
