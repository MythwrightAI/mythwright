//! Rows of several tables of a project laid down together (`studio::laid`):
//! each checked as it would be written alone, and all of them written,
//! with what is said of each and what more the caller says, in one write;
//! or, where one is refused, none.

use journal::EventQuery;
use kernel::ErrorKind;
use serde_json::{Map, Value, json};
use studio::collections::Spec;
use studio::laid::Wanted;

use crate::{Rig, ada, agent};

fn data(value: Value) -> Map<String, Value> {
    value.as_object().cloned().unwrap()
}

fn spec(fields: Value) -> Spec {
    Spec::read(&fields, &json!(null), None).unwrap()
}

#[tokio::test]
async fn rows_of_two_tables_added_changed_and_taken_away_together_are_one_write_with_what_goes_with_them() {
    let rig = Rig::new().await;
    rig.studio.projects.create("Shop", None, &ada()).await.unwrap();
    let (collections, records) = (&rig.studio.collections, &rig.studio.records);
    let fields = json!({ "title": { "type": "text", "required": true }, "count": { "type": "number" } });
    collections.ensure("shop", "agents", spec(fields.clone()), None, &ada()).await.unwrap();
    collections.ensure("shop", "stages", spec(fields), None, &ada()).await.unwrap();
    let worker =
        records.add("shop", "agents", data(json!({ "title": "worker" })), &ada(), None).await.unwrap();
    let old = records.add("shop", "stages", data(json!({ "title": "old" })), &ada(), None).await.unwrap();
    let journal = rig.studio.collections.journal_of("shop");
    let before = journal.last_seq();

    let wanted = vec![
        Wanted::Change { id: worker.id.clone(), cells: data(json!({ "count": 3 })) },
        Wanted::Add { table: "agents".into(), cells: data(json!({ "title": "reviewer" })) },
        Wanted::Add { table: "stages".into(), cells: data(json!({ "title": "work" })) },
        Wanted::Remove { id: old.id.clone() },
    ];
    let also: studio::whole::Also = Box::new(|writing| {
        writing.say("collection.history", kernel::Source::actor("system"), json!({ "project": "shop" }))?;
        Ok(())
    });
    let laid = records.lay("shop", wanted, (&ada(), None), Some(also)).await.unwrap();
    assert_eq!(laid.added, ["shop-agents-2", "shop-stages-2"]);
    assert_eq!((laid.changed.len(), laid.removed.len()), (1, 1));

    let said = journal.read(EventQuery { after: before, limit: 1000, ..Default::default() }).await.unwrap();
    let topics: Vec<&str> = said.iter().map(|event| event.topic.as_str()).collect();
    assert_eq!(
        topics,
        // The row taken away goes into the Trash in the same write.
        [
            "record.updated",
            "record.created",
            "record.created",
            "record.removed",
            "trash.put",
            "collection.history"
        ]
    );
    assert_eq!(said[5].seq - said[0].seq, 5, "one after another, in one write");
    let agents = collections.records(&collections.get("shop", "agents").await.unwrap()).await.unwrap();
    assert_eq!(agents.len(), 2);
    assert!(
        collections
            .records(&collections.get("shop", "stages").await.unwrap())
            .await
            .unwrap()
            .iter()
            .all(|row| row.data["title"] == "work")
    );
}

#[tokio::test]
async fn where_one_row_is_refused_none_is_written_and_the_refusal_says_which() {
    let rig = Rig::new().await;
    rig.studio.projects.create("Shop", None, &ada()).await.unwrap();
    let (collections, records) = (&rig.studio.collections, &rig.studio.records);
    let fields = json!({
        "title": { "type": "text", "required": true },
        "wall": { "type": "choice", "of": ["on", "off"], "takes": { "off": "shell" } },
    });
    collections.ensure("shop", "agents", spec(fields), None, &ada()).await.unwrap();
    let narrow = agent("narrow", &["projects", "records", "board"]);
    let wanted = vec![
        Wanted::Add { table: "agents".into(), cells: data(json!({ "title": "fine" })) },
        Wanted::Add { table: "agents".into(), cells: data(json!({ "title": "loose", "wall": "off" })) },
    ];
    let refused = records.lay("shop", wanted, (&narrow, None), None).await.unwrap_err();
    assert_eq!(refused.at, Some(1));
    assert_eq!(refused.error.kind, ErrorKind::Denied, "{}", refused.error.message);
    let rows = collections.records(&collections.get("shop", "agents").await.unwrap()).await.unwrap();
    assert!(rows.is_empty(), "{rows:?}");
}

#[tokio::test]
async fn laying_the_same_team_replaces_a_missing_writer_without_changing_the_cells() {
    let rig = Rig::new().await;
    rig.studio.projects.create("Shop", None, &ada()).await.unwrap();
    let fields = spec(json!({"title":{"type":"text"}})).taking(Some("agents:write")).unwrap();
    let table = rig.studio.collections.ensure("shop", "agents", fields, None, &ada()).await.unwrap();
    let records = &rig.studio.records;
    let mut key = ada();
    key.key = Some("gone".into());
    let row = records.add("shop", "agents", data(json!({"title":"worker"})), &key, None).await.unwrap();
    for (writer, why) in [(Some("key:gone"), "key:gone"), (None, "no writer is recorded")] {
        let mut old = row.clone();
        old.written_by = writer.map(str::to_owned);
        let refusal = rig.studio.check_writers(&table, &[old], "agents:write", &ada()).await.unwrap_err();
        assert!(refusal.message.contains(why), "{}", refusal.message);
        assert!(refusal.message.contains(&format!("{} settings apply shop team", brand::CLI)));
    }
    let wanted = vec![Wanted::Change { id: row.id.clone(), cells: Map::new() }];
    let laid = records.lay("shop", wanted, (&ada(), None), None).await.unwrap();
    assert!(laid.changed.is_empty());
    let now = records.get(&row.id, &ada()).await.unwrap();
    assert_eq!(now.data, row.data);
    assert_eq!(now.written_by.as_deref(), Some("user:ada"));
    assert_eq!(now.edited_by, row.edited_by);
}

#[tokio::test]
async fn a_rule_of_the_factorys_watcher_has_a_writer_only_once_somebody_who_may_write_it_saved_it() {
    let rig = Rig::new().await;
    rig.studio.projects.create("Shop", None, &ada()).await.unwrap();
    let (collections, records) = (&rig.studio.collections, &rig.studio.records);
    let fields = || spec(json!({"title":{"type":"text"},"work":{"type":"text"},"on":{"type":"flag"}}));
    let owner = Some("std/keep-moving");
    let narrow = agent("narrow", &["records", "projects"]);
    let writer = |id: String| async move { records.get(&id, &ada()).await.unwrap().written_by };

    // Written while anybody might, it has none, and has none still once the table is guarded.
    collections.ensure("shop", "reminders", fields(), owner, &ada()).await.unwrap();
    let cells = data(json!({"title":"Doing","work":"other work","on":true}));
    let row = records.add("shop", "reminders", cells, &narrow, None).await.unwrap();
    assert_eq!(writer(row.id.clone()).await, None);
    let guarded = fields().taking(Some("admin")).unwrap();
    let table = collections.ensure("shop", "reminders", guarded, owner, &ada()).await.unwrap();
    assert!(studio::watcher_rules(&table));
    assert_eq!(writer(row.id.clone()).await, None);
    assert!(!records.directs_watcher("").await.unwrap());

    // Saved as it is by somebody who may not write it, nothing: by somebody who may, it is theirs, and no cell changed.
    let same = || data(json!({"work":"other work"}));
    assert!(records.update(&row.id, same(), &narrow, None).await.is_err());
    assert_eq!(writer(row.id.clone()).await, None);
    let saved = records.update(&row.id, same(), &ada(), None).await.unwrap();
    assert_eq!((saved.written_by.as_deref(), &saved.data), (Some("user:ada"), &row.data));

    // Out of the Trash it comes back only by somebody who may write it, and as theirs.
    let journal = rig.journal.records_of(Some("shop"));
    let trash = records.remove(&row.id, &ada(), None).await.unwrap();
    let entry = studio::trash::rows(&journal, trash).await.unwrap().pop().unwrap();
    let refused = collections.restore_record(&journal, &entry, &narrow).await.unwrap_err();
    assert!(refused.message.contains("admin"), "{}", refused.message);
    collections.restore_record(&journal, &entry, &ada()).await.unwrap();
    assert_eq!(writer(row.id.clone()).await.as_deref(), Some("user:ada"));

    // And changed while its guard is off, nobody vouches for it any more.
    collections.ensure("shop", "reminders", fields(), owner, &ada()).await.unwrap();
    records.update(&row.id, data(json!({"work":"yet other work"})), &narrow, None).await.unwrap();
    assert_eq!(writer(row.id.clone()).await, None);
}

#[tokio::test]
async fn restoring_a_team_checks_the_restorers_right_to_give_every_cell() {
    let rig = Rig::new().await;
    rig.studio.projects.create("Shop", None, &ada()).await.unwrap();
    let fields = spec(json!({
        "title":{"type":"text"},
        "wall":{"type":"choice","of":["on","off"],"takes":{"off":"shell"}},
        "commands":{"type":"list","takes":"shell"},
        "reads":{"type":"list","takes":"shell"},
        "holds":{"type":"list","takes":"each"}
    }))
    .taking(Some("agents:write"))
    .unwrap();
    let collections = &rig.studio.collections;
    collections.ensure("shop", "agents", fields, None, &ada()).await.unwrap();
    let journal = rig.journal.records_of(Some("shop"));
    let records = &rig.studio.records;
    for (name, value) in [
        ("wall", json!("off")),
        ("commands", json!(["check"])),
        ("reads", json!(["~/docs"])),
        ("holds", json!(["shell"])),
    ] {
        let row = records
            .add("shop", "agents", data(json!({"title":name, (name):value})), &ada(), None)
            .await
            .unwrap();
        let trash = records.remove(&row.id, &ada(), None).await.unwrap();
        let entry = studio::trash::rows(&journal, trash).await.unwrap().pop().unwrap();
        for (scopes, missing) in
            [(vec!["records", "projects"], "agents:write"), (vec!["records", "projects", "agents"], "shell")]
        {
            let by = agent("narrow", &scopes);
            let refused = collections.restore_record(&journal, &entry, &by).await.unwrap_err();
            assert!(refused.message.contains(missing), "{name}: {}", refused.message);
            assert!(records.get(&row.id, &ada()).await.is_err());
        }
        let mut by = ada();
        by.key = Some("restorer".into());
        collections.restore_record(&journal, &entry, &by).await.unwrap();
        let restored = records.get(&row.id, &ada()).await.unwrap();
        assert_eq!(restored.written_by.as_deref(), Some("key:restorer"));
        assert_eq!(restored.data, row.data);
    }
}

#[tokio::test]
async fn applying_beside_an_owners_unchanged_shell_cell_leaves_its_writer_alone() {
    let rig = Rig::new().await;
    let identity = &rig.studio.identity;
    let owner = identity.principal_of(&identity.make_owner().await.unwrap().unwrap().account);
    rig.studio.projects.create("Shop", None, &owner).await.unwrap();
    let fields = spec(json!({"title":{"type":"text"},"commands":{"type":"list","takes":"shell"}}))
        .taking(Some("agents:write"))
        .unwrap();
    rig.studio.collections.ensure("shop", "agents", fields, None, &owner).await.unwrap();
    let records = &rig.studio.records;
    let row = records
        .add("shop", "agents", data(json!({"title":"worker","commands":["check"]})), &owner, None)
        .await
        .unwrap();
    let mut by = owner.clone();
    by.key = Some("narrow".into());
    by.scopes = vec!["projects".into(), "records".into(), "agents:write".into()];
    let wanted = vec![
        Wanted::Change { id: row.id.clone(), cells: Map::new() },
        Wanted::Add { table: "agents".into(), cells: data(json!({"title":"helper"})) },
    ];
    let laid = records.lay("shop", wanted, (&by, None), None).await.unwrap();
    assert_eq!(records.get(&row.id, &owner).await.unwrap().written_by, Some(owner.actor()));
    assert_eq!(records.get(&laid.added[0], &owner).await.unwrap().written_by.as_deref(), Some("key:narrow"));
}

#[tokio::test]
async fn fleet_folders_are_checked_on_add_change_batch_and_settings_writes() {
    let rig = Rig::new().await;
    let by = ada();
    rig.studio.projects.create("Shop", None, &by).await.unwrap();
    let team = spec(json!({
        "title": {"type":"text"}, "reads": {"type":"list"}, "changes": {"type":"list"}
    }))
    .taking(Some("agents:write"))
    .unwrap();
    let table = rig.studio.collections.ensure("shop", "agents", team, None, &by).await.unwrap();
    let records = &rig.studio.records;
    let row = data(json!({"title":"worker", "reads":["~"], "changes":["/a", "~/x", ""]}));
    let worker = records.add("shop", "agents", row, &by, None).await.unwrap();
    let mut accepted = Vec::new();
    for field in ["reads", "changes"] {
        let cells = data(json!({field: ["/a", "../x"]}));
        let mut added = cells.clone();
        added.insert("title".into(), json!("tester"));
        let ids = std::slice::from_ref(&worker.id);
        let wanted = vec![Wanted::Add { table: "agents".into(), cells: added.clone() }];
        let results = [
            ("add", records.add("shop", "agents", added, &by, None).await.err()),
            ("change", records.update(&worker.id, data(json!({field: ["../x"]})), &by, None).await.err()),
            ("batch", records.setting_many(("shop", "agents"), ids, cells, &by).await.err()),
            ("settings", records.lay("shop", wanted, (&by, None), None).await.err().map(|e| e.error)),
        ];
        for (way, error) in results {
            if let Some(error) = error {
                assert_eq!(error.kind, ErrorKind::Invalid);
                for word in [field, "../x", "/opt/tools", "~/.cargo"] {
                    assert!(error.message.contains(word), "{way} {error}");
                }
            } else {
                accepted.push((field, way));
            }
        }
    }
    assert!(accepted.is_empty(), "{accepted:?}");
    assert_eq!(records.get(&worker.id, &by).await.unwrap().data, worker.data);
    assert_eq!(rig.studio.collections.records(&table).await.unwrap().len(), 1);
}

#[tokio::test]
async fn a_team_row_with_old_bad_folders_takes_a_new_count_and_can_be_repaired_one_cell_at_a_time() {
    let rig = Rig::new().await;
    let by = ada();
    rig.studio.projects.create("Shop", None, &by).await.unwrap();
    let (collections, records) = (&rig.studio.collections, &rig.studio.records);
    let fields = json!({
        "title": {"type":"text"}, "count": {"type":"number"},
        "reads": {"type":"list"}, "changes": {"type":"list"}
    });
    let team = spec(fields).taking(Some("agents:write")).unwrap();
    collections.ensure("shop", "agents", team, None, &by).await.unwrap();
    let cells = data(json!({"title":"worker", "count":1}));
    let row = records.add("shop", "agents", cells, &by, None).await.unwrap();
    // Leave both lists as an older daemon could have written them.
    let id = row.id.clone();
    let db = rig.journal.records_of(Some("shop")).db().clone();
    db.call(move |connection| {
        connection.execute(
            "UPDATE records SET data = json_set(data, '$.reads', json_array('tools'), '$.changes', json_array('../tools')) WHERE id = ?1",
            [id],
        )
    }).await.unwrap();
    let changed = records.update(&row.id, data(json!({"count":2})), &by, None).await.unwrap();
    assert_eq!(changed.data["count"], 2);
    for field in ["reads", "changes"] {
        assert_eq!(
            changed.data[field],
            if field == "reads" { json!(["tools"]) } else { json!(["../tools"]) }
        );
        let bad = records.update(&row.id, data(json!({field:["/a/../b"]})), &by, None).await;
        assert_eq!(bad.unwrap_err().kind, ErrorKind::Invalid);
        records.update(&row.id, data(json!({field:["~/tools"]})), &by, None).await.unwrap();
    }
}
