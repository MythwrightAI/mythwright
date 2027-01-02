//! `record batch`, `record views … remove` and `record draft`: many rows of a table given the same values or put
//! in the Trash as one, a saved view removed, and a view changed and kept to oneself, then saved for everybody or
//! thrown away, as the client does each.

use crate::Rig;

const NOTES: &str = "blueprint: notes
steps:
  notes:
    do: collection.ensure
    with:
      name: notes
      fields:
        title: { type: text, required: true }
        parent: { type: text }
        mood: { type: choice, of: [calm, busy] }
";

async fn shop() -> Rig {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    let file = rig.dir.join("notes.bp");
    std::fs::write(&file, NOTES).unwrap();
    assert!(rig.run(&["apply", file.to_str().unwrap(), "--project", "shop"]).await.ok().contains(" ok in "));
    rig
}

/// The id `record add` says it added.
async fn added(rig: &Rig, title: &str) -> String {
    let said = rig.run(&["record", "add", "shop", "notes", &format!("title={title}")]).await.ok();
    said.split_whitespace().nth(1).unwrap().to_string()
}

#[tokio::test]
async fn many_rows_are_given_the_same_values_and_put_in_the_trash_as_one() {
    let rig = shop().await;
    let (a, b) = (added(&rig, "One").await, added(&rig, "Two").await);
    let both = format!("{a},{b}");
    let changed = rig.run(&["record", "batch", "shop", "notes", &both, "mood=busy"]).await.ok();
    assert!(changed.contains(&a) && changed.contains(&b), "{changed}");
    assert!(rig.run(&["record", "show", &b]).await.ok().contains("mood: busy"));
    let again = rig.run(&["record", "batch", "shop", "notes", &both, "mood=busy"]).await.ok();
    assert!(again.contains("held that already"), "{again}");
    // Nothing is done where one row is not there, in the daemon's sentence.
    let missing =
        rig.run(&["record", "batch", "shop", "notes", &format!("{a},nothing-1"), "mood=calm"]).await;
    assert!(missing.code != 0 && !missing.err.is_empty(), "{}", missing.out);
    assert!(rig.run(&["record", "show", &a]).await.ok().contains("mood: busy"));
    // Put in the Trash as one, and given back together.
    let gone = rig.run(&["record", "batch", "shop", "notes", &both, "remove"]).await.ok();
    assert!(gone.contains("2 rows of notes are in the Trash, as one"), "{gone}");
    let trash = gone.split("trash restore ").nth(1).unwrap().split('`').next().unwrap().to_string();
    rig.run(&["trash", "restore", &trash]).await.ok();
    assert!(rig.run(&["record", "show", &a]).await.ok().contains("One"));
    // One thing at a time.
    let both_ways = rig.run(&["record", "batch", "shop", "notes", &both, "mood=calm", "remove"]).await;
    assert!(both_ways.code != 0 && both_ways.err.contains("not both"), "{}", both_ways.err);
}

#[tokio::test]
async fn a_view_is_changed_and_kept_to_oneself_then_saved_or_thrown_away_and_a_view_is_removed() {
    let rig = shop().await;
    added(&rig, "One").await;
    let path = "/api/collections/shop/notes/views";
    for name in ["mine", "all"] {
        let body = format!(r#"{{"name": "{name}", "kind": "table"}}"#);
        rig.run(&["api", "POST", path, "--body", &body]).await.ok();
    }
    let busy = r#"{"kind": "table", "filter": [{"field": "mood", "is": "any", "value": ["busy"]}]}"#;
    let kept = rig.run(&["record", "draft", "shop", "notes", "mine", "keep", busy]).await.ok();
    assert!(kept.contains("is kept, yours alone until saved"), "{kept}");
    assert!(rig.run(&["record", "views", "shop", "notes"]).await.ok().contains("changed by you, not saved"));
    assert!(rig.run(&["record", "draft", "shop", "notes", "mine"]).await.ok().contains("\"busy\""));
    // Thrown away, then kept again and saved for everybody.
    assert!(
        rig.run(&["record", "draft", "shop", "notes", "mine", "reset"])
            .await
            .ok()
            .contains("as it is saved again")
    );
    let none = rig.run(&["record", "draft", "shop", "notes", "mine"]).await.ok();
    assert!(none.contains("you have changed nothing of `mine`"), "{none}");
    rig.run(&["record", "draft", "shop", "notes", "mine", "keep", busy]).await.ok();
    assert!(
        rig.run(&["record", "draft", "shop", "notes", "mine", "save"])
            .await
            .ok()
            .contains("saved as you changed it")
    );
    assert!(rig.run(&["record", "filter", "shop", "notes", "mine"]).await.ok().contains("\"busy\""));
    let unsaved = rig.run(&["record", "draft", "shop", "notes", "mine", "save"]).await;
    assert!(unsaved.code != 0 && unsaved.err.contains("changed nothing"), "{}", unsaved.err);
    let unread = rig.run(&["record", "draft", "shop", "notes", "mine", "keep", "{"]).await;
    assert!(unread.code != 0 && unread.err.contains("the view is JSON"), "{}", unread.err);

    // A name no view has, and one no condition has, are each refused in one sentence, and nothing is kept.
    let filters = busy.replace("filter", "filters");
    let misspelt = rig.run(&["record", "draft", "shop", "notes", "mine", "keep", &filters]).await;
    assert!(misspelt.code != 0 && misspelt.err.contains("says `filters`"), "{}", misspelt.err);
    assert!(
        misspelt.err.contains("`filter`") && misspelt.err.trim().lines().count() == 1,
        "{}",
        misspelt.err
    );
    let none = rig.run(&["record", "draft", "shop", "notes", "mine"]).await.ok();
    assert!(none.contains("you have changed nothing of `mine`"), "{none}");
    let zoned = r#"[{"field": "mood", "is": "any", "value": ["calm"], "zone": "UTC"}]"#;
    let zoned = rig.run(&["record", "filter", "shop", "notes", "mine", zoned]).await;
    assert!(zoned.code != 0 && zoned.err.contains("`zone` in part 1 of its `filter`"), "{}", zoned.err);
    assert!(rig.run(&["record", "filter", "shop", "notes", "mine"]).await.ok().contains("\"busy\""));

    // A saved view removed, and what is left said.
    let removed = rig.run(&["record", "views", "shop", "notes", "remove", "all"]).await.ok();
    assert!(removed.contains("`all` of `notes` is removed") && removed.contains("mine"), "{removed}");
    assert!(!rig.run(&["record", "views", "shop", "notes"]).await.ok().contains("all "));
}

#[tokio::test]
async fn record_add_and_set_read_text_once_unless_given_literal_values() {
    let rig = shop().await;
    let path = rig.dir.join("title.txt");
    let file = format!("title={}", path.display());
    std::fs::write(&path, "@name").unwrap();
    let said = rig.run(&["record", "add", "shop", "notes", "--file", &file]).await.ok();
    let id = said.split_whitespace().nth(1).unwrap().to_owned();
    let show = ["record", "show", &id];
    assert!(rig.run(&show).await.ok().contains("title: @name"));
    std::fs::write(&path, "Second").unwrap();
    rig.run(&["record", "set", &id, "--file", &file, "parent=@-topics-1"]).await.ok();
    let shown = rig.run(&show).await.ok();
    assert!(shown.contains("title: Second") && shown.contains("parent: @-topics-1"), "{shown}");
    rig.run(&["record", "set", &id, "title=-", "--literal"]).await.ok();
    assert!(rig.run(&show).await.ok().contains("title: -"));
}

#[tokio::test]
async fn a_handle_in_a_tells_row_is_kept_as_written() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "shop"]).await.ok();
    let said =
        rig.run(&["record", "add", "shop", "tells", "title=lead", "whom=@grace", "of=asked"]).await.ok();
    let id = said.split_whitespace().nth(1).unwrap();
    let shown = rig.run(&["record", "show", id, "--json"]).await.ok();
    let record: serde_json::Value = serde_json::from_str(&shown).unwrap();
    assert_eq!(record["data"]["whom"], "@grace");
}
