//! What a table is about, read from the terminal as the client reads it beside its rows: a window of its rows and
//! the next, what a view counts, comments and who spoke on each row, its Analytics, and the rows that name a row.

use crate::Rig;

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
        points: { type: number }
        week: { type: record, of: weeks }
      history: { record.created: \"{actor} wrote it\", record.commented: \"{actor} said: {body}\" }
";

/// The id `record add` says it added.
fn added(said: &str) -> String {
    said.split_whitespace().nth(1).unwrap_or_default().to_string()
}

#[tokio::test]
async fn a_tables_rows_counts_comments_speakers_history_and_what_names_a_row_are_read_from_the_terminal() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    let file = rig.dir.join("days.bp");
    std::fs::write(&file, DAYS).unwrap();
    assert!(rig.run(&["apply", file.to_str().unwrap(), "--project", "shop"]).await.ok().contains(" ok in "));
    let week = added(&rig.run(&["record", "add", "shop", "weeks", "title=First"]).await.ok());
    let week_is = format!("week={week}");
    let monday =
        added(&rig.run(&["record", "add", "shop", "days", "title=Monday", "points=3", &week_is]).await.ok());
    rig.run(&["record", "add", "shop", "days", "title=Tuesday", "points=2", &week_is]).await.ok();

    // A window at a time, and the next from where it got to.
    let first = rig.run(&["table", "rows", "shop", "days", "--sort", "title", "--limit", "1"]).await.ok();
    assert!(first.contains("Monday") && !first.contains("Tuesday"), "{first}");
    let place = first.split("--after ").nth(1).and_then(|rest| rest.split(')').next()).unwrap_or_default();
    assert!(!place.is_empty(), "{first}");
    let next = rig.run(&["table", "rows", "shop", "days", "--sort", "title", "--after", place]).await.ok();
    assert!(next.contains("Tuesday") && !next.contains("Monday"), "{next}");
    let found = rig.run(&["table", "rows", "shop", "days", "--find", "Tuesday"]).await.ok();
    assert!(found.contains("Tuesday") && !found.contains("Monday"), "{found}");

    // What the view counts, and a figure asked.
    let counted = rig.run(&["table", "counted", "shop", "days", "--figures", "points:sum"]).await.ok();
    assert!(counted.contains("2 of 2 rows of days") && counted.contains("points: 5"), "{counted}");

    // Comments and who spoke, by row.
    assert!(
        rig.run(&["table", "commented", "shop", "days"]).await.ok().contains("nothing is said on any row")
    );
    rig.run(&["record", "comment", &monday, "Brass", "or", "steel?"]).await.ok();
    let commented = rig.run(&["table", "commented", "shop", "days"]).await.ok();
    assert!(commented.contains(&monday) && commented.contains("1 comment"), "{commented}");
    let talked = rig.run(&["table", "talked", "shop", "days"]).await.ok();
    assert!(talked.contains(&monday) && talked.contains("Ada"), "{talked}");

    // What names the week: the relation said, else each shown on its table.
    let none = rig.run(&["record", "named", &week]).await.ok();
    assert!(none.contains("nothing is shown naming"), "{none}");
    let said = rig.run(&["record", "named", &week, "--table", "days", "--field", "week"]).await.ok();
    assert!(said.contains("days by week:") && said.contains(&monday) && said.contains("Monday"), "{said}");
    rig.run(&["table", "column", "shop", "days", "week", "--show-on", "on"]).await.ok();
    let shown = rig.run(&["record", "named", &week]).await.ok();
    assert!(shown.contains("days by week:") && shown.contains("Tuesday"), "{shown}");

    // Its history, which the keeper of histories writes as it hears: read again until the comment is there.
    let mut history = String::new();
    for _ in 0..200 {
        history = rig.run(&["table", "activity", "shop", "days"]).await.ok();
        if history.contains("Brass") {
            break;
        }
        rig.run(&["status"]).await.ok();
    }
    assert!(history.lines().next().unwrap_or_default().contains("Monday: "), "{history}");
    let held = rig
        .run(&["table", "activity", "shop", "days", "--record", &monday, "--kind", "commented"])
        .await
        .ok();
    assert_eq!(held.lines().count(), 1, "{held}");
    let nobody = rig.run(&["table", "activity", "shop", "days", "--by", "agent:nobody"]).await.ok();
    assert!(nobody.contains("nothing has happened on days of shop that fits"), "{nobody}");
    let counts = rig.run(&["table", "activity", "shop", "days", "--counts"]).await.ok();
    assert!(counts.starts_with("who") && counts.contains("commented"), "{counts}");

    // A word `table` does not do says what it does.
    let wrong = rig.run(&["table", "nonsense", "shop", "days"]).await;
    assert!(
        wrong.code != 0 && wrong.err.contains("rows, counted, commented, talked or activity"),
        "{}",
        wrong.err
    );
    let help = rig.run(&["help", "table"]).await.ok();
    assert!(
        help.contains("table rows <project> <table>") && help.contains("record named <record>"),
        "{help}"
    );
}
