//! What a step of a blueprint somebody loaded has begun through an action that applies as whoever the step runs as
//! (card 1892): a row a project is set up with, a new project's, an interview. A version kept for a project the step's
//! own does not open is one nobody has, in the same words, though the owner applied the text; a step of what ships
//! names what a row says, and goes on.

use kernel::Principal;
use runner::{Apply, ProcessFilter, RunStatus};
use serde_json::{Value, json};

use crate::begun::Rig;
use crate::plan::{hearing, naming, plan, plan_taking, tolerated};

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
    did_as(rig, &rig.owner, loaded, action, with).await
}

/// The same, of a text `who` applied.
async fn did_as(
    rig: &Rig,
    who: &Principal,
    loaded: bool,
    action: &'static str,
    with: Value,
) -> (Value, String) {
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
    // Under a key of who applied it, so that each is an instance that runs as them.
    let key = Some(format!("{name}-{}", who.id));
    let apply = Apply { project: Some("yard".into()), force: true, key, ..Apply::new(name, who.clone()) };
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

/// Those a text of the yard's may run as that open the shop too: the owner, Grace, once she is named on it and so opens
/// those two alone, and the factory's conductor.
async fn openers(rig: &Rig) -> Vec<Principal> {
    let people = &rig.studio.identity;
    people.name_member("shop", &rig.grace.actor(), &rig.owner).await.unwrap();
    let both = Principal { opens: people.opens_of_actor(&rig.grace.actor()), ..rig.grace.clone() };
    assert!(both.opens("shop") && both.opens("yard") && !both.opens.every());
    let conductor = Principal { scopes: vec!["*".into()], ..Principal::conductor(None) };
    vec![rig.owner.clone(), both, conductor]
}

/// How many instances there are in the shop, ended ones too.
async fn in_the_shop(rig: &Rig) -> usize {
    let filter = ProcessFilter { project: Some("shop".into()), limit: 100, ..Default::default() };
    rig.engine.processes(filter).await.unwrap().len()
}

/// What an interview hands what runs it.
const INTERVIEWED: [&str; 3] = ["project", "channel", "title"];

#[tokio::test]
async fn a_loaded_text_begins_in_another_project_none_of_its_own_by_its_name_alone_whoever_it_runs_as() {
    let rig = yard().await;
    rig.planned.add_for("shop", plan("recipe", &INTERVIEWED, Vec::new(), json!({})));
    for who in openers(&rig).await {
        let interview = async |blueprint: &str| {
            let with = json!({ "project": "shop", "blueprint": blueprint });
            did_as(&rig, &who, true, "interview.start", with).await.1
        };
        let (hidden, nobodys) = (interview("test/recipe").await, interview("test/nobodys").await);
        assert!(hidden.contains("there is no blueprint called `test/recipe`"), "as {}: {hidden}", who.id);
        assert_eq!(hidden, nobodys.replace("test/nobodys", "test/recipe"), "as {}", who.id);

        // A project that is there and that they open is gone on in.
        let begin = async |blueprint: &str| {
            let with = json!({ "name": "Shop", "set_up": rows(&[blueprint]) });
            did_as(&rig, &who, true, "project.begin", with).await.0
        };
        let (hidden, nobodys) = (begin("test/recipe").await, begin("test/nobodys").await);
        assert_eq!((&hidden["id"], &hidden["set_up"]["a"]), (&json!("shop"), &Value::Null), "{hidden}");
        assert!(
            left(&hidden["set_up"])[0].contains("there is no blueprint called `test/recipe`"),
            "{hidden}"
        );
        assert_eq!(hidden.to_string(), nobodys.to_string().replace("test/nobodys", "test/recipe"));

        // This one sets up the project its step is of and no other, whatever it is told.
        let with = json!({ "project": "shop", "rows": rows(&["test/recipe"]) });
        let (out, why) = did_as(&rig, &who, true, "project.set_up", with).await;
        assert!(!why.is_empty() || out["given"] == json!({}), "{out}");
    }
    assert_eq!(in_the_shop(&rig).await, 0, "something was begun there");
    rig.end().await;
}

/// The yard with one more that ships, whose setting `begins` names blueprints, and an instance of a text of its own
/// that has run: what each test then asks is what an action of its step asks (`Engine::may_begin_for`).
async fn asking() -> (Rig, String) {
    let rig = yard().await;
    rig.planned.add(naming(plan_taking("crew", &[("begins", json!([]))], Vec::new(), json!({})), "begins"));
    did(&rig, true, "project.set_up", json!({ "rows": [] })).await;
    let filter = ProcessFilter { project: Some("yard".into()), limit: 100, ..Default::default() };
    let all = rig.engine.processes(filter).await.unwrap();
    let mine = all.iter().find(|one| one.behaviour.starts_with("test/mine")).unwrap().id.clone();
    (rig, mine)
}

/// Why a step of `mine`, run as the owner, may not have `blueprint` begun for `project` handed `with`; nothing where
/// it may.
async fn refused(rig: &Rig, mine: &str, blueprint: &str, project: &str, with: Value) -> String {
    let asked =
        rig.engine.may_begin_for(mine, (blueprint, Some(project)), &kernel::fields(with), &rig.owner).await;
    asked.err().map(|why| why.message).unwrap_or_default()
}

#[tokio::test]
async fn a_name_alone_handed_to_what_is_begun_in_another_project_is_asked_there_as_the_one_begun_is() {
    let (rig, mine) = asking().await;
    // In a setting, in a cell of a row, and in what a row hands on, as a mapping and as lines.
    let said = |name: &str| {
        let lines = json!([format!("begins={name}")]);
        let handing = json!([{ "name": "a", "blueprint": "test/crew", "with": { "begins": [name] } }]);
        let segment = json!([{ "title": "x", "does": "test/crew", "with": lines }]);
        [
            ("test/crew", json!({ "begins": ["test/open", name] }), "`begins` of `test/crew`"),
            ("std/role", json!({ "activates": ["usual", name] }), "`activates` of `std/role`"),
            ("std/fleet", json!({ "review": name }), "`review` of `std/fleet`"),
            ("std/fleet", json!({ "stages": [{ "title": "x", "does": name }] }), "`stages` of `std/fleet`"),
            (
                "std/fleet",
                json!({ "segments": [{ "title": "x", "does": name }] }),
                "`segments` of `std/fleet`",
            ),
            ("std/fleet", json!({ "segments": segment }), "`begins` of `test/crew`"),
            ("std/project", json!({ "rows": rows(&["test/open", name]) }), "`rows` of `std/project`"),
            ("std/project", json!({ "rows": handing }), "`begins` of `test/crew`"),
        ]
    };
    for ((blueprint, hidden, says), (_, nobodys, _)) in
        said("test/recipe").into_iter().zip(said("test/nobodys"))
    {
        let hidden = refused(&rig, &mine, blueprint, "shop", hidden).await;
        let nobodys = refused(&rig, &mine, blueprint, "shop", nobodys).await;
        let wanted = format!("{says} names `test/recipe`, which is no blueprint here");
        assert!(hidden.contains(&wanted), "{wanted}: {hidden}");
        assert_eq!(hidden, nobodys.replace("test/nobodys", "test/recipe"));
    }
    // `review` is a word where a stage says what it does, and a name where a segment does.
    let review = json!({ "segments": [{ "title": "x", "does": "review" }] });
    assert!(refused(&rig, &mine, "std/fleet", "shop", review).await.contains("names `review`"));
    rig.end().await;
}

#[tokio::test]
async fn a_name_alone_goes_on_in_the_steps_own_project_and_so_does_what_everybody_has_in_another() {
    let (rig, mine) = asking().await;
    // In its own, one that is there, and where it is handed over one that is not yet: it may be loaded later.
    for named in ["test/yards", "test/open", "test/later"] {
        let with = json!({ "begins": [named] });
        assert_eq!(refused(&rig, &mine, "test/crew", "yard", with).await, "", "{named}");
    }
    // In another, what ships and what the factory keeps, and the words that stand where a name would.
    let fleet = json!({
        "review": "std/review", "stages": behaviours::tables::first_stages(), "segments": behaviours::tables::first_segments(),
        "agents": [{ "title": "x", "role": "x", "activates": ["usual"] }],
    });
    for (blueprint, with) in [
        ("test/open", json!({})),
        ("test/crew", json!({ "begins": ["test/open", "std/review"] })),
        ("std/fleet", fleet),
        ("std/fleet", json!({ "stages": [{ "title": "x", "does": "plan" }] })),
        ("std/role", json!({ "activates": ["none"] })),
        ("std/role", json!({ "activates": "usual" })),
    ] {
        assert_eq!(refused(&rig, &mine, blueprint, "shop", with).await, "", "{blueprint}");
    }
    // By the actions themselves: its own by its name in its own, and the factory's in the shop and in a new one.
    rig.planned.add_for("yard", plan("yards", &INTERVIEWED, Vec::new(), json!({})));
    rig.planned.add(plan("open", &INTERVIEWED, Vec::new(), json!({})));
    for (project, blueprint) in [("yard", "test/yards"), ("shop", "test/open")] {
        let with = json!({ "project": project, "blueprint": blueprint });
        let (begun, why) = did(&rig, true, "interview.start", with).await;
        assert_eq!((&begun["started"], why.as_str()), (&json!(true), ""), "{blueprint}: {begun}");
    }
    let with = json!({ "name": "Annex", "set_up": rows(&["test/open"]) });
    let (annex, why) = did(&rig, true, "project.begin", with).await;
    assert!(annex["set_up"]["a"].is_string() && why.is_empty(), "{annex} {why}");
    rig.end().await;
}

#[tokio::test]
async fn a_row_that_needs_another_projects_own_does_not_tell_that_it_runs_there() {
    let rig = yard().await;
    // It stands in the shop, begun by the owner.
    rig.planned.add_for("shop", hearing("recipe", &[], ("stepped", "project.begin.step"), Vec::new()));
    let stands = Apply { project: Some("shop".into()), ..Apply::new("test/recipe", rig.owner.clone()) };
    let stands = rig.engine.apply(stands).await.unwrap();
    rig.engine.wait_run(stands.run.as_ref().unwrap()).await.unwrap();
    assert!(rig.engine.process(&stands.instance).await.unwrap().status.is_live());
    for named in [["test/recipe", "test/nobodys"], ["test/recipe@1", "test/recipe@9"]] {
        let mut said = Vec::new();
        for blueprint in named {
            let needing = json!({ "name": "b", "blueprint": "test/open", "needs": ["a"] });
            let set_up = json!([{ "name": "a", "said": "it", "blueprint": blueprint }, needing]);
            let with = json!({ "name": "Shop", "set_up": set_up });
            let out = did(&rig, true, "project.begin", with).await.0;
            assert!(out["set_up"]["b"].is_null() && left(&out["set_up"]).len() == 2, "{out}");
            said.push(out.to_string().replace(blueprint, "<name>"));
        }
        assert_eq!(said[0], said[1]);
    }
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
