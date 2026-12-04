//! A relation shown on the rows it names (`shown_on`, card 851): turned on
//! for a column that names rows, declared with the table or added; kept
//! when the table is declared again, as a chosen label is; gone where the
//! column names rows no longer; and refused of a column that names none.

use kernel::ErrorKind;
use serde_json::{Value, json};
use studio::Collections;
use studio::added::Change;
use studio::collections::Spec;

use crate::{Rig, ada};

/// Declares `tasks` in the project `shop`, its `after` what this says.
async fn tasks(collections: &Collections, after: Value) -> studio::Collection {
    let fields = json!({ "title": { "type": "text", "required": true }, "after": after });
    let spec = Spec::read(&fields, &json!({ "rows": { "kind": "table" } }), None).unwrap();
    collections.ensure("shop", "tasks", spec, None, &ada()).await.unwrap()
}

#[tokio::test]
async fn a_relation_shown_on_the_rows_it_names_is_kept_through_a_declaration_and_only_a_relation_is() {
    let rig = Rig::new().await;
    rig.studio.projects.create("Shop", None, &ada()).await.unwrap();
    let collections = &rig.studio.collections;
    let relation = json!({ "type": "record", "of": "tasks" });
    assert!(!tasks(collections, relation.clone()).await.field("after").unwrap().shown_on);
    let shown =
        collections.change_column("shop", "tasks", "after", Change::ShownOn(true), &ada()).await.unwrap();
    assert!(shown.field("after").unwrap().shown_on);
    assert!(
        tasks(collections, relation.clone()).await.field("after").unwrap().shown_on,
        "kept when declared again"
    );
    // Declared as words, it names no rows, and shows on none.
    assert!(!tasks(collections, json!({ "type": "text" })).await.field("after").unwrap().shown_on);
    let refused =
        collections.change_column("shop", "tasks", "after", Change::ShownOn(true), &ada()).await.unwrap_err();
    assert_eq!(refused.kind, ErrorKind::Invalid, "{refused}");
    assert!(refused.message.contains("only a relation"), "{refused}");
}
