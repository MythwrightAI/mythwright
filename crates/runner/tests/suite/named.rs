//! A version somebody names to begin is asked for them (decision 0012, card 1865): one kept for a project they do not
//! open is one nobody has, in the same words; what was found already, what is applied again as it is and what a
//! blueprint calls go on.

use std::collections::BTreeSet;
use std::sync::Arc;

use behaviour::{Behaviour, Behaviours, Shipped};
use kernel::{Opens, Principal};
use runner::{Apply, RunStatus};
use serde_json::json;

use crate::Rig;
use crate::behaved::source;

/// The one of the suite's behaviours that is kept for the project `shop` alone.
const HIDDEN: &str = "test/one";

/// The suite's behaviours, as a keeper that has one loaded for a project.
pub struct Kept(pub Shipped);

impl Behaviours for Kept {
    fn find(&self, name: &str, version: Option<&str>) -> Result<Arc<dyn Behaviour>, String> {
        self.0.find(name, version)
    }

    fn hidden_from(&self, name: &str, version: &str, who: &Principal) -> bool {
        name == HIDDEN && self.0.find(name, Some(version)).is_ok() && !who.opens("shop")
    }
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
