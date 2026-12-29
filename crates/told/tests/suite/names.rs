//! A cell that names a version of a blueprint is asked for as it is written: whether the version is there is asked of
//! whoever asks, and again as somebody approves it, since the change is made as theirs (decision 0012, card 1865).
//! One kept for a project they do not open is one nobody has, whoever could approve it.

use std::sync::Arc;

use journal::Logs;
use kernel::{ErrorKind, Principal};
use runner::{Engine, Registry};
use serde_json::{Value, json};
use studio::CredentialKind;
use studio::collections::Spec;
use told::{Ask, Came};

use crate::asks::{asked, asks};
use crate::plan::{Planned, naming, plan};
use crate::{Rig, agent};

/// The helper as it is let in: an agent that writes records, holds no `agents:write` and opens what its rows say.
fn helper(rig: &Rig) -> Principal {
    let helper = agent("helper", &["projects", "records", "channels"]);
    Principal { opens: rig.studio.identity.opens_of_actor("agent:helper"), ..helper }
}

/// The shop, which the helper does not open, and the yard, which it does, with a table of triggers there whose
/// pipeline takes what it does not hold.
async fn yard(rig: &Rig) {
    for project in ["Shop", "Yard"] {
        rig.studio.projects.create(project, None, &rig.ada).await.unwrap();
    }
    let scopes = Some(vec!["projects".into(), "records".into(), "channels".into()]);
    rig.studio.identity.issue(CredentialKind::Agent, "helper", "helper", scopes).await.unwrap();
    rig.studio.identity.name_member("yard", "agent:helper", &rig.ada).await.unwrap();
    let fields = json!({
        "name": { "type": "text", "required": true },
        "pipeline": { "type": "text", "takes": "agents:write" },
        "with": { "type": "list", "takes": "agents:write" },
    });
    let spec = Spec::read(&fields, &json!(null), None).unwrap();
    rig.studio.collections.ensure("yard", "triggers", spec, None, &rig.ada).await.unwrap();
}

/// A trigger that names `pipeline`, written by who opens everything.
async fn trigger(rig: &Rig, pipeline: &str) -> String {
    let said = json!({ "name": "nightly", "pipeline": pipeline }).as_object().cloned().unwrap();
    rig.studio.records.add("yard", "triggers", said, &rig.ada, None).await.unwrap().id
}

/// Has the studio ask an engine that keeps `test/recipe@1` for the shop alone and `test/open@1` for everybody, with
/// `test/crew`, whose setting `crews` names blueprints.
async fn attached(rig: &Rig) -> Engine {
    let logs = Logs::new(rig.dir.join("logs"));
    let engine = Engine::new(rig.journal.clone(), logs, Registry::new()).await.unwrap();
    let planned = Arc::new(Planned::default());
    planned.add_for("shop", plan("recipe", &[], Vec::new(), json!({})));
    planned.add(plan("open", &[], Vec::new(), json!({})));
    planned.add(naming(plan("crew", &["crews"], Vec::new(), json!({})), "crews"));
    engine.set_behaviours(planned);
    rig.studio.attach(&engine);
    engine
}

/// The helper asking for the pipeline of `row` to be `pipeline`.
async fn asking(rig: &Rig, row: &str, pipeline: &str) -> kernel::Result<Came> {
    let fields = json!({ "pipeline": pipeline }).as_object().cloned().unwrap();
    asks(rig).ask(&helper(rig), row, fields, "it is due", None, json!({})).await
}

async fn pipeline(rig: &Rig, row: &str) -> Value {
    rig.studio.collections.record(row).await.unwrap().1.data["pipeline"].clone()
}

#[tokio::test]
async fn a_version_kept_for_a_project_the_asker_does_not_open_is_not_asked_for_whoever_could_approve_it() {
    // With the owner alone, who opens everything; and with somebody who opens both projects beside.
    for beside in [false, true] {
        let rig = Rig::new().await;
        yard(&rig).await;
        let row = trigger(&rig, "test/open").await;
        let engine = attached(&rig).await;
        for project in ["shop", "yard"].iter().filter(|_| beside) {
            rig.studio.identity.name_member(project, &rig.grace.actor(), &rig.ada).await.unwrap();
        }
        let hidden = asking(&rig, &row, "test/recipe@1").await.unwrap_err();
        let nobodys = asking(&rig, &row, "test/recipe@9").await.unwrap_err();
        assert_eq!((hidden.kind, nobodys.kind), (ErrorKind::Invalid, ErrorKind::Invalid));
        assert_eq!(hidden.message, nobodys.message.replace("@9", "@1"));
        assert!(
            hidden.message.contains("names the blueprint `test/recipe@1`, and there is none"),
            "in the words a write of it is refused in: {hidden}"
        );
        assert!(rig.events("record.asked").await.is_empty(), "nothing is kept");

        // One that is there for the asker is kept, and so is a name alone, which finds what the yard has.
        let Came::Asked(ask) = asking(&rig, &row, "test/open@1").await.unwrap() else { panic!("kept") };
        assert_eq!(ask.named.len(), 1 + usize::from(beside), "{:?}", ask.named);
        assert!(matches!(asking(&rig, &row, "test/recipe").await.unwrap(), Came::Asked(_)));
        let approved = asks(&rig).decide(&rig.ada, &ask.id, true, "").await.unwrap();
        assert_eq!(
            (approved.status.as_str(), pipeline(&rig, &row).await),
            ("approved", json!("test/open@1"))
        );
        engine.halt();
    }
}

#[tokio::test]
async fn a_hidden_version_a_cell_says_already_is_no_reason_to_refuse_what_is_asked_beside_it() {
    let rig = Rig::new().await;
    yard(&rig).await;
    let row = trigger(&rig, "test/recipe@1").await;
    let engine = attached(&rig).await;
    let Came::Asked(ask) = asking(&rig, &row, "test/recipe@1, test/open@1").await.unwrap() else {
        panic!("kept")
    };
    let approved = asks(&rig).decide(&rig.ada, &ask.id, true, "").await.unwrap();
    assert_eq!(approved.status, "approved");
    assert_eq!(pipeline(&rig, &row).await, json!("test/recipe@1, test/open@1"));
    engine.halt();
}

#[tokio::test]
async fn a_hidden_version_handed_to_what_the_row_begins_already_is_not_asked_for() {
    let rig = Rig::new().await;
    yard(&rig).await;
    let row = trigger(&rig, "test/crew").await;
    let engine = attached(&rig).await;
    // Only what is handed is asked for: what the row begins is read beside it.
    let handing = async |crews: &str| {
        let fields = json!({ "with": [format!("crews={crews}")] }).as_object().cloned().unwrap();
        asks(&rig).ask(&helper(&rig), &row, fields, "it is due", None, json!({})).await
    };
    let hidden = handing("test/recipe@1").await.unwrap_err();
    let nobodys = handing("test/recipe@9").await.unwrap_err();
    assert_eq!((hidden.kind, &hidden.message), (nobodys.kind, &nobodys.message.replace("@9", "@1")));
    assert!(hidden.message.contains("names `test/recipe@1`, which is no blueprint here"), "{hidden}");
    assert!(matches!(handing("test/open@1").await.unwrap(), Came::Asked(_)));
    engine.halt();
}

#[tokio::test]
async fn an_ask_kept_from_before_is_not_approved_where_its_asker_has_no_such_blueprint_and_can_be_declined() {
    let rig = Rig::new().await;
    yard(&rig).await;
    // Kept as a program from before kept one, which asked nobody.
    let mut kept: Vec<(String, Ask)> = Vec::new();
    for name in ["test/recipe@1", "test/recipe@9", "test/open@1"] {
        let row = trigger(&rig, "test/open").await;
        let ask = asked(&rig, &helper(&rig), &row, json!({ "pipeline": name }), json!({})).await;
        kept.push((row, ask));
    }
    let engine = attached(&rig).await;
    let mut said = Vec::new();
    for (row, ask) in &kept[..2] {
        let refused = asks(&rig).decide(&rig.ada, &ask.id, true, "").await.unwrap_err();
        assert_eq!(refused.kind, ErrorKind::Conflict, "{refused}");
        assert!(!refused.message.contains("test/recipe"), "{refused}");
        said.push(refused.message);
        assert_eq!(asks(&rig).one(&ask.id).await.unwrap().status, "waiting");
        assert_eq!(pipeline(&rig, row).await, json!("test/open"), "nothing was written");
    }
    assert_eq!(said[0], said[1], "a version hidden from the asker and one nobody has");
    assert!(said[0].starts_with("helper has no such blueprint"), "{}", said[0]);
    for (_, ask) in &kept[..2] {
        assert_eq!(asks(&rig).decide(&rig.ada, &ask.id, false, "").await.unwrap().status, "declined");
    }
    let (row, ask) = &kept[2];
    assert_eq!(asks(&rig).decide(&rig.ada, &ask.id, true, "").await.unwrap().status, "approved");
    assert_eq!(pipeline(&rig, row).await, json!("test/open@1"));
    engine.halt();
}
