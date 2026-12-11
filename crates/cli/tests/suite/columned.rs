//! `table column`: a column of a table said as it is, and changed one thing
//! at a time as its menu in the client changes it (`PATCH …/fields/{field}`):
//! called something else and its name again, its words opening a file, a
//! relation shown on the rows it names, what a choice offers put in order
//! and one of them given a colour, and the daemon's sentence where it refuses; one flag at a time,
//! and each word it takes checked before anything is sent.

use crate::{Ran, Rig};

/// `table column shop days` and what is said after it.
async fn column(rig: &Rig, more: &[&str]) -> Ran {
    let mut asked = vec!["table", "column", "shop", "days"];
    asked.extend_from_slice(more);
    rig.run(&asked).await
}

const DAYS: &str = "blueprint: days
steps:
  weeks:
    do: collection.ensure
    with: { name: weeks, fields: { title: { type: text, required: true } } }
  days:
    needs: [weeks]
    do: collection.ensure
    with:
      name: days
      fields:
        title: { type: text, required: true }
        notes: { type: text }
        mood: { type: choice, of: [calm, busy] }
        week: { type: record, of: weeks }
";

#[tokio::test]
async fn a_column_is_said_and_changed_from_the_terminal_one_thing_at_a_time() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    let file = rig.dir.join("days.bp");
    std::fs::write(&file, DAYS).unwrap();
    let made = rig.run(&["apply", file.to_str().unwrap(), "--project", "shop"]).await.ok();
    assert!(made.contains(" ok in "), "{made}");

    // As it is, and called something else, then its name again.
    assert_eq!(column(&rig, &["notes"]).await.ok().trim(), "notes: text");
    let called = column(&rig, &["notes", "--label", "Remarks"]).await.ok();
    assert!(called.contains("called: Remarks"), "{called}");
    let again = column(&rig, &["notes", "--label", ""]).await.ok();
    assert!(!again.contains("called:"), "{again}");
    // Its words a file, and as declared again.
    assert!(column(&rig, &["notes", "--file", "on"]).await.ok().contains("opens a file: yes"));
    assert!(!column(&rig, &["notes", "--file", "declared"]).await.ok().contains("opens a file"));
    // A relation shown on the rows it names, and not.
    assert!(column(&rig, &["week", "--show-on", "on"]).await.ok().contains("shown on: weeks"));
    assert!(!column(&rig, &["week", "--show-on", "off"]).await.ok().contains("shown on"));
    let charted = column(&rig, &["week", "--show-chart", r#"{"kind": "scatter", "x": "notes"}"#]).await.ok();
    assert!(
        charted.contains("shown on: weeks")
            && charted.contains("shown as a chart: scatter of its first number along notes"),
        "{charted}"
    );
    assert!(!column(&rig, &["week", "--show-chart", "off"]).await.ok().contains("shown as a chart"));
    let unread = column(&rig, &["week", "--show-chart", "{x"]).await;
    assert!(unread.code != 0 && unread.err.contains("`--show-chart` is the chart as JSON"), "{}", unread.err);
    // A declared choice put in order and an option given a colour; what it offers is its declaration's to change.
    assert_eq!(column(&rig, &["mood", "--of", "busy,calm"]).await.ok().trim(), "mood: choice of busy, calm");
    let renamed = column(&rig, &["mood", "--rename", "busy", "--to", "rushed"]).await;
    assert!(renamed.code != 0 && renamed.err.contains("is declared with the table"), "{}", renamed.err);
    let coloured = column(&rig, &["mood", "--colour", "calm=green"]).await.ok();
    assert!(coloured.contains("colours: calm=green"), "{coloured}");
    let json = column(&rig, &["mood", "--json"]).await.ok();
    assert!(json.contains("\"colours_chosen\""), "{json}");

    // One thing at a time; a word it does not take, refused before anything is sent; the daemon's own sentence.
    let two = column(&rig, &["notes", "--label", "A", "--file", "on"]).await;
    assert!(two.code != 0 && two.err.contains("one thing of the column at a time"), "{}", two.err);
    let wrong = column(&rig, &["notes", "--file", "maybe"]).await;
    assert!(wrong.code != 0 && wrong.err.contains("`--file` is on, off or declared"), "{}", wrong.err);
    let refused = column(&rig, &["notes", "--show-on", "on"]).await;
    assert!(refused.code != 0 && refused.err.contains("only a relation"), "{}", refused.err);
    let gone = column(&rig, &["nothing"]).await;
    assert!(gone.code != 0 && gone.err.contains("no column called nothing"), "{}", gone.err);
}

#[tokio::test]
async fn a_boards_columns_are_said_with_their_colours_and_drawn_in_another_from_the_terminal() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    rig.run(&["apply", "std/board", "--project", "shop"]).await.ok();
    let said = rig.run(&["board", "columns", "shop"]).await.ok();
    assert_eq!(
        said.trim(),
        "backlog ready doing review done\ncolours: backlog grey, ready yellow, doing blue, review purple, done green"
    );
    let drawn =
        rig.run(&["board", "columns", "shop", "--colour", "done=pink", "--colour", "review=declared"]).await;
    assert!(drawn.ok().contains("review purple, done pink"));
    let again = rig.run(&["board", "columns", "shop", "--colour", "done=declared"]).await.ok();
    assert!(again.contains("done green"), "{again}");
    // What is no colour is the daemon's sentence, naming the column; what says no column is refused before it is sent.
    let refused = rig.run(&["board", "columns", "shop", "--colour", "done=teal"]).await;
    assert!(
        refused.code != 0 && refused.err.contains("the column `done` cannot be drawn in `teal`"),
        "{}",
        refused.err
    );
    let refused = rig.run(&["board", "columns", "shop", "--colour", "green"]).await;
    assert!(refused.code != 0 && refused.err.contains("says a column and its colour"), "{}", refused.err);
}

#[tokio::test]
async fn a_column_is_put_somewhere_else_among_its_tables_from_the_terminal_and_said_among_them() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    let file = rig.dir.join("days.bp");
    std::fs::write(&file, DAYS).unwrap();
    assert!(rig.run(&["apply", file.to_str().unwrap(), "--project", "shop"]).await.ok().contains(" ok in "));

    // Each said with the order it now stands in, which is the table's for everybody.
    let first = column(&rig, &["week", "--first"]).await.ok();
    assert!(first.contains("\nstands among: week, "), "{first}");
    let after = column(&rig, &["mood", "--after", "week"]).await.ok();
    assert!(after.contains("\nstands among: week, mood, "), "{after}");
    let last = column(&rig, &["week", "--last"]).await.ok();
    assert!(last.contains("\nstands among: mood, ") && last.trim_end().ends_with(", week"), "{last}");

    // One place at a time, and the daemon's sentence where it cannot stand.
    let two = column(&rig, &["week", "--first", "--last"]).await;
    assert!(two.code != 0 && two.err.contains("one thing of the column at a time"), "{}", two.err);
    let itself = column(&rig, &["week", "--after", "week"]).await;
    assert!(itself.code != 0 && itself.err.contains("cannot stand after itself"), "{}", itself.err);
    let nowhere = column(&rig, &["week", "--after", "nothing"]).await;
    assert!(nowhere.code != 0 && nowhere.err.contains("has no field called `nothing`"), "{}", nowhere.err);
}
