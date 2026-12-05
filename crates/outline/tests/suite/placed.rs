//! Things put in a folder named by its path, as a behaviour asks it
//! (`outline::placed`): made where they are not there, and the same done
//! twice is nothing.

use outline::placed::placed_in;
use serde_json::json;

fn path(said: &[&str]) -> Vec<String> {
    said.iter().map(|one| one.to_string()).collect()
}

#[test]
fn things_placed_by_a_path_make_each_folder_of_it_that_is_not_there_and_the_same_done_twice_is_nothing() {
    let things = path(&["table:test-runs", "table:deployments"]);
    let first = placed_in(None, &path(&["Insights", "Runs"]), &things).unwrap();
    assert!(first.changed);
    let outline = first.outline.unwrap();
    assert_eq!(
        outline.to_value()["items"],
        json!([{ "folder": "f1", "name": "Insights", "items": [
            { "folder": "f2", "name": "Runs", "items": [{ "thing": "table:test-runs" }, { "thing": "table:deployments" }] }
        ] }])
    );
    assert_eq!(first.done, json!({ "folder": "f2" }));
    // Asked again, whatever the capitals: nothing changes, and the folder is the one there.
    let again = placed_in(Some(&outline), &path(&["insights", "RUNS"]), &things).unwrap();
    assert_eq!(
        (again.changed, again.outline.as_ref(), again.done.clone()),
        (false, Some(&outline), json!({ "folder": "f2" }))
    );
    // A thing already in the folder stays where it is there; one that is not comes at its end.
    let more =
        placed_in(Some(&outline), &path(&["Insights", "Runs"]), &path(&["table:deployments", "board"]))
            .unwrap();
    assert_eq!(
        more.outline.unwrap().to_value()["items"][0]["items"][0]["items"],
        json!([{ "thing": "table:test-runs" }, { "thing": "table:deployments" }, { "thing": "board" }])
    );
    // Put at the top where no path is said, and a folder made with nothing put in it.
    let top = placed_in(Some(&outline), &[], &path(&["table:test-runs"])).unwrap();
    assert_eq!(top.outline.unwrap().to_value()["items"][1], json!({ "thing": "table:test-runs" }));
    let alone = placed_in(None, &path(&["Empty"]), &[]).unwrap();
    assert_eq!(
        alone.outline.unwrap().to_value()["items"],
        json!([{ "folder": "f1", "name": "Empty", "items": [] }])
    );
}

#[test]
fn things_placed_by_a_path_are_refused_in_the_sentences_of_a_change() {
    assert_eq!(
        placed_in(None, &[], &[]).err().as_deref(),
        Some("Say what is to be put: a thing's key, or the folder it is to be put in.")
    );
    assert_eq!(
        placed_in(None, &path(&[" "]), &path(&["board"])).err().as_deref(),
        Some("A folder is called something: say what this one is called.")
    );
    assert!(
        placed_in(None, &path(&["Insights"]), &path(&["tables:wrong"]))
            .unwrap_err()
            .contains("is no thing of a project")
    );
}
