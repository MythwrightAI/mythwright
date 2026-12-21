//! `setup` and `project add`: the setups a factory keeps listed and one saved, what each row's blueprint may be
//! handed, and a project that is there given rows of the usual setup by name, from the terminal, as the dialog that
//! adds a project and a page's Details do.

use serde_json::Value;

use crate::Rig;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn setups_are_listed_and_saved_and_a_project_is_given_what_it_lacks_from_the_terminal() {
    let rig = Rig::signed_in().await;
    let listed = rig.run(&["setup", "list"]).await.ok();
    assert!(listed.starts_with("usual: ") && listed.contains("board"), "{listed}");
    let starts = rig.run(&["setup", "starts"]).await.ok();
    assert!(starts.contains("board ("), "{starts}");

    // A project made bare, given a board after, and told it has one when asked again.
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    let given = rig.run(&["project", "add", "shop", "board"]).await.ok();
    assert!(given.contains("board") && !given.contains("has already"), "{given}");
    assert!(rig.run(&["board", "add", "shop", "Pack an order"]).await.ok().contains("added shop-1"));
    let again = rig.run(&["project", "add", "shop", "board"]).await.ok();
    assert!(again.contains("has already: board"), "{again}");
    let unknown = rig.run(&["project", "add", "shop", "nothing"]).await;
    assert!(unknown.code != 0 && !unknown.err.is_empty(), "{}", unknown.out);

    // A setup saved from the usual rows, with the fleet left off, and listed by what it gives.
    let usual: Value = serde_json::from_str(&rig.run(&["setup", "list", "--json"]).await.ok()).unwrap();
    let mut rows = usual["usual"].clone();
    for row in rows.as_array_mut().unwrap() {
        if row["name"] == "fleet" {
            row["on"] = Value::Bool(false);
        }
    }
    let file = rig.dir.join("quiet.json");
    std::fs::write(&file, rows.to_string()).unwrap();
    let saved = rig.run(&["setup", "save", "quiet", file.to_str().unwrap()]).await.ok();
    assert!(saved.starts_with("saved quiet with ") && saved.contains("--setup quiet"), "{saved}");
    let listed = rig.run(&["setup", "list"]).await.ok();
    let quiet = listed.lines().find(|line| line.starts_with("quiet")).unwrap_or_else(|| panic!("{listed}"));
    assert!(quiet.contains("board") && !quiet.contains("fleet"), "{listed}");
    std::fs::write(&file, "[{\"name\": \"x\"}]").unwrap();
    let wrong = rig.run(&["setup", "save", "broken", file.to_str().unwrap()]).await;
    assert!(wrong.code != 0 && !wrong.err.is_empty(), "{}", wrong.out);
}
