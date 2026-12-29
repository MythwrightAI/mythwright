//! A row held to its place (decision 0012, D5) asked for by its id where no path names it: several rows done to at
//! once (`studio::batch`), and a window about a row or of rows named (`studio::window`). Whoever does not open where a
//! page is, or where an agent was asked, is answered word for word as for a number nobody has, and nothing is done.

use std::collections::BTreeSet;

use kernel::place::{AGENT_REQUESTS, FACTORY};
use kernel::topics::TOPICS;
use kernel::{ErrorKind, Opens, Principal, PrincipalKind};
use serde_json::{Map, Value, json};
use studio::collections::Spec;
use studio::window::{Asked, Reading};
use studio::{Collection, Record};

use crate::{Rig, ada};

/// What only a row Grace does not open says.
pub const WORD: &str = "Zanzibar";

/// Grace, who opens `yard` and the workspace `ours`, holding `scopes`.
pub fn grace_with(scopes: &[&str]) -> Principal {
    Principal {
        kind: PrincipalKind::User,
        id: "grace".into(),
        name: "Grace".into(),
        scopes: scopes.iter().map(|scope| scope.to_string()).collect(),
        key: None,
        held_back: Vec::new(),
        opens: Opens::Only {
            projects: BTreeSet::from(["yard".to_string()]),
            workspaces: BTreeSet::from(["ours".to_string()]),
        },
    }
}

pub fn grace() -> Principal {
    grace_with(&["records:read", "records:write", "agents:read"])
}

pub fn cells(said: Value) -> Map<String, Value> {
    said.as_object().unwrap().clone()
}

/// The factory's two tables whose rows are each held to their place, and an ordinary one of `yard`.
pub struct Tables {
    pub pages: Collection,
    pub asks: Collection,
    pub notes: Collection,
}

pub async fn tables(rig: &Rig) -> Tables {
    for project in ["Shop", "Yard"] {
        rig.studio.projects.create(project, None, &ada()).await.unwrap();
    }
    let declared = async |project: &str, name: &str, spec: Spec| {
        rig.studio.collections.ensure(project, name, spec, None, &ada()).await.unwrap()
    };
    let views = json!({
        "all": { "kind": "table" },
        "done": { "kind": "table", "only": { "status": ["done"] } },
    });
    let status = json!({ "type": "choice", "of": ["open", "done"] });
    let fields = json!({ "title": { "type": "text", "required": true }, "status": status });
    let pages = Spec::read(&fields, &views, None).unwrap().modelled(Some(kernel::topics::MODEL));
    let asked = json!({
        "title": { "type": "text" }, "status": status, "project": { "type": "text" },
        "workspace": { "type": "text" }, "agent_project": { "type": "text" },
    });
    let asks = Spec::read(&asked, &views, None).unwrap().read_by(Some("agents:read")).unwrap();
    let notes = Spec::read(&fields, &views, None).unwrap();
    Tables {
        pages: declared(FACTORY, TOPICS, pages).await,
        asks: declared(FACTORY, AGENT_REQUESTS, asks).await,
        notes: declared("yard", "notes", notes).await,
    }
}

/// A row of `table`, made as its keeper makes one.
pub async fn made(rig: &Rig, table: &Collection, said: Value) -> Record {
    rig.studio.collections.add(table, cells(said), 1.0, &ada()).await.unwrap()
}

/// Each row Grace does not open, with the table it is of and what is asked of its place: a page of `shop`, a page of
/// the workspace `theirs`, an ask made in `shop`, and one made in `yard` of an agent of `shop`'s.
pub async fn hidden(rig: &Rig, tables: &Tables) -> Vec<(Collection, Record)> {
    let mut hidden = Vec::new();
    for (table, place) in [
        (&tables.pages, json!({ "project": "shop" })),
        (&tables.pages, json!({ "workspace": "theirs" })),
        (&tables.asks, json!({ "project": "shop", "agent_project": "shop" })),
        (&tables.asks, json!({ "project": "yard", "agent_project": "shop" })),
    ] {
        let mut said = json!({ "title": format!("{WORD} plans"), "status": "open" });
        said.as_object_mut().unwrap().extend(cells(place));
        hidden.push((table.clone(), made(rig, table, said).await));
    }
    hidden
}

/// The id of a row of `table` nobody has.
pub fn nobody(table: &Collection) -> String {
    studio::collections::record_id(&table.project, &table.name, 999)
}

/// What is said and kept of rows done to, so far.
async fn done(rig: &Rig) -> (usize, usize) {
    let said = rig.events("record.updated,record.removed,trash.put").await.len();
    let kept = studio::trash::rows(&rig.journal.records_of(Some(FACTORY)), None).await.unwrap().len();
    (said, kept)
}

/// What a batch over `ids` of `table` answers `by`, setting and then removing: each refusal's kind and words.
async fn refused(rig: &Rig, table: &Collection, ids: &[String], by: &Principal) -> Vec<(ErrorKind, String)> {
    let (records, at) = (&rig.studio.records, (table.project.as_str(), table.name.as_str()));
    let set = records.setting_many(at, ids, cells(json!({ "status": "done" })), by).await.unwrap_err();
    let removed = records.removing_many(at, ids, by).await.unwrap_err();
    [set, removed].into_iter().map(|refused| (refused.kind, refused.message)).collect()
}

#[tokio::test]
async fn a_batch_over_a_row_of_a_place_not_opened_answers_as_for_one_nobody_has_and_does_nothing() {
    let rig = Rig::new().await;
    let tables = tables(&rig).await;
    for (table, row) in hidden(&rig, &tables).await {
        let (before, missing) = (done(&rig).await, nobody(&table));
        let answered = refused(&rig, &table, std::slice::from_ref(&row.id), &grace()).await;
        let meant = refused(&rig, &table, std::slice::from_ref(&missing), &grace()).await;
        for ((kind, words), (meant, said)) in answered.into_iter().zip(meant) {
            assert_eq!((kind, words.replace(&row.id, &missing)), (meant, said));
            assert_eq!(kind, ErrorKind::NotFound);
            assert!(words.contains("nothing was done to any of the rows"), "{words}");
        }
        assert_eq!(done(&rig).await, before, "nothing of {} is said or kept", row.id);
        let (_, now) = rig.studio.collections.record(&row.id).await.unwrap();
        assert_eq!((now.data, now.updated), (row.data, row.updated));
    }
}

#[tokio::test]
async fn one_page_of_a_place_not_opened_among_two_that_are_leaves_all_three_as_they_were() {
    let rig = Rig::new().await;
    let tables = tables(&rig).await;
    let page = |title: &str| json!({ "title": title, "status": "open", "project": "yard" });
    let first = made(&rig, &tables.pages, page("Sheds")).await;
    let last = made(&rig, &tables.pages, page("Gates")).await;
    for (table, row) in hidden(&rig, &tables).await.into_iter().take(2) {
        let (before, missing) = (done(&rig).await, nobody(&table));
        let among = |id: &str| [first.id.clone(), id.to_string(), last.id.clone()];
        let answered = refused(&rig, &table, &among(&row.id), &grace()).await;
        let meant = refused(&rig, &table, &among(&missing), &grace()).await;
        for ((kind, words), meant) in answered.into_iter().zip(meant) {
            assert_eq!((kind, words.replace(&row.id, &missing)), meant);
        }
        assert_eq!(done(&rig).await, before);
        for was in [&first, &row, &last] {
            let (_, now) = rig.studio.collections.record(&was.id).await.unwrap();
            assert_eq!((&now.data, now.updated), (&was.data, was.updated));
        }
    }
}

#[tokio::test]
async fn a_window_about_a_row_of_a_place_not_opened_and_that_row_named_answer_as_for_one_nobody_has() {
    let rig = Rig::new().await;
    let tables = tables(&rig).await;
    let records = &rig.studio.records;
    for (table, row) in hidden(&rig, &tables).await {
        let missing = nobody(&table);
        let at = (table.project.as_str(), table.name.as_str());
        for view in [None, Some("all".to_string()), Some("done".to_string())] {
            let asked = Asked { view, limit: 10, ..Asked::default() };
            // By its id and by its number, each beside the same of a row nobody has.
            let number = row.number.to_string();
            for (said, nobodys) in [(row.id.as_str(), missing.as_str()), (number.as_str(), "999")] {
                let about = async |said: &str| {
                    let asked = Asked { reading: Reading::Around(said.to_string()), ..asked.clone() };
                    match records.window(at.0, at.1, &asked, &grace()).await {
                        Ok(answer) => panic!("a window about {said}: {}", answer.json()),
                        Err(refused) => (refused.kind, refused.message),
                    }
                };
                let (kind, words) = about(said).await;
                let quoted = |said: &str| format!("`{said}`");
                assert_eq!((kind, words.replace(&quoted(said), &quoted(nobodys))), about(nobodys).await);
                assert_eq!(kind, ErrorKind::NotFound);
            }
            let ids = [row.id.clone(), missing.clone()];
            let named = records.window_ids(at.0, at.1, &asked, &ids, &grace()).await.unwrap();
            let nothing = |id: &str| json!({ "id": id, "in": false, "row": null });
            assert_eq!(named, [nothing(&row.id), nothing(&missing)]);
        }
    }
}

#[tokio::test]
async fn a_row_found_for_somebody_is_found_as_one_nobody_has_where_they_do_not_open_it() {
    let rig = Rig::new().await;
    let tables = tables(&rig).await;
    let collections = &rig.studio.collections;
    let hers = made(&rig, &tables.pages, json!({ "title": "Sheds", "project": "yard" })).await;
    let note = made(&rig, &tables.notes, json!({ "title": "Nails" })).await;
    let ask = json!({ "title": "Left?", "project": "yard", "agent_project": "yard" });
    let ask = made(&rig, &tables.asks, ask).await;
    let shop = Spec::read(&json!({ "title": { "type": "text" } }), &Value::Null, None).unwrap();
    let shop = collections.ensure("shop", "notes", shop, None, &ada()).await.unwrap();
    let theirs = made(&rig, &shop, json!({ "title": WORD })).await;
    let mut shut = hidden(&rig, &tables).await;
    shut.push((shop, theirs));
    // An ordinary table's row of a project she does not open, and an ask she could open but for its table's own scope.
    let bare = grace_with(&["records:read", "records:write"]);
    let kept = [(tables.asks.clone(), ask.clone())];
    let grace = grace();
    for (by, (table, row)) in
        shut.iter().map(|shut| (&grace, shut)).chain(kept.iter().map(|shut| (&bare, shut)))
    {
        let refused = collections.record_for(&row.id, by).await.unwrap_err();
        let missing = nobody(table);
        let nobodys = collections.record_for(&missing, by).await.unwrap_err();
        assert_eq!(
            (refused.kind, refused.message.replace(&row.id, &missing)),
            (nobodys.kind, nobodys.message)
        );
        assert!(collections.row_for(table, &row.id, by).await.unwrap().is_none());
        // Ada opens it.
        assert_eq!(collections.record_for(&row.id, &ada()).await.unwrap().1.id, row.id);
    }
    for (table, row) in [(&tables.pages, &hers), (&tables.notes, &note), (&tables.asks, &ask)] {
        assert_eq!(collections.record_for(&row.id, &grace).await.unwrap().1.data, row.data);
        let found = collections.rows_for(table, &[nobody(table), row.id.clone()], &grace).await.unwrap();
        let found: Vec<Option<&str>> =
            found.iter().map(|one| one.as_ref().map(|one| one.id.as_str())).collect();
        assert_eq!(found, [None, Some(row.id.as_str())]);
    }
}

#[tokio::test]
async fn whoever_opens_where_a_page_is_reads_changes_and_removes_it_by_its_id_as_before() {
    let rig = Rig::new().await;
    let tables = tables(&rig).await;
    let records = &rig.studio.records;
    // Who writes and does not read changes several at once, as they change one.
    let writer = grace_with(&["records:write"]);
    for (table, place) in [
        (&tables.pages, json!({ "project": "yard" })),
        (&tables.pages, json!({ "workspace": "ours" })),
        (&tables.notes, json!({})),
    ] {
        let at = (table.project.as_str(), table.name.as_str());
        for (by, reads) in [(grace(), true), (ada(), true), (writer.clone(), false)] {
            let mut ids = Vec::new();
            for title in ["Sheds", "Gates"] {
                let mut said = json!({ "title": title, "status": "open" });
                said.as_object_mut().unwrap().extend(cells(place.clone()));
                ids.push(made(&rig, table, said).await.id);
            }
            if reads {
                // A page the view leaves out is handed back, with what keeps it out; and one it shows, where it stands.
                for (view, shown) in [("done", false), ("all", true)] {
                    let asked = Asked { view: Some(view.into()), limit: 10, ..Asked::default() };
                    let about = Asked { reading: Reading::Around(ids[0].clone()), ..asked.clone() };
                    let around = records.window(at.0, at.1, &about, &by).await.unwrap().around.unwrap();
                    assert_eq!((&around["in"], &around["row"]["id"]), (&json!(shown), &json!(ids[0])));
                    assert_eq!(around["row"]["data"]["title"], "Sheds");
                    assert_eq!(around.get("kept_out").is_some(), !shown, "{around}");
                    let named = records.window_ids(at.0, at.1, &asked, &ids, &by).await.unwrap();
                    for (one, id) in named.iter().zip(&ids) {
                        assert_eq!((&one["in"], &one["row"]["id"]), (&json!(shown), &json!(id)));
                    }
                }
            }
            let set = records.setting_many(at, &ids, cells(json!({ "status": "done" })), &by).await.unwrap();
            assert_eq!(set.iter().map(|one| &one.id).collect::<Vec<_>>(), ids.iter().collect::<Vec<_>>());
            let gone = records.removing_many(at, &ids, &by).await.unwrap();
            assert_eq!((gone.removed, gone.trash.is_some()), (2, true));
            assert!(rig.studio.collections.record(&ids[0]).await.is_err());
        }
    }
    // Ada, who opens everything, reads and does what she did to every one Grace does not open.
    for (table, row) in hidden(&rig, &tables).await {
        let at = (table.project.as_str(), table.name.as_str());
        let about = Asked { reading: Reading::Around(row.id.clone()), limit: 10, ..Asked::default() };
        let around = records.window(at.0, at.1, &about, &ada()).await.unwrap().around.unwrap();
        assert_eq!(around["row"]["data"]["title"], format!("{WORD} plans"));
        let ids = [row.id.clone()];
        let set = records.setting_many(at, &ids, cells(json!({ "status": "done" })), &ada()).await.unwrap();
        assert_eq!(set.len(), 1);
        assert_eq!(records.removing_many(at, &ids, &ada()).await.unwrap().removed, 1);
    }
}
