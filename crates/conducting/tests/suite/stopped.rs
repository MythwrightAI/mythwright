//! What the list of what an update stopped says (card 1918): the line in the owner's inbox, which names nothing of what
//! is listed, and which rows a blueprint that ships takes, which stop where a project runs its own in its place.

use conducting::stopped::{NOTE, says, takes};
use serde_json::{Map, Value, json};

fn row(value: Value) -> Map<String, Value> {
    value.as_object().unwrap().clone()
}

#[test]
fn the_line_says_the_command_and_no_number_and_what_is_not_found_is_said_with_the_list() {
    let line = says();
    assert!(line.contains(&format!("`{} blueprint list --stopped`", brand::CLI)), "{line}");
    assert!(!line.contains(|one: char| one.is_ascii_digit()) && !line.contains("version"), "{line}");
    assert!(NOTE.contains("Only what is written out is found"), "{NOTE}");
    assert!(NOTE.contains("starts it by hand in no project"), "{NOTE}");
}

#[test]
fn a_row_is_taken_by_what_ships_only_where_that_begins_what_its_cell_names() {
    let work = row(json!({ "title": "Work", "column": "ready", "does": "work" }));
    let review = row(json!({ "title": "review", "merge": true }));
    let plan = row(json!({ "title": "plan", "does": "plan" }));
    let cook = row(json!({ "title": "cook", "does": "cook@2" }));
    let stages = [&work, &review, &plan, &cook];
    let agent = |count: Value| row(json!({ "title": "hand", "count": count }));
    let of = |stage: &str| row(json!({ "title": "Soup", "stage": stage }));
    let trigger = |paused: bool| row(json!({ "name": "cook", "paused": paused }));
    let again = |mode: &str| row(json!({ "title": "review", "reroute": mode }));
    let nothing = Map::new();
    for (name, table, cell, row, taken) in [
        // The whole fleet is arranged from its three tables.
        ("std/arrangement", "agents", "activates", &agent(json!(0)), true),
        ("std/arrangement", "stages", "does", &cook, true),
        ("std/arrangement", "segments", "does", &of("work"), true),
        ("std/arrangement", "triggers", "pipeline", &trigger(false), false),
        // A role with nobody in it brings nobody in.
        ("std/role", "agents", "activates", &agent(json!(2)), true),
        ("std/role", "agents", "activates", &agent(json!(null)), true),
        ("std/role", "agents", "activates", &agent(json!(0)), false),
        // A segment is begun by what works the cards of its stage, by the stage's title or its column.
        ("std/lane-round", "segments", "does", &of("work"), true),
        ("std/lane-round", "segments", "does", &of("ready"), true),
        ("std/lane-round", "segments", "does", &of("review"), false),
        ("std/lane-round", "segments", "does", &of(""), false),
        ("std/working", "segments", "does", &of("review"), true),
        ("std/reviewing", "segments", "does", &of("review"), true),
        ("std/reviewing", "segments", "does", &of("work"), false),
        ("std/planning", "segments", "does", &of("cook"), true),
        // A stage's cell, by the kind of stage that reads it.
        ("std/reviewing", "stages", "review", &review, true),
        ("std/reviewing", "stages", "review", &work, false),
        ("std/planning", "stages", "does", &cook, true),
        ("std/planning", "stages", "proposal", &plan, true),
        ("std/planning", "stages", "proposal", &cook, false),
        // What merges is begun where the stage merges.
        ("std/reviewing", "stages", "merges", &review, true),
        ("std/working", "stages", "merges", &work, false),
        ("std/merge-each", "stages", "routes", &review, true),
        ("std/merge-each", "stages", "routes", &work, false),
        // The rule is asked again as it changes only where the row says so, whether the stage merges or not.
        ("std/reroute", "stages", "routes", &again("waiting"), true),
        ("std/reroute", "stages", "routes", &again("unlanded"), true),
        ("std/reroute", "stages", "routes", &again("new"), false),
        ("std/reroute", "stages", "routes", &review, false),
        ("std/reroute", "stages", "merges", &again("waiting"), false),
        ("std/pipeline", "triggers", "pipeline", &trigger(false), true),
        ("std/pipeline", "triggers", "pipeline", &trigger(true), false),
        ("std/contest", "contests", "judging", &nothing, true),
        // One that begins nothing a row names, and one of a project's own that ships nowhere.
        ("std/told", "stages", "does", &cook, false),
        ("cook", "stages", "does", &cook, false),
    ] {
        let does = takes(name, (table, None), cell, row, &stages);
        assert_eq!(does, taken, "{name} of {table}.{cell}: {row:?}");
    }
    // What fills a table is begun from the table's contract, whatever the table is called.
    let (model, contract) = (Some(typed::contract::MODEL), typed::contract::CONTRACT);
    assert!(takes("std/fill", ("builds", model), contract, &nothing, &[]));
    assert!(!takes("std/fill", ("builds", None), contract, &nothing, &[]));
}
