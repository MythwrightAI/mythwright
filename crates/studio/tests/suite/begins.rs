//! A row that names a version of a blueprint is begun later by the factory, which asks nobody: so the version is asked
//! for whoever writes it (`typed::begins`, decision 0012, card 1865). One kept for a project they do not open is
//! refused as one nobody has, and a row that says one already goes on, whoever changes the rest of it.

use std::sync::Arc;

use journal::Logs;
use kernel::{Opens, Principal};
use runner::{Engine, Registry};
use serde_json::{Map, Value, json};
use studio::collections::Spec;

use crate::plan::{Planned, plan};
use crate::{Rig, ada};

/// Somebody who holds everything and opens the yard alone.
fn grace() -> Principal {
    let opens = Opens::Only { projects: ["yard".to_string()].into(), workspaces: Default::default() };
    Principal { id: "grace".into(), name: "Grace".into(), opens, ..ada() }
}

fn row(value: Value) -> Map<String, Value> {
    value.as_object().unwrap().clone()
}

#[tokio::test]
async fn a_row_newly_names_no_version_kept_for_a_project_its_writer_does_not_open() {
    let rig = Rig::new().await;
    for project in ["Shop", "Yard"] {
        rig.studio.projects.create(project, None, &ada()).await.unwrap();
    }
    let fields = json!({
        "name": { "type": "text", "required": true },
        "pipeline": { "type": "text" },
    });
    let spec = Spec::read(&fields, &json!(null), None).unwrap();
    rig.studio.collections.ensure("yard", "triggers", spec, None, &ada()).await.unwrap();
    let logs = Logs::new(rig.dir.join("logs"));
    let engine = Engine::new(rig.journal.clone(), logs, Registry::new()).await.unwrap();
    let planned = Arc::new(Planned::default());
    planned.add_for("shop", plan("recipe", &[], Vec::new(), json!({})));
    planned.add(plan("open", &[], Vec::new(), json!({})));
    engine.set_behaviours(planned);
    rig.studio.attach(&engine);

    let add = async |name: &str, pipeline: &str, who: &Principal| {
        let said = row(json!({ "name": name, "pipeline": pipeline }));
        rig.studio.records.add("yard", "triggers", said, who, None).await
    };
    let hidden = add("a", "test/recipe@1", &grace()).await.unwrap_err();
    let nobodys = add("a", "test/recipe@9", &grace()).await.unwrap_err();
    assert_eq!(hidden.kind, nobodys.kind);
    assert_eq!(hidden.message, nobodys.message.replace("@9", "@1"));
    assert!(hidden.message.contains("names the blueprint `test/recipe@1`, and there is none"), "{hidden}");
    // One kept from nobody, and a name alone, which is found as its time comes.
    add("b", "test/open@1", &grace()).await.unwrap();
    add("c", "test/recipe", &grace()).await.unwrap();

    // Written by who opens the shop, it is there; the rest of it is hers to change, and that cell to say again.
    let held = add("d", "test/recipe@1", &ada()).await.unwrap();
    let change = async |said: Value| rig.studio.records.update(&held.id, row(said), &grace(), None).await;
    change(json!({ "name": "e" })).await.unwrap();
    change(json!({ "name": "f", "pipeline": "test/recipe@1" })).await.unwrap();
    change(json!({ "pipeline": "test/open@1" })).await.unwrap();
    let back = change(json!({ "pipeline": "test/recipe@1" })).await.unwrap_err();
    assert_eq!(back.message, hidden.message, "taken out, it is not hers to put back");
    engine.halt();
}

#[tokio::test]
async fn the_names_a_row_newly_says_are_those_with_a_version_that_its_cells_did_not_hold() {
    let rig = Rig::new().await;
    rig.studio.projects.create("Yard", None, &ada()).await.unwrap();
    let fields = json!({
        "does": { "type": "text" }, "review": { "type": "text" }, "title": { "type": "text" },
        "runs": { "type": "text", "offers": "blueprints" },
    });
    for table in ["stages", "chores"] {
        let spec = Spec::read(&fields, &json!(null), None).unwrap();
        rig.studio.collections.ensure("yard", table, spec, None, &ada()).await.unwrap();
    }
    let cases = [
        ("stages", json!({ "does": "a@1", "review": "b", "title": "c@1" }), None, vec!["does a@1"]),
        ("stages", json!({ "review": "a@1, b, c@2" }), None, vec!["review a@1", "review c@2"]),
        // A cell that was not changed is not in what it held; one that was says what is new in it.
        ("stages", json!({ "does": "a@1", "title": "new" }), Some(json!({ "title": "old" })), vec![]),
        ("stages", json!({ "does": "a@2" }), Some(json!({ "does": "a@1" })), vec!["does a@2"]),
        ("stages", json!({ "review": "b@1, a@1" }), Some(json!({ "review": "a@1" })), vec!["review b@1"]),
        // Any other table, by what its fields say of themselves.
        ("chores", json!({ "does": "a@1", "runs": "b@1" }), None, vec!["runs b@1"]),
    ];
    for (table, data, was, wanted) in cases {
        let collection = rig.studio.collections.get("yard", table).await.unwrap();
        let was = was.map(row);
        let found = typed::begins::versions(&collection, &row(data.clone()), was.as_ref());
        let mut found: Vec<String> = found.into_iter().map(|(cell, name)| format!("{cell} {name}")).collect();
        found.sort();
        assert_eq!(found, wanted, "{table}: {data}");
    }
}
