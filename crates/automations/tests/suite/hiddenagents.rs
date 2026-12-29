//! An automation and a button that name an agent of a project whoever makes or presses it does not open: it is a name
//! nobody has to them, as they save it and again as it acts, and a person who shares its name is the one told
//! (decision 0012, card 1888). Grace opens `yard` and not `shop`.
//!
//! What keeps agents is above this crate, so which project each is of is said here, as that keeper says it
//! (`talk::telling::Hides`), and each is given what it holds.

use std::sync::Arc;

use automations::Automations;
use journal::{EventQuery, Logs};
use kernel::Principal;
use runner::{Apply, Engine, Registry};
use serde_json::{Value, json};
use studio::Collection;
use studio::collections::Spec;
use studio::identity::CredentialKind;
use typed::automations::Automation;

use crate::hiddenrows::{Rig, cells, told};
use crate::plan;

/// Each agent, its project, and whether it has an inbox: one from outside has, and one the factory starts has none.
const AGENTS: [(&str, Option<&str>, bool); 6] = [
    ("walls", Some("shop"), true),
    ("helper", Some("shop"), false),
    ("grace", Some("shop"), true),
    ("fern", Some("yard"), true),
    ("digger", Some("yard"), false),
    ("roamer", None, true),
];

/// The factory with its agents, and `yard`'s channel and its table of notes.
async fn played() -> (Rig, Collection) {
    let rig = Rig::new().await;
    for (name, _, inbox) in AGENTS {
        let mut holds = vec!["records".to_string(), "channels".to_string()];
        holds.extend(inbox.then(|| "inbox".to_string()));
        let identity = &rig.studio.identity;
        identity.issue(CredentialKind::Agent, name, name, Some(holds)).await.unwrap();
        // Each may read the notes, one of `shop` too: what keeps it from Grace is where it is from, and nothing else.
        identity.name_member("yard", &format!("agent:{name}"), &rig.ada).await.unwrap();
    }
    rig.studio.channels.hides_with(Arc::new(|_, name, opens| {
        let project = AGENTS.iter().find(|one| one.0 == name).and_then(|one| one.1);
        Ok(project.is_some_and(|project| !opens.project_opened(project)))
    }));
    rig.studio.channels.create("yard", Some("yard"), "", &rig.grace).await.unwrap();
    let button = |does: Value| json!({ "type": "button", "button": { "label": "Go", "do": does } });
    let mut fields = json!({ "title": { "type": "text" } });
    for (name, ..) in AGENTS.iter().chain(&[("nobody", None, false)]) {
        fields[format!("tell_{name}")] = button(json!({ "do": "tell", "to": [name], "says": "Look" }));
        fields[format!("ask_{name}")] = button(json!({ "do": "ask", "agent": name, "says": "Look" }));
    }
    let notes = rig.table("yard", "notes", fields).await;
    (rig, notes)
}

/// What is wrong with an automation of the notes that does `then`, as `by` saves it.
async fn wrong(rig: &Rig, notes: &Collection, then: Value, by: &Principal) -> Option<String> {
    let then = json!([then]).to_string();
    let fields = cells(json!({ "title": "News", "table": "notes", "when": "added", "then": then }));
    let automation = Automation::read("", &fields, &by.actor()).unwrap();
    let automations = Automations::new(rig.studio.clone());
    automations.wrong(&automation, notes, std::slice::from_ref(by)).await.unwrap()
}

/// Each way of naming `name` in something an automation does.
fn naming(name: &str) -> Vec<Value> {
    let mut all = vec![json!({ "do": "ask", "agent": name, "says": "Look" })];
    for does in ["tell", "ring"] {
        for word in [name.to_string(), format!("@{name}"), format!("agent:{name}")] {
            all.push(json!({ "do": does, "to": [word], "says": "Look" }));
        }
    }
    all
}

#[tokio::test]
async fn an_automation_that_names_an_agent_its_maker_is_not_shown_is_refused_as_one_that_names_nobody() {
    let (rig, notes) = played().await;
    for name in ["walls", "helper"] {
        for (hidden, missing) in naming(name).into_iter().zip(naming("nobody")) {
            let nobody = wrong(&rig, &notes, missing, &rig.grace).await.expect("nobody is called that");
            let said = wrong(&rig, &notes, hidden.clone(), &rig.grace).await;
            assert_eq!(said.map(|why| why.replace(name, "nobody")), Some(nobody), "{hidden}");
        }
    }
    // Those she is shown, and all of them to the owner, are taken as they were.
    for (name, by) in [("fern", &rig.grace), ("roamer", &rig.grace), ("walls", &rig.ada)] {
        for then in naming(name) {
            assert_eq!(wrong(&rig, &notes, then.clone(), by).await, None, "{then}");
        }
    }
    let [ask, tell, ..] = &naming("digger")[..] else { unreachable!() };
    assert_eq!(wrong(&rig, &notes, ask.clone(), &rig.grace).await, None);
    let no_inbox = wrong(&rig, &notes, tell.clone(), &rig.grace).await.unwrap();
    assert!(no_inbox.contains("`agent:digger` has no inbox"), "{no_inbox}");
}

#[tokio::test]
async fn a_button_that_names_an_agent_its_presser_is_not_shown_does_nothing_and_says_there_is_none() {
    let (rig, notes) = played().await;
    let row = rig.row(&notes, json!({ "title": "Sheds" })).await;
    let automations = Automations::new(rig.studio.clone());
    let press = async |field: String, by: &Principal| automations.press(&row, &field, 1, by).await;
    for does in ["tell", "ask"] {
        let missing = press(format!("{does}_nobody"), &rig.grace).await.unwrap_err();
        for name in ["walls", "helper"] {
            let hidden = press(format!("{does}_{name}"), &rig.grace).await.expect_err(name);
            assert_eq!(
                (hidden.kind, hidden.message.replace(name, "nobody")),
                (missing.kind, missing.message.clone())
            );
        }
    }
    let reader = rig.studio.channels.may_read("yard", &rig.grace).await.unwrap();
    let said = async || rig.studio.channels.messages(&reader, "yard", None, 50).await.unwrap().len();
    assert_eq!(said().await, 0, "nothing was said to any of them");
    let asked = press("ask_fern".into(), &rig.grace).await.unwrap();
    assert_eq!((&asked["did"]["asked"], said().await), (&json!("fern"), 1));
    let fern = press("tell_fern".into(), &rig.grace).await.unwrap();
    assert_eq!(fern["did"]["told"], json!(["agent:fern"]));
    // She is called what an agent of `shop` is: she is the one told, and it is told nothing.
    let hers = press("tell_grace".into(), &rig.grace).await.unwrap();
    assert_eq!(hers["did"]["told"], json!([rig.grace.actor()]));
    assert_eq!(told(&rig, &rig.grace).await, ["Look"]);
    let walls = press("tell_walls".into(), &rig.ada).await.unwrap();
    assert_eq!(walls["did"]["told"], json!(["agent:walls"]));
}

#[tokio::test]
async fn an_automation_whose_maker_does_not_open_an_agents_project_acts_as_one_that_names_nobody() {
    let (rig, _) = played().await;
    // As `std/automations` declares it; the model gives it the rest.
    let text = json!({ "type": "text", "required": true });
    let fields = json!({ "title": text, "table": text, "then": text,
        "when": { "type": "choice", "of": ["matches", "added", "changed"] } });
    let mut spec = Spec::read(&fields, &Value::Null, None).unwrap();
    spec.model = Some("automation".into());
    rig.studio.collections.ensure("yard", "automations", spec, None, &rig.ada).await.unwrap();
    let mut all = Vec::new();
    for name in ["walls", "helper", "nobody", "fern"] {
        for then in naming(name) {
            // Kept as it is, with nothing asked of it: as one saved while its maker still opened `shop`.
            let news = json!({ "title": name, "table": "notes", "when": "added", "on": true,
                "then": json!([then]).to_string() });
            let made = rig.studio.records.add("yard", "automations", cells(news), &rig.grace, None).await;
            all.push((made.unwrap().id, name, then));
        }
    }
    rig.studio
        .records
        .add("yard", "notes", cells(json!({ "title": "Sheds" })), &rig.ada, None)
        .await
        .unwrap();

    let mut registry = Registry::new();
    automations::register(&mut registry, &rig.studio);
    let engine = Engine::new(rig.journal.clone(), Logs::new(rig.dir.join("logs")), registry).await.unwrap();
    let planned = Arc::new(plan::Planned::default());
    engine.set_behaviours(planned.clone());
    let doing = json!({ "act": "${params.act}", "project": "yard" });
    let plan = plan::plan("due", &["act"], vec![plan::step("due", "automation.due", doing)], json!({}));
    planned.add(plan.clone());
    let query = EventQuery { topics: "automation.due".into(), limit: 100, ..Default::default() };
    let due = rig.journal.read(query).await.unwrap();
    assert_eq!(due.len(), all.len());
    let mut came = std::collections::BTreeMap::new();
    for one in &due {
        let params = kernel::fields(json!({ "act": one.data["act"] }));
        let applied = engine.apply(Apply { params, ..Apply::new(plan.named(), rig.ada.clone()) }).await;
        let run = engine.wait_run(&applied.unwrap().run.unwrap()).await.unwrap();
        let output = run.steps[0].output.clone();
        came.insert(one.data["automation"].as_str().unwrap().to_string(), output);
    }
    engine.halt();
    let of = |name: &str| -> Vec<Value> {
        all.iter().filter(|one| one.1 == name).map(|(id, ..)| came[id].clone()).collect()
    };
    let nobody = of("nobody");
    assert!(nobody.iter().all(|one| one["steps"] == json!([]) && one["why"] != ""), "{nobody:?}");
    for name in ["walls", "helper"] {
        let hidden: Vec<Value> = of(name)
            .into_iter()
            .map(|one| serde_json::from_str(&one.to_string().replace(name, "nobody")).unwrap())
            .collect();
        assert_eq!(hidden, nobody, "{name}");
    }
    assert!(of("fern").iter().all(|one| one["why"] == ""), "{:?}", of("fern"));
}
