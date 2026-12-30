//! What a step of a blueprint somebody loaded names to begin (decision 0012, card 1892): it finds what the project it
//! runs in finds, whoever it runs as, and a version kept for another project is one nobody has, in the same words. A
//! step of what ships names what a row says, which was asked of whoever wrote it.

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

use behaviour::{ActionSpec, Setting, Shipped, ValueType, View};
use kernel::{Opens, Principal};
use runner::{ActionError, Apply, ProcessFilter, Registry, RunInfo, RunStatus};
use serde_json::{Value, json};

use crate::behaved::{add, gave, meta, over, setting, staged};
use crate::{Rig, Shared, action};

/// What the suite's texts called `own/…` are to the keeper: each was loaded by somebody. The first is kept for the
/// project `shop`, the second for the `yard`, and the others for the factory.
const SHOPS: &str = "own/shops";
const YARDS: &str = "own/yards";

/// Those that are the shop's from the moment a test says so. Each is named by one test alone, since the tests run
/// beside each other.
static MOVED: Mutex<BTreeSet<&str>> = Mutex::new(BTreeSet::new());

/// Whether `name` is one somebody loaded.
pub fn loaded(name: &str) -> bool {
    name.starts_with("own/")
}

/// Whether `name` is not there for `who`.
pub fn hidden(name: &str, who: &Principal) -> bool {
    let shops = name == SHOPS || MOVED.lock().unwrap().contains(name);
    (shops && !who.opens("shop")) || (name == YARDS && !who.opens("yard"))
}

/// What `instance.start` does, which is the gateway's: something applied by name for the instance the step is of, and
/// waited for. It says so once it is there.
pub fn stand_ins(registry: &mut Registry, shared: &Arc<Shared>) {
    let spec = ActionSpec::new("test.begins", "Apply a blueprint by name, and wait for its steps.")
        .required("blueprint", ValueType::String, "its name")
        .arg("params", ValueType::Object, "its params")
        .idempotent();
    action(registry, spec, shared, |cx, args, _| async move {
        let request = Apply {
            params: args.get("params").and_then(Value::as_object).cloned().unwrap_or_default(),
            project: cx.project().map(str::to_string),
            ..Apply::new(args["blueprint"].as_str().unwrap(), cx.principal().clone())
        };
        let applied = cx.engine().apply_within(request, cx.process()).await?;
        cx.emit("test.began", json!({ "instance": applied.instance })).await?;
        if let Some(run) = &applied.run {
            tokio::select! {
                finished = cx.engine().wait_run(run) => finished?,
                () = cx.cancel().cancelled() => return Err(ActionError::cancelled()),
            };
        }
        Ok(json!({ "instance": applied.instance }))
    });
}

/// The ways a step begins another, as [`names`] is told them.
const WAYS: [&str; 3] = ["call", "start", "test.begins"];

/// Begins what `about` names, by the way it says, and ends with how that went.
fn names(view: &View) -> Value {
    if over(view, "begun") {
        let why = view.done("begun").and_then(|done| done.why.clone());
        return json!({ "end": "done", "said": { "why": why } });
    }
    let about = &view.about;
    if about["first"] != json!("") && !over(view, "first") {
        return json!({ "do": [{ "key": "first", "do": "test.durable", "with": { "name": about["first"] } }] });
    }
    let step = match about["how"].as_str().unwrap_or_default() {
        "test.begins" => json!({ "key": "begun", "do": "test.begins",
            "with": { "blueprint": about["named"], "params": about["with"] } }),
        "loop" => json!({ "key": "begun", "do": "test.begins",
            "each": [{ "blueprint": "test/instant" }, { "blueprint": about["named"] }], "with": {} }),
        how => json!({ "key": "begun", "do": how,
            "with": { "blueprint": about["named"], "as": "kid", "with": about["with"] } }),
    };
    json!({ "do": [step] })
}

/// Marks that it ran, and where it is told a gate waits there.
fn runs(view: &View) -> Value {
    let mark = json!({ "key": "mark", "do": "test.mark", "with": { "key": "ran" } });
    let gate = view.about.get("gate").cloned().unwrap_or(json!(""));
    let mut stages = vec![vec![mark]];
    if gate != json!("") {
        stages.push(vec![json!({ "key": "wait", "do": "test.durable", "with": { "name": gate } })]);
    }
    staged(view, &stages, json!({ "end": "done", "said": { "ran": true } }))
}

/// Calls `own/names`, which calls what it is handed.
fn through(view: &View) -> Value {
    match gave(view, "second") {
        Some(out) => json!({ "end": "done", "said": { "why": out["why"] } }),
        None => {
            let with = json!({ "blueprint": "own/names", "as": "second", "with": view.about });
            json!({ "do": [{ "key": "second", "do": "call", "with": with, "must": true }] })
        }
    }
}

pub fn behaviours(shipped: &mut Shipped) {
    let takes = || -> Vec<Setting> {
        vec![
            setting("how", "text", json!("call")),
            setting("named", "text", json!("")),
            setting("with", "table", json!({})),
            setting("first", "text", json!("")),
        ]
    };
    // The same text, loaded by somebody and as one that ships.
    for name in ["own/names", "test/names-row"] {
        let mut it = meta(name, &["test.begins", "test.durable"], &["done"]);
        it.takes = takes();
        add(shipped, it, names);
    }
    // One that ships and is handed rows whole, whose `does` names what each begins.
    let mut rows = meta("test/rows", &["test.mark"], &["done"]);
    rows.takes = vec![Setting { offers_in: vec!["does".into()], ..setting("rows", "any", json!([])) }];
    add(shipped, rows, |view| match gave(view, "laid") {
        Some(_) => json!({ "end": "done" }),
        None => json!({ "do": [{ "key": "laid", "do": "test.mark", "with": { "key": "laid" } }] }),
    });
    let mut twice = meta("own/through", &[], &["done"]);
    twice.takes = takes();
    add(shipped, twice, through);
    for name in [SHOPS, YARDS, "own/factorys", "own/moved-called", "own/moved-applied"] {
        let mut it = meta(name, &["test.mark", "test.durable"], &["done"]);
        it.takes = vec![setting("gate", "text", json!(""))];
        add(shipped, it, runs);
    }
}

/// Somebody who opens `projects` and no other.
fn opening(name: &str, projects: &[&str]) -> Principal {
    let projects: BTreeSet<String> = projects.iter().map(|project| project.to_string()).collect();
    let opens = Opens::Only { projects, workspaces: BTreeSet::new() };
    Principal { id: name.into(), name: name.into(), opens, ..crate::user() }
}

/// Those a text of the yard's may run as: somebody who opens the yard alone, somebody who opens both projects,
/// whoever opens every one, the factory, and the yard's conductor.
fn everybody() -> Vec<Principal> {
    let conductor = Principal { scopes: vec!["*".into()], ..Principal::conductor(Some("yard")) };
    vec![
        opening("grace", &["yard"]),
        opening("nell", &["shop", "yard"]),
        crate::user(),
        Principal::system(),
        conductor,
    ]
}

/// Has `text` run in the yard as `who`, told to begin `named` by `how`, handing it `with`.
async fn stepped(rig: &Rig, text: &str, who: &Principal, how: &str, named: &str, with: Value) -> RunInfo {
    let request = Apply {
        params: kernel::fields(json!({ "how": how, "named": named, "with": with })),
        project: Some("yard".into()),
        key: Some(kernel::id::secret()),
        ..Apply::new(text, who.clone())
    };
    let applied = rig.engine.apply(request).await.unwrap();
    let run = rig.finished(&applied).await;
    assert_eq!(run.status, RunStatus::Ok, "{:?}", run.error);
    run
}

/// Why the step that was to begin something did not.
fn why(run: &RunInfo) -> String {
    run.outputs["why"].as_str().unwrap_or_default().to_string()
}

/// How many instances of `name` there are, ended ones too.
async fn begun(rig: &Rig, name: &str) -> usize {
    let every = ProcessFilter { limit: 1000, ..Default::default() };
    let there = rig.engine.processes(every).await.unwrap();
    there.iter().filter(|one| kernel::text::unversioned(&one.behaviour) == name).count()
}

#[tokio::test]
async fn a_step_of_a_loaded_blueprint_names_another_projects_version_as_one_nobody_has_whoever_it_runs_as() {
    let rig = Rig::new().await;
    for who in everybody() {
        for how in WAYS {
            let hidden = why(&stepped(&rig, "own/names", &who, how, "own/shops@1", json!({})).await);
            let nobodys = why(&stepped(&rig, "own/names", &who, how, "own/shops@9", json!({})).await);
            assert!(hidden.contains("there is no blueprint called `own/shops@1`"), "{how}: {hidden}");
            assert_eq!(hidden.replace("own/shops@1", "own/shops@9"), nobodys, "{how} as {}", who.id);
            // A param it does not take tells nothing of it either.
            let wrong = json!({ "volume": 11 });
            assert_eq!(why(&stepped(&rig, "own/names", &who, how, "own/shops@1", wrong).await), hidden);
        }
    }
    assert_eq!((begun(&rig, "own/shops").await, rig.shared.count("ran")), (0, 0), "nothing of it was begun");
    // Nor does anything written down of the runs say more of the one than of the other.
    for event in rig.events("*").await {
        let said = event.data.to_string();
        assert!(!said.contains("does not take") && !said.contains("volume` "), "{} {said}", event.topic);
    }
}

#[tokio::test]
async fn the_same_step_once_an_item_and_through_a_second_blueprint_finds_no_more() {
    let rig = Rig::new().await;
    let who = crate::user();
    let looped = why(&stepped(&rig, "own/names", &who, "loop", "own/shops@1", json!({})).await);
    assert!(looped.contains("there is no blueprint called `own/shops@1`"), "{looped}");
    for how in WAYS {
        let twice = why(&stepped(&rig, "own/through", &who, how, "own/shops@1", json!({})).await);
        assert!(twice.contains("there is no blueprint called `own/shops@1`"), "{how}: {twice}");
    }
    assert_eq!(begun(&rig, "own/shops").await, 0);
}

#[tokio::test]
async fn a_loaded_blueprint_still_begins_its_own_projects_version_the_factorys_and_one_that_ships() {
    let rig = Rig::new().await;
    for who in everybody() {
        for how in WAYS {
            for named in ["own/yards@1", "own/factorys@1", "own/factorys", "test/instant@1", "test/instant"] {
                let run = stepped(&rig, "own/names", &who, how, named, json!({})).await;
                assert_eq!(why(&run), "", "{named} by {how} as {}", who.id);
            }
        }
    }
}

#[tokio::test]
async fn a_loaded_blueprint_of_no_project_finds_what_the_factory_has() {
    let rig = Rig::new().await;
    for (named, found) in [("own/shops@1", false), ("own/yards@1", false), ("own/factorys@1", true)] {
        let request = Apply {
            params: kernel::fields(json!({ "how": "call", "named": named, "with": {} })),
            key: Some(named.into()),
            ..Apply::new("own/names", crate::user())
        };
        let run = rig.finished(&rig.engine.apply(request).await.unwrap()).await;
        assert_eq!(why(&run).is_empty(), found, "{named}: {}", why(&run));
    }
}

#[tokio::test]
async fn a_step_of_what_ships_begins_the_version_a_row_names_whoever_it_runs_as() {
    let rig = Rig::new().await;
    for who in everybody() {
        for how in WAYS {
            let run = stepped(&rig, "test/names-row", &who, how, "own/shops@1", json!({})).await;
            assert_eq!(why(&run), "", "{how} as {}", who.id);
        }
    }
}

#[tokio::test]
async fn a_hidden_version_a_loaded_step_hands_to_one_that_ships_is_refused_before_anything_is_begun() {
    let rig = Rig::new().await;
    for who in everybody() {
        for how in WAYS {
            let handed = async |name: &str| {
                let with = json!({ "begins": ["test/instant@1", name] });
                why(&stepped(&rig, "own/names", &who, how, "test/brings", with).await)
            };
            let (hidden, nobodys) = (handed("own/shops@1").await, handed("own/shops@9").await);
            let says = "`begins` of `test/brings` names `own/shops@1`, which is no blueprint here";
            assert!(hidden.contains(says), "{how} as {}: {hidden}", who.id);
            assert_eq!(hidden.replace("own/shops@1", "own/shops@9"), nobodys);
        }
    }
    assert_eq!((begun(&rig, "test/brings").await, rig.shared.count("brought")), (0, 0));
    // Its own project's, the factory's and what ships are handed on, and what ships hands on what a row says.
    let own = json!({ "begins": ["own/yards@1", "own/factorys@1", "test/instant@1", "usual"] });
    assert_eq!(why(&stepped(&rig, "own/names", &crate::user(), "call", "test/brings", own).await), "");
    let rows = json!({ "begins": ["own/shops@1"] });
    let grace = opening("grace", &["yard"]);
    assert_eq!(why(&stepped(&rig, "test/names-row", &grace, "call", "test/brings", rows).await), "");
}

#[tokio::test]
async fn a_version_named_in_a_row_handed_whole_and_in_what_the_row_hands_on_is_asked_too() {
    let rig = Rig::new().await;
    let grace = opening("grace", &["yard"]);
    // By a cell of a row, of one row alone, and in what a row hands to what it names, as a mapping or as lines.
    let said = |name: &str| {
        let lines = json!([format!("begins = test/instant@1, {name}"), "about=her"]);
        [
            (json!([{ "does": "test/instant" }, { "title": "Two", "does": name }]), "`does`"),
            (json!({ "does": name }), "`does`"),
            (json!([{ "does": "test/brings", "with": { "begins": [name] } }]), "`begins` of `test/brings`"),
            (json!([{ "does": "test/brings", "with": lines }]), "`begins` of `test/brings`"),
            (
                json!([{ "does": "test/rows@1", "with": { "rows": [{ "does": "test/brings", "with": lines }] } }]),
                "`begins` of `test/brings`",
            ),
        ]
    };
    let row = |rows: Value, key: &str, who: &Principal| Apply {
        params: kernel::fields(json!({ "rows": rows })),
        project: Some("yard".into()),
        key: Some(key.into()),
        ..Apply::new("test/rows", who.clone())
    };
    for ((hidden, setting), (nobodys, _)) in said("own/shops@1").into_iter().zip(said("own/shops@9")) {
        let mut refusals = Vec::new();
        for rows in [&hidden, &nobodys] {
            // Somebody who hands it over themselves, and a step of a loaded text, whoever it runs as.
            let by_hand = rig.engine.apply(row(rows.clone(), "hand", &grace)).await.unwrap_err().message;
            let with = json!({ "rows": rows });
            let ada = crate::user();
            let by_step = why(&stepped(&rig, "own/names", &ada, "call", "test/rows", with).await);
            assert!(by_step.contains(&by_hand), "{by_step}: {by_hand}");
            refusals.push(by_hand);
        }
        assert!(refusals[0].contains(setting) || setting == "`does`", "{refusals:?}");
        assert_eq!(refusals[0].replace("own/shops@1", "own/shops@9"), refusals[1]);
    }
    assert_eq!((begun(&rig, "test/rows").await, rig.shared.count("laid")), (0, 0));

    // What a row says already goes on as somebody else changes the rest, and one that is new there is refused.
    let had = json!([{ "does": "own/shops@1" }]);
    rig.engine.apply(row(had, "team", &crate::user())).await.unwrap();
    let more = json!([{ "does": "own/shops@1" }, { "does": "test/instant" }]);
    rig.engine.apply(row(more, "team", &grace)).await.unwrap();
    let new = json!([{ "does": "own/shops@1", "with": { "gate": "" } }, { "does": "own/shops@9" }]);
    assert!(rig.engine.apply(row(new, "team", &grace)).await.is_err());
}

/// Why `test/brings` of `project` may not be handed `named` by an event `asker` said, by the run `said` of an instance
/// where a step said it; nothing where it may (`Engine::may_hand_said`).
async fn heard(
    rig: &Rig,
    project: &str,
    asker: Option<&Principal>,
    said: Option<(&str, &str)>,
    named: &str,
) -> String {
    let source = rig.engine.source_named("test/brings", Some(project)).await.unwrap();
    let handed = kernel::fields(json!({ "begins": ["test/instant", named] }));
    let step = said.map(|(instance, run)| (instance, Some(run)));
    let asked = rig.engine.may_hand_said((&source, Some(project)), &handed, asker, step).await;
    asked.err().map(|why| why.message).unwrap_or_default()
}

/// What the refusal of `named` in an event says first.
fn refusal(named: &str) -> String {
    format!("`begins` of `test/brings` names `{named}`, which is no blueprint here")
}

#[tokio::test]
async fn what_an_event_hands_over_is_asked_of_whoever_said_it_and_one_who_is_gone_opens_nothing() {
    let rig = Rig::new().await;
    let grace = opening("grace", &["yard"]);
    for named in ["own/shops@1", "own/shops@9"] {
        let why = heard(&rig, "yard", Some(&grace), None, named).await;
        assert!(why.starts_with(&refusal(named)), "{why}");
    }
    for named in ["own/yards@1", "own/factorys@1", "test/instant@1", "own/yards", "own/later"] {
        assert_eq!(heard(&rig, "yard", Some(&grace), None, named).await, "", "{named}");
    }
    // Whoever opens every project hands over what they would begin themselves.
    assert_eq!(heard(&rig, "yard", Some(&crate::user()), None, "own/shops@1").await, "");
    // Nobody is there any more to have asked: what everybody has goes on, and nothing of a project does.
    for (named, there) in [("own/shops@1", false), ("own/yards@1", false), ("own/factorys@1", true)] {
        assert_eq!(heard(&rig, "yard", None, None, named).await.is_empty(), there, "{named}");
    }
}

#[tokio::test]
async fn what_a_step_of_a_loaded_blueprint_says_in_an_event_is_asked_as_that_step_is_whoever_it_runs_as() {
    let rig = Rig::new().await;
    let ada = crate::user();
    let run = stepped(&rig, "own/names", &ada, "call", "test/instant", json!({})).await;
    let said = Some((run.instance.as_str(), run.id.as_str()));
    // The shop's by its number, by its name alone, and one nobody has, handed to what the shop runs.
    for named in ["own/shops@1", "own/shops", "own/nobodys"] {
        let why = heard(&rig, "shop", Some(&ada), said, named).await;
        assert!(why.starts_with(&refusal(named)), "{named}: {why}");
    }
    // What everybody has goes on there, and so does what its own project has.
    for named in ["own/factorys", "own/factorys@1", "test/instant", "own/yards@1"] {
        assert_eq!(heard(&rig, "shop", Some(&ada), said, named).await, "", "{named}");
    }
    // In its own project a name alone goes on, there or not yet, and another's number does not.
    for (named, may) in [("own/yards@1", true), ("own/later", true), ("own/shops@1", false)] {
        assert_eq!(heard(&rig, "yard", Some(&ada), said, named).await.is_empty(), may, "{named}");
    }
    // Run as somebody who opens neither, it finds nothing of its own project's either.
    let nobody = opening("nobody", &[]);
    assert!(!heard(&rig, "yard", Some(&nobody), said, "own/yards@1").await.is_empty());
    // One whose instance is not known here opens nothing, whoever said it.
    for (named, there) in [("own/shops@1", false), ("own/yards@1", false), ("own/factorys@1", true)] {
        let gone = Some(("in_nowhere", "run_nowhere"));
        assert_eq!(heard(&rig, "yard", Some(&ada), gone, named).await.is_empty(), there, "{named}");
    }
}

#[tokio::test]
async fn an_event_is_asked_by_the_text_the_run_that_said_it_was_of_and_not_the_one_put_in_its_place() {
    let rig = Rig::new().await;
    let ada = crate::user();
    let request = |text: &str| Apply {
        params: kernel::fields(json!({ "how": "call", "named": "test/instant" })),
        project: Some("yard".into()),
        key: Some("one".into()),
        force: true,
        ..Apply::new(text, ada.clone())
    };
    let mut runs = Vec::new();
    for text in ["own/names", "test/names-row"] {
        let applied = rig.engine.apply(request(text)).await.unwrap();
        runs.push(rig.finished(&applied).await);
    }
    // What a step of what ships says is asked of whoever it runs as.
    for (run, may) in runs.iter().zip([false, true]) {
        let said = Some((run.instance.as_str(), run.id.as_str()));
        assert_eq!(heard(&rig, "yard", Some(&ada), said, "own/shops@1").await.is_empty(), may);
    }
}

#[tokio::test]
async fn what_a_loaded_step_began_goes_on_as_whoever_it_runs_as_stops_opening_the_project() {
    let rig = Rig::new().await;
    let opens = Arc::new(Mutex::new(Opens::project("yard")));
    let now = opens.clone();
    rig.journal.opened_with(journal::Opened {
        actor: Arc::new(move |_| now.lock().unwrap().clone()),
        process: Arc::new(|_| None),
    });
    let grace = opening("grace", &["yard"]);
    let request = |key: &str, first: &str| Apply {
        params: kernel::fields(
            json!({ "how": "call", "named": "own/yards@1", "with": { "gate": "held" }, "first": first }),
        ),
        project: Some("yard".into()),
        key: Some(key.into()),
        ..Apply::new("own/names", grace.clone())
    };
    let had = rig.engine.apply(request("had", "")).await.unwrap();
    rig.reached("held").await;
    // One that has yet to name it.
    let after = rig.engine.apply(request("after", "first")).await.unwrap();
    rig.reached("first").await;
    *opens.lock().unwrap() = Opens::nothing();
    rig.open("first");
    let refused = why(&rig.finished(&after).await);
    assert!(!refused.is_empty() && !refused.contains("own/yards"), "{refused}");
    rig.open("held");
    assert_eq!(why(&rig.finished(&had).await), "", "what was begun came to its end");
    assert_eq!(begun(&rig, "own/yards").await, 1);
}

#[tokio::test]
async fn a_version_begun_before_is_taken_up_as_the_conductor_starts_and_is_not_asked_again() {
    for (how, named) in [("call", "own/moved-called"), ("test.begins", "own/moved-applied")] {
        let mut rig = Rig::new().await;
        let request = |key: &str| Apply {
            params: kernel::fields(
                json!({ "how": how, "named": format!("{named}@1"), "with": { "gate": "held" } }),
            ),
            project: Some("yard".into()),
            key: Some(key.into()),
            ..Apply::new("own/names", crate::user())
        };
        let applied = rig.engine.apply(request("had")).await.unwrap();
        rig.reached("held").await;
        if how == "test.begins" {
            rig.event("test.began", |_| true).await;
        }
        // Begun by a program from before, which asked nothing: the yard does not find it from now on.
        MOVED.lock().unwrap().insert(named);
        let mark = rig.mark();
        rig.restart().await;
        // Its action is done again, and finds what it began.
        if how == "test.begins" {
            rig.event("test.began", |event| event.seq > mark).await;
        }
        rig.open("held");
        let run = rig.finished(&applied).await;
        assert_eq!((run.status, why(&run)), (RunStatus::Ok, String::new()), "{how}: {:?}", run.error);
        assert_eq!((begun(&rig, named).await, rig.shared.count("ran")), (1, 1), "{how}: begun once");
        // Named anew it is not there.
        let after = rig.engine.apply(request("after")).await.unwrap();
        let refused = why(&rig.finished(&after).await);
        assert!(refused.contains(&format!("there is no blueprint called `{named}@1`")), "{how}: {refused}");
    }
}

#[tokio::test]
async fn what_is_listed_as_refused_is_what_a_loaded_step_is_refused() {
    let rig = Rig::new().await;
    let listed = |named: &str, with: &Value| {
        rig.engine.refused_to(Some("yard"), (named, Some("yard")), &kernel::fields(with.clone()))
    };
    let brings = |name: &str| json!({ "begins": ["test/instant@1", name] });
    let rows = |name: &str| json!({ "rows": [{ "does": "test/brings", "with": { "begins": [name] } }] });
    for (named, with, says) in [
        ("own/shops@1", json!({}), Some(None)),
        ("test/brings", brings("own/shops@1"), Some(Some("begins"))),
        ("test/rows", rows("own/shops@1"), Some(Some("begins"))),
        ("own/yards@1", json!({}), None),
        ("own/factorys@1", json!({}), None),
        ("test/instant", json!({}), None),
        // In its own project a name alone goes on.
        ("own/shops", json!({}), None),
        ("test/brings", brings("own/yards@1"), None),
        ("test/brings", brings("own/shops"), None),
    ] {
        let refused = listed(named, &with);
        assert_eq!(refused.first().map(|one| one.setting.as_deref()), says, "{named} {with}");
        assert!(refused.iter().all(|one| one.version == "own/shops@1"), "{refused:?}");
        for how in WAYS {
            let why = why(&stepped(&rig, "own/names", &crate::user(), how, named, with.clone()).await);
            assert_eq!(why.is_empty(), says.is_none(), "{named} by {how}: {why}");
        }
    }
    // What nobody has is refused too, and is no other project's.
    assert_eq!(listed("own/shops@9", &json!({})), []);
    // In another project a name alone finds what that one has, and what everybody has goes on there.
    let there = |named: &str| rig.engine.refused_to(Some("yard"), (named, Some("shop")), &Default::default());
    let shops = there("own/shops");
    assert_eq!((shops[0].named.as_str(), shops[0].version.as_str()), ("own/shops", "own/shops@1"));
    assert_eq!((there("own/factorys"), there("test/instant")), (vec![], vec![]));
    // A text of no project finds what the factory has.
    assert_eq!(rig.engine.refused_to(None, ("own/yards@1", None), &Default::default()).len(), 1);
}
