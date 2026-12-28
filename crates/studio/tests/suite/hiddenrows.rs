//! A row held to its place (decision 0012, D5) reached some other way than by its own id (card 1850): by a file attached
//! to it, by a cell that names it, by what it names, and by how many rows its table has. Grace opens `yard` and not
//! `shop`; what she does not open is answered as what nobody has, and what she opens as before.

use kernel::place::{AGENT_REQUESTS, FACTORY};
use kernel::topics::TOPICS;
use kernel::{Error, ErrorKind, Principal, Result};
use serde_json::{Value, json};
use studio::Record;
use studio::attaching::{Attached, Notes};
use studio::collections::Spec;
use studio::window::{Asked, Reading};

use crate::byplace::{WORD, cells, grace, grace_with, hidden, made, nobody, tables};
use crate::{Rig, ada};

/// An attachment nobody has.
const NOTHING: &str = "ratt_nothing";

/// A log attached to `row` as the owner.
async fn attached(rig: &Rig, row: &Record) -> Attached {
    let bytes = format!("{WORD}\nand more\n").into_bytes();
    rig.studio.records.attach(&row.id, ("run.log", None), bytes, &ada(), None).await.unwrap()
}

/// What each door that takes an attachment's id alone answers `by` of `id`: that it was handed out, or why not.
async fn by_its_id(rig: &Rig, id: &str, by: &Principal) -> Vec<Result<()>> {
    let records = &rig.studio.records;
    vec![
        records.attachment(id, by).await.map(|_| ()),
        records.log_view(id, None, by).await.map(|_| ()),
        records.log_view(id, Some("1"), by).await.map(|_| ()),
        records.mark(id, "1", Some("here"), by).await.map(|_| ()),
        records.mark(id, "1", None, by).await.map(|_| ()),
    ]
}

/// What each door that takes a record's id answers `by` of `row`, and of the attachment `id` of it.
async fn by_its_row(rig: &Rig, row: &str, id: &str, by: &Principal) -> Vec<Result<()>> {
    let records = &rig.studio.records;
    let more = || ("more.txt", None);
    vec![
        records.attachments(row, by).await.map(|_| ()),
        records.line_anchor(row, &format!("{id}:1"), by).await.map(|_| ()),
        records.attach(row, more(), b"x".to_vec(), by, None).await.map(|_| ()),
        records.attach_log(row, more(), b"x".to_vec(), by, None, Notes::default()).await.map(|_| ()),
        records.detach(row, id, by, None).await.map(|_| ()),
    ]
}

/// `answers`, each refusal with `said` written as `as_said`.
fn as_of(answers: Vec<Result<()>>, said: &str, as_said: &str) -> Vec<Result<()>> {
    let worded = |refused: Error| Error { message: refused.message.replace(said, as_said), ..refused };
    answers.into_iter().map(|answer| answer.map_err(worded)).collect()
}

#[tokio::test]
async fn a_file_attached_to_a_row_of_a_place_not_opened_is_as_one_nobody_attached() {
    let rig = Rig::new().await;
    let tables = tables(&rig).await;
    for (table, row) in hidden(&rig, &tables).await {
        let (file, missing) = (attached(&rig, &row).await, nobody(&table));
        // Whoever reads nothing private is told no more than whoever reads it.
        for by in [grace(), grace_with(&["records:read", "records:write"])] {
            let answered = as_of(by_its_id(&rig, &file.id, &by).await, &file.id, NOTHING);
            assert_eq!(answered, by_its_id(&rig, NOTHING, &by).await, "{} of {}", file.id, row.id);
            assert!(answered.iter().all(Result::is_err), "{answered:?}");
            let answered = as_of(by_its_row(&rig, &row.id, &file.id, &by).await, &row.id, &missing);
            let answered = as_of(answered, &file.id, NOTHING);
            assert_eq!(answered, by_its_row(&rig, &missing, NOTHING, &by).await, "{}", row.id);
        }
        let kept = rig.studio.records.attachments(&row.id, &ada()).await.unwrap();
        assert_eq!(kept, [file], "nothing was attached, marked or taken away");
    }
    assert!(rig.events("record.marked,record.unmarked,record.detached").await.is_empty());
}

#[tokio::test]
async fn a_file_attached_to_a_card_of_a_project_not_opened_is_as_one_nobody_attached() {
    let rig = Rig::new().await;
    rig.board("shop").await;
    let card = rig.studio.board.add("shop", WORD, "", None, vec![], &ada()).await.unwrap();
    let file = rig.studio.records.attach(&card.id, ("run.log", None), b"ok\n".to_vec(), &ada(), None).await;
    let file = file.unwrap();
    let by = grace_with(&["board:read", "board:write", "records:read", "records:write"]);
    let answered = as_of(by_its_id(&rig, &file.id, &by).await, &file.id, NOTHING);
    assert_eq!(answered, by_its_id(&rig, NOTHING, &by).await);
}

#[tokio::test]
async fn a_file_attached_to_a_row_somebody_opens_is_theirs_as_before() {
    let rig = Rig::new().await;
    let tables = tables(&rig).await;
    for (table, place) in [
        (&tables.pages, json!({ "title": "Sheds", "project": "yard" })),
        (&tables.pages, json!({ "title": "Gates", "workspace": "ours" })),
        (&tables.asks, json!({ "title": "Left?", "project": "yard", "agent_project": "yard" })),
        (&tables.notes, json!({ "title": "Nails" })),
    ] {
        let row = made(&rig, table, place).await;
        let file = attached(&rig, &row).await;
        assert!(by_its_id(&rig, &file.id, &grace()).await.iter().all(Result::is_ok), "{}", row.id);
        assert!(by_its_row(&rig, &row.id, &file.id, &grace()).await.iter().all(Result::is_ok), "{}", row.id);
    }
    // Of a table kept private under a scope she does not hold, she is told that it is, as before.
    let ask = json!({ "title": "Left?", "project": "yard", "agent_project": "yard" });
    let ask = made(&rig, &tables.asks, ask).await;
    let file = attached(&rig, &ask).await;
    let bare = grace_with(&["records:read", "records:write"]);
    for refused in by_its_id(&rig, &file.id, &bare).await {
        let refused = refused.unwrap_err();
        assert_eq!(refused.kind, ErrorKind::Denied);
        assert!(refused.message.contains("is kept private"), "{}", refused.message);
    }
}

/// What `by` is answered who adds a row to the table `name` of `project`, whose cell `names` names `id`.
async fn naming(rig: &Rig, (project, name): (&str, &str), id: &str, by: &Principal) -> Result<Record> {
    rig.studio.records.add(project, name, cells(json!({ "title": "One", "names": id })), by, None).await
}

#[tokio::test]
async fn a_cell_that_names_a_page_or_a_row_of_a_place_not_opened_is_refused_as_one_naming_what_nobody_has() {
    let rig = Rig::new().await;
    let tables = tables(&rig).await;
    let text = json!({ "type": "text" });
    let declared = async |project: &str, name: &str, of: &str| {
        let fields = json!({ "title": text, "names": { "type": "record", "of": of } });
        let spec = Spec::read(&fields, &Value::Null, None).unwrap();
        rig.studio.collections.ensure(project, name, spec, None, &ada()).await.unwrap();
    };
    // Any page; and a row of either of the factory's two tables, from a table beside them.
    declared("yard", "read", "@pages").await;
    declared(FACTORY, "of-pages", TOPICS).await;
    declared(FACTORY, "of-asks", AGENT_REQUESTS).await;
    let hers = made(&rig, &tables.pages, json!({ "title": "Sheds", "project": "yard" })).await;
    let ask = json!({ "title": "Left?", "project": "yard", "agent_project": "yard" });
    let ask = made(&rig, &tables.asks, ask).await;
    for (table, row) in hidden(&rig, &tables).await {
        let page = table.name == TOPICS;
        let named = if page { "of-pages" } else { "of-asks" };
        let mut doors = vec![(FACTORY, named)];
        doors.extend(page.then_some(("yard", "read")));
        for door in doors {
            let missing = nobody(&table);
            let refused = naming(&rig, door, &row.id, &grace()).await.map(|made| made.id).unwrap_err();
            let nobodys = naming(&rig, door, &missing, &grace()).await.unwrap_err();
            // The first alone: the words give ids such as may be as an example too.
            assert_eq!(
                (refused.kind, refused.message.replacen(&row.id, &missing, 1)),
                (nobodys.kind, nobodys.message),
                "{door:?}"
            );
            // Ada names it; and Grace leaves what it names as it is, changing the rest of the row.
            let kept = naming(&rig, door, &row.id, &ada()).await.unwrap();
            let changed = cells(json!({ "title": "Two", "names": row.id }));
            rig.studio.records.update(&kept.id, changed, &grace(), None).await.unwrap();
        }
    }
    for (door, id) in
        [(("yard", "read"), &hers.id), ((FACTORY, "of-pages"), &hers.id), ((FACTORY, "of-asks"), &ask.id)]
    {
        naming(&rig, door, id, &grace()).await.unwrap();
    }
}

#[tokio::test]
async fn the_rows_that_name_one_are_those_alone_whose_place_is_opened() {
    let rig = Rig::new().await;
    let tables = tables(&rig).await;
    // Every page and every ask here is `open`, as it could be of one category.
    for (table, place) in [
        (&tables.pages, json!({ "project": "yard" })),
        (&tables.asks, json!({ "project": "yard", "agent_project": "yard" })),
    ] {
        let mut said = json!({ "title": "Sheds", "status": "open" });
        said.as_object_mut().unwrap().extend(cells(place));
        made(&rig, table, said).await;
    }
    hidden(&rig, &tables).await;
    for table in [TOPICS, AGENT_REQUESTS] {
        let naming = async |by: &Principal| {
            let found = rig.studio.records.naming(FACTORY, table, "status", "open", by).await.unwrap();
            found.into_iter().map(|row| row.data["title"].clone()).collect::<Vec<_>>()
        };
        assert_eq!(naming(&grace()).await, ["Sheds"], "{table}");
        assert_eq!(naming(&ada()).await.len(), 3, "{table}");
    }
}

#[tokio::test]
async fn a_table_whose_rows_are_held_to_their_place_is_counted_as_those_somebody_opens() {
    let rig = Rig::new().await;
    let tables = tables(&rig).await;
    let records = &rig.studio.records;
    let counted = async |table: &str, view: &str, by: &Principal| {
        let asked = Asked { view: Some(view.into()), ..Asked::default() };
        let counted = records.counted_rows(FACTORY, table, &asked, None, by).await.unwrap();
        ["count", "of", "looked"].map(|name| counted[name].as_u64().unwrap())
    };
    let looked = async |table: &str, by: &Principal| {
        let asked = Asked { reading: Reading::Start, limit: 10, ..Asked::default() };
        let window = records.window(FACTORY, table, &asked, by).await.unwrap();
        (window.rows.len() as u64, window.looked)
    };
    for table in [TOPICS, AGENT_REQUESTS] {
        assert_eq!(counted(table, "all", &grace()).await, [0, 0, 0]);
    }
    hidden(&rig, &tables).await;
    for table in [TOPICS, AGENT_REQUESTS] {
        assert_eq!(
            counted(table, "all", &grace()).await,
            [0, 0, 0],
            "{table}: two are there, and neither is hers"
        );
        assert_eq!(looked(table, &grace()).await, (0, 0), "{table}");
        assert_eq!(counted(table, "all", &ada()).await, [2, 2, 2], "{table}");
    }
    for (table, status) in [(&tables.pages, "open"), (&tables.pages, "done"), (&tables.asks, "open")] {
        let mut said = json!({ "title": "Sheds", "status": status, "project": "yard" });
        if table.name == AGENT_REQUESTS {
            said["agent_project"] = json!("yard");
        }
        made(&rig, table, said).await;
    }
    assert_eq!(counted(TOPICS, "all", &grace()).await, [2, 2, 2]);
    assert_eq!(counted(TOPICS, "done", &grace()).await, [1, 2, 2], "one of the two she opens");
    assert_eq!(looked(TOPICS, &grace()).await, (2, 2));
    assert_eq!(counted(AGENT_REQUESTS, "all", &grace()).await, [1, 1, 1]);
    assert_eq!(counted(TOPICS, "done", &ada()).await, [1, 4, 4]);
}
