//! A version somebody names to begin is asked for them (decision 0012, card 1865): one kept for a project they do not
//! open is one nobody has, in the same words; what was found already, what is applied again as it is and what a
//! blueprint calls go on.

use std::collections::BTreeSet;
use std::sync::Arc;

use behaviour::{Behaviour, Behaviours, Hears, Setting, Shipped};
use kernel::{Opens, Principal};
use runner::{Apply, ProcessFilter, RunStatus};
use serde_json::{Value, json};

use crate::Rig;
use crate::behaved::{add, gave, meta, setting, source};

/// The one of the suite's behaviours that is kept for the project `shop` alone.
const HIDDEN: &str = "test/one";

/// The suite's behaviours, as a keeper that has one loaded for a project.
pub struct Kept<T>(pub T);

impl<T: Behaviours> Behaviours for Kept<T> {
    fn find(&self, name: &str, version: Option<&str>) -> Result<Arc<dyn Behaviour>, String> {
        self.0.find(name, version)
    }

    fn loaded(&self, name: &str, version: &str) -> bool {
        self.0.loaded(name, version) || crate::ownstep::loaded(name)
    }

    fn ships(&self, name: &str, version: &str) -> bool {
        self.0.ships(name, version) && !crate::ownstep::loaded(name)
    }

    fn hidden_from(&self, name: &str, version: &str, who: &Principal) -> bool {
        let hidden = (name == HIDDEN && !who.opens("shop")) || crate::ownstep::hidden(name, who);
        hidden && self.0.find(name, Some(version)).is_ok()
    }
}

/// One that stands and names, in a setting that says so, blueprints that
/// are begun; and one that calls it with a version hidden from some.
pub fn behaviours(shipped: &mut Shipped) {
    let mut brings = meta("test/brings", &["test.mark"], &["done"]);
    let names = Setting { offers: Some(behaviour::BLUEPRINTS.into()), ..setting("begins", "any", json!([])) };
    brings.takes = vec![names, setting("count", "int", json!(1)), setting("about", "text", json!(""))];
    brings.hears = vec![Hears { on: "never.said".into(), ..Hears::default() }];
    add(shipped, brings, |view| match gave(view, "brought") {
        Some(_) => json!({ "end": "done" }),
        None => json!({ "do": [{ "key": "brought", "do": "test.mark", "with": { "key": "brought" } }] }),
    });
    add(shipped, meta("test/hands", &[], &["done"]), |view| match gave(view, "started") {
        Some(_) => json!({ "end": "done" }),
        None => {
            let with =
                json!({ "blueprint": "test/brings", "as": "kid", "with": { "begins": ["test/one@1"] } });
            json!({ "do": [{ "key": "started", "do": "start", "with": with, "must": true }] })
        }
    });
}

/// Somebody who opens `projects` and no other.
fn opening(name: &str, projects: &[&str]) -> Principal {
    let projects: BTreeSet<String> = projects.iter().map(|project| project.to_string()).collect();
    let opens = Opens::Only { projects, workspaces: BTreeSet::new() };
    Principal { id: name.into(), name: name.into(), opens, ..crate::user() }
}

/// `named` as `who` asks for it in the yard.
fn asked(named: &str, who: &Principal) -> Apply {
    Apply { project: Some("yard".into()), ..Apply::new(named, who.clone()) }
}

#[tokio::test]
async fn a_version_kept_for_a_project_somebody_does_not_open_is_begun_by_its_name_as_one_nobody_has() {
    let rig = Rig::new().await;
    let (grace, nell) = (opening("grace", &["yard"]), opening("nell", &["shop", "yard"]));
    let refused = async |named: &str| rig.engine.apply(asked(named, &grace)).await.unwrap_err();
    let hidden = refused("test/one@1").await;
    let nobodys = refused("test/one@9").await;
    assert_eq!(hidden.kind, nobodys.kind);
    assert_eq!(hidden.message, "there is no blueprint called `test/one@1`");
    assert_eq!(nobodys.message, "there is no blueprint called `test/one@9`");
    // Before anything else is said of it: a param it does not take tells nothing.
    let mut wrong = asked("test/one@1", &grace);
    wrong.params = kernel::fields(json!({ "volume": 11 }));
    assert_eq!(rig.engine.apply(wrong).await.unwrap_err().message, hidden.message);
    assert!(rig.engine.hides("test/one@1", &grace) && rig.engine.hides("behaviour:test/one@1", &grace));
    assert!(!rig.engine.hides("test/one@9", &grace), "one nobody has is hidden from nobody");
    assert!(rig.engine.source_named_by("test/one@1", None, &grace).await.is_none());

    // Whoever opens the shop begins it, and so does she one that is kept from nobody.
    for (named, who) in [("test/one@1", &nell), ("test/instant@1", &grace)] {
        let applied = rig.engine.apply(asked(named, who)).await.unwrap();
        let run = rig.engine.wait_run(applied.run.as_ref().unwrap()).await.unwrap();
        assert_eq!(run.status, RunStatus::Ok, "{named}: {:?}", run.error);
    }
}

#[tokio::test]
async fn what_names_a_hidden_version_already_goes_on_whoever_has_it_begun() {
    let rig = Rig::new().await;
    let grace = opening("grace", &["yard"]);
    // As a row that was written names it: its source is found by the factory, and given.
    let held = rig.engine.source_written("test/one@1", Some("yard")).await;
    assert_eq!(held, Some(source("test/one")));
    assert_eq!(
        rig.engine.source_written("test/one", Some("yard")).await,
        None,
        "a name alone is found later"
    );
    let applied = rig.engine.apply(Apply { source: held, ..asked("test/one@1", &grace) }).await.unwrap();
    let run = rig.engine.wait_run(applied.run.as_ref().unwrap()).await.unwrap();
    assert_eq!(run.status, RunStatus::Ok, "{:?}", run.error);
    // The factory's own programs name what a row or a setting says.
    let conductor = asked("test/one@1", &Principal::conductor(Some("yard")));
    let applied = rig.engine.apply(Apply { key: Some("checks".into()), ..conductor }).await.unwrap();
    assert!(applied.created && applied.run.is_some(), "{applied:?}");
}

/// `test/brings` as `who` asks for it in the yard under the key `team`, handed `params`.
fn bringing(params: Value, who: &Principal) -> Apply {
    let params = kernel::fields(params);
    Apply { params, key: Some("team".into()), ..asked("test/brings", who) }
}

/// How many instances there are, ended ones too.
async fn instances(rig: &Rig) -> usize {
    rig.engine.processes(ProcessFilter { limit: 100, ..Default::default() }).await.unwrap().len()
}

#[tokio::test]
async fn a_version_named_in_a_setting_that_names_blueprints_is_asked_of_whoever_hands_it() {
    let rig = Rig::new().await;
    let (grace, nell) = (opening("grace", &["yard"]), opening("nell", &["shop", "yard"]));
    // As a list, among others, and as one line: the hidden one and one nobody has, in the same words.
    let said =
        |name: &str| [json!([name]), json!(["test/instant@1", name]), json!(format!("test/instant, {name}"))];
    for (hidden, nobodys) in said("test/one@1").into_iter().zip(said("test/one@9")) {
        let refused = async |begins: Value| {
            rig.engine.apply(bringing(json!({ "begins": begins }), &grace)).await.unwrap_err()
        };
        let (hidden, nobodys) = (refused(hidden).await, refused(nobodys).await);
        assert_eq!(hidden.kind, nobodys.kind);
        assert_eq!(hidden.message.replace("test/one@1", "test/one@9"), nobodys.message);
        assert!(
            hidden.message.starts_with("`begins` of `test/brings` names `test/one@1`"),
            "{}",
            hidden.message
        );
    }
    assert_eq!((instances(&rig).await, rig.shared.count("brought")), (0, 0), "nothing was made of any");

    // A setting that names none is a word like any other, and a name alone hides nothing.
    let free = json!({ "about": "test/one@1", "begins": ["test/one", "usual", "test/instant@1"] });
    for (key, params, who) in [("free", free, &grace), ("nells", json!({ "begins": ["test/one@1"] }), &nell)]
    {
        let applied =
            rig.engine.apply(Apply { key: Some(key.into()), ..bringing(params, who) }).await.unwrap();
        assert!(applied.created, "{applied:?}");
    }
    // Whoever opens every project may name one that is loaded later, and so may a conductor, which says a row's.
    for (key, who) in [("adas", crate::user()), ("rows", Principal::conductor(Some("yard")))] {
        let params = json!({ "begins": ["test/one@1", "test/one@9"] });
        rig.engine.apply(Apply { key: Some(key.into()), ..bringing(params, &who) }).await.unwrap();
    }
}

#[tokio::test]
async fn a_hidden_version_an_instance_is_handed_already_goes_on_as_somebody_else_changes_the_rest() {
    let rig = Rig::new().await;
    let grace = opening("grace", &["yard"]);
    let held = rig.engine.apply(bringing(json!({ "begins": ["test/one@1"] }), &crate::user())).await.unwrap();
    rig.engine.wait_run(held.run.as_ref().unwrap()).await.unwrap();

    let again = bringing(json!({ "begins": ["test/one@1"], "count": 3 }), &grace);
    let applied = rig.engine.apply(again).await.unwrap();
    assert!(!applied.created);
    rig.engine.wait_run(applied.run.as_ref().unwrap()).await.unwrap();
    // The same by the instance, and one that is new there is refused as it is by its name.
    let changed = async |params: Value| {
        let params = kernel::fields(params);
        rig.engine.apply_again_by_caller(&held.instance, grace.clone(), (false, false), params).await
    };
    let applied = changed(json!({ "count": 4 })).await.unwrap();
    rig.engine.wait_run(applied.run.as_ref().unwrap()).await.unwrap();
    let hidden = changed(json!({ "begins": ["test/one@1", "behaviour:test/one@1"] })).await.unwrap_err();
    let nobodys = changed(json!({ "begins": ["test/one@1", "test/one@9"] })).await.unwrap_err();
    assert_eq!(hidden.kind, nobodys.kind);
    assert_eq!(hidden.message.replace("behaviour:test/one@1", "test/one@9"), nobodys.message);
    let now = rig.engine.process(&held.instance).await.unwrap();
    assert_eq!((&now.params["begins"], &now.params["count"]), (&json!(["test/one@1"]), &json!(4)));
}

#[tokio::test]
async fn what_a_blueprint_hands_to_another_is_not_asked_of_whoever_applied_it() {
    let rig = Rig::new().await;
    let grace = opening("grace", &["yard"]);
    let applied = rig.engine.apply(asked("test/hands", &grace)).await.unwrap();
    let run = rig.engine.wait_run(applied.run.as_ref().unwrap()).await.unwrap();
    assert_eq!(run.status, RunStatus::Ok, "{:?}", run.error);
    // Nor of what is given its source, which names what was written down.
    let given = Apply {
        source: Some(source("test/brings")),
        key: Some("moved".into()),
        ..bringing(json!({ "begins": ["test/one@1"] }), &grace)
    };
    assert!(rig.engine.apply(given).await.unwrap().created);
}
