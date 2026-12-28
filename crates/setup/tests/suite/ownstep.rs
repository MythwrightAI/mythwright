//! What a step of a blueprint somebody loaded has begun through an action that applies as whoever the step runs as
//! (card 1892): a row a project is set up with, a new project's, an interview. A version kept for a project the step's
//! own does not open is one nobody has, in the same words, though the owner applied the text; a step of what ships
//! names what a row says, and goes on.

use runner::{Apply, RunStatus};
use serde_json::{Value, json};

use crate::begun::Rig;
use crate::plan::{plan, tolerated};

/// The yard, whose own text the owner applies, and the shop, which keeps `test/recipe`.
async fn yard() -> Rig {
    let rig = crate::begun::rig().await;
    rig.studio.projects.create("Shop", None, &rig.owner).await.unwrap();
    rig.planned.add_for("shop", plan("recipe", &[], Vec::new(), json!({})));
    rig.planned.add_for("yard", plan("yards", &[], Vec::new(), json!({})));
    rig.planned.add(plan("open", &[], Vec::new(), json!({})));
    rig
}

/// What `action` came to, handed `with` by a step of a text the owner applied in the yard: one kept for it, where it
/// is `loaded`, else one that ships.
async fn did(rig: &Rig, loaded: bool, action: &'static str, with: Value) -> (Value, String) {
    let said = json!({ "out": "${ steps.go.out }", "why": "${ steps.go.error ?? '' }" });
    let text = |name: &str| plan(name, &[], vec![tolerated("go", action, with.clone())], said.clone());
    let name = match loaded {
        true => {
            rig.planned.add_for("yard", text("mine"));
            "test/mine"
        }
        false => {
            rig.planned.add(text("ships"));
            "test/ships"
        }
    };
    let apply = Apply { project: Some("yard".into()), force: true, ..Apply::new(name, rig.owner.clone()) };
    let applied = rig.engine.apply(apply).await.unwrap();
    let run = rig.engine.wait_run(applied.run.as_ref().unwrap()).await.unwrap();
    assert_eq!(run.status, RunStatus::Ok, "{:?}", run.error);
    (run.outputs["out"].clone(), run.outputs["why"].as_str().unwrap_or_default().to_string())
}

/// A row for each of `named`, called `a`, `b` and so on.
fn rows(named: &[&str]) -> Value {
    let row = |(at, name): (usize, &&str)| {
        let called = ["a", "b", "c", "d"][at];
        json!({ "name": called, "blueprint": name })
    };
    named.iter().enumerate().map(row).collect()
}

fn left(out: &Value) -> Vec<String> {
    serde_json::from_value(out["left"].clone()).unwrap_or_default()
}

#[tokio::test]
async fn a_loaded_text_sets_a_project_up_with_no_other_projects_version_and_with_all_else_it_asks_for() {
    let rig = yard().await;
    let asked = async |loaded, recipe: &str| {
        let with = json!({ "rows": rows(&[recipe, "test/yards@1", "test/open@1"]) });
        did(&rig, loaded, "project.set_up", with).await
    };
    let (hidden, why) = asked(true, "test/recipe@1").await;
    assert_eq!(why, "");
    assert_eq!(hidden["given"].as_object().unwrap().keys().collect::<Vec<_>>(), ["b", "c"], "{hidden}");
    let (nobodys, _) = asked(true, "test/recipe@9").await;
    assert_eq!(left(&hidden).len(), 1, "{hidden}");
    assert_eq!(left(&hidden)[0], left(&nobodys)[0].replace("@9", "@1"));
    assert!(left(&hidden)[0].contains("there is no blueprint called `test/recipe@1`"), "{hidden}");

    // The same rows, by a step of what ships: whoever wrote them was asked.
    let (ships, _) = asked(false, "test/recipe@1").await;
    assert!(ships["given"]["a"].is_string() && left(&ships).is_empty(), "{ships}");
    rig.end().await;
}

#[tokio::test]
async fn a_loaded_text_begins_a_new_project_with_no_other_projects_version() {
    let rig = yard().await;
    let begin = async |name: &str, recipe: &str| {
        let set_up = json!({ "name": name, "set_up": rows(&[recipe, "test/yards@1"]) });
        did(&rig, true, "project.begin", set_up).await.0
    };
    let (hidden, nobodys) = (begin("Annex", "test/recipe@1").await, begin("Kiosk", "test/recipe@9").await);
    assert_eq!(hidden["id"], "annex", "{hidden}");
    assert!(hidden["set_up"]["a"].is_null() && hidden["set_up"]["b"].is_string(), "{hidden}");
    let nobodys = left(&nobodys["set_up"])[0].replace("@9", "@1").replace("kiosk", "annex");
    assert_eq!(left(&hidden["set_up"]), [nobodys]);
    rig.end().await;
}

#[tokio::test]
async fn a_loaded_text_begins_no_interview_by_another_projects_version() {
    let rig = yard().await;
    let interview = async |loaded, blueprint: &str| {
        let with = json!({ "project": "yard", "blueprint": blueprint });
        did(&rig, loaded, "interview.start", with).await
    };
    let takes = ["project", "channel", "title"];
    rig.planned.add_for("shop", plan("recipe", &takes, Vec::new(), json!({})));
    let (_, hidden) = interview(true, "test/recipe@1").await;
    let (_, nobodys) = interview(true, "test/recipe@9").await;
    assert!(hidden.contains("there is no blueprint called `test/recipe@1`"), "{hidden}");
    assert_eq!(hidden, nobodys.replace("@9", "@1"));
    let (begun, why) = interview(false, "test/recipe@1").await;
    assert_eq!((&begun["started"], why.as_str()), (&json!(true), ""), "{begun}");
    rig.end().await;
}

#[tokio::test]
async fn a_project_is_set_up_by_somebody_with_every_row_but_the_one_that_names_what_they_have_not() {
    let rig = yard().await;
    let set_up = json!({ "set_up": rows(&["test/recipe@1", "test/yards@1"]) });
    let asked = setup::usual::asked(&rig.engine, &set_up).await.unwrap().unwrap();
    let yard = rig.studio.projects.get("yard").await.unwrap();
    let given = setup::usual::give_later(&rig.engine, &yard, &rig.grace, &asked).await.unwrap();
    assert!(given["b"].is_string() && given["a"].is_null(), "{given}");
    assert!(left(&given)[0].contains("there is no blueprint called `test/recipe@1`"), "{given}");
    rig.end().await;
}
