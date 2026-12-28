//! In which project a brief goes on (`setup::begun`): one whoever asks opens, or the one this very asking made before
//! it was stopped. Any other of the name is refused as every taken name is, with nothing written there.
//!
//! The channel is made as it is made in a factory. A page is made by a stand-in, which keeps who asked and for which
//! project: this crate has no pages.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use behaviour::{ActionSpec, Among, ValueType as T};
use journal::{Db, Journal, Logs};
use kernel::{Fields, ManualClock, Opens, Principal};
use runner::{Engine, ProcessFilter, Registry};
use serde_json::{Value, json};
use studio::{CredentialKind, Studio};

use crate::plan::Planned;

/// What each part of a brief was asked with: which action, for which project, as whom.
type Asked = Arc<Mutex<Vec<(&'static str, String, Principal)>>>;

pub struct Rig {
    pub engine: Engine,
    pub studio: Studio,
    pub asked: Asked,
    /// Blueprints of a test's own, found before those that ship.
    pub planned: Arc<Planned>,
    pub owner: Principal,
    /// Grace, who opens `yard` alone, as she was when she asked.
    pub grace: Principal,
    /// Her key, of `projects:begin` and what applies the library this suite has no text of.
    key: Principal,
}

/// A part of a first step done here: the channel as it is, a board of two cards, one waiting on the other, and each
/// but the reading of that board written down.
fn part(registry: &mut Registry, name: &'static str, studio: &Studio, asked: &Asked) {
    let spec = ["name", "project", "title", "body", "id", "to"]
        .into_iter()
        .fold(ActionSpec::new(name, "A part of a first step."), |spec, arg| {
            spec.arg(arg, T::String, "as handed")
        });
    let (studio, asked) = (studio.clone(), asked.clone());
    registry.add_fn(spec, move |cx, args| {
        let (studio, asked) = (studio.clone(), asked.clone());
        Box::pin(async move {
            if name == "board.list" {
                let items = json!([{ "id": "shop-1", "status": "todo" },
                    { "id": "shop-2", "status": "todo", "after": ["shop-1"] }]);
                return Ok(json!({ "first": "todo", "last": "done", "items": items }));
            }
            let project = args.get("project").and_then(Value::as_str).unwrap_or_default().to_string();
            asked.lock().unwrap().push((name, project.clone(), cx.principal().clone()));
            if name != "channel.ensure" {
                return Ok(json!({ "id": "page" }));
            }
            let named = args["name"].as_str().unwrap_or_default();
            let made = studio.channels.ensure(named, Some(&project), "", cx.principal()).await?;
            Ok(json!({ "id": made.id }))
        })
    });
}

pub async fn rig() -> Rig {
    let journal = Journal::memory(Arc::new(ManualClock::new())).await.unwrap();
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(kernel::id::secret());
    let studio =
        Studio::open(journal.clone(), Db::memory().unwrap(), dir.join("projects"), dir.join("files"))
            .await
            .unwrap();
    let opener = studio.identity.opener();
    journal.opened_with(journal::Opened {
        actor: Arc::new(move |actor| opener.opens_of_actor(actor)),
        process: Arc::new(|_| None),
    });
    let (mut registry, asked) = (Registry::new(), Asked::default());
    setup::register(&mut registry, studio.clone());
    for name in ["channel.ensure", "page.make", "board.list", "board.move"] {
        part(&mut registry, name, &studio, &asked);
    }
    let engine = Engine::new(journal, Logs::new(dir), registry).await.unwrap();
    let planned = Arc::new(Planned::default());
    engine.set_behaviours(Arc::new(Among(vec![planned.clone(), Arc::new(behaviours::shipped())])));

    let people = &studio.identity;
    let owner = people.register("owner@example.org", "Owner", "correct horse", None, true).await.unwrap();
    let owner = owner.account.principal();
    let invite = people.invite(&owner, None).await.unwrap();
    let grace = people.register("grace@example.org", "Grace", "correct horse", Some(&invite), true);
    let grace = grace.await.unwrap().account;
    studio.projects.create("Yard", None, &owner).await.unwrap();
    people.name_member("yard", &grace.principal().actor(), &owner).await.unwrap();
    let scopes = vec!["projects:begin".into(), "blueprints:run".into()];
    let key = people.issue(CredentialKind::Key, &grace.id, "brief", Some(scopes)).await.unwrap();
    let key = people.authenticate(&key).await.unwrap();
    let opens = people.opens_of_actor(&key.actor());
    assert_eq!((opens.project_opened("yard"), opens.every()), (true, false));
    assert_eq!(key.opens, opens);
    let grace = Principal { opens, scopes: vec!["*".into()], held_back: Vec::new(), ..grace.principal() };
    let owner = Principal { scopes: vec!["*".into()], held_back: Vec::new(), ..owner };
    Rig { engine, studio, asked, planned, owner, grace, key }
}

impl Rig {
    /// `Shop`, asked for by `action` as `who`: what it came to, or why not.
    pub async fn ask(&self, action: &str, who: &Principal, body: Value) -> Result<Value, String> {
        let args: Fields = body.as_object().unwrap().clone().into_iter().collect();
        self.engine.act(action, None, who.clone(), args).await.map_err(|why| why.message)
    }

    async fn brief(&self, who: &Principal, name: &str) -> Result<Value, String> {
        self.ask("project.brief", who, json!({ "name": name, "brief": "# What it is" })).await
    }

    /// Everything that could have been put into `project`: its channels, what runs for it, and what was asked of it.
    async fn within(&self, project: &str) -> (Vec<String>, usize, usize) {
        let mut channels = Vec::new();
        for name in ["shop", "store"] {
            if let Ok(found) = self.studio.channels.found(name, &self.owner).await
                && found.project.as_deref() == Some(project)
            {
                channels.push(found.name);
            }
        }
        let filter = ProcessFilter { project: Some(project.into()), limit: 100, ..Default::default() };
        let running = self.engine.processes(filter).await.unwrap().len();
        let asked = self.asked.lock().unwrap().iter().filter(|(_, of, _)| of == project).count();
        (channels, running, asked)
    }

    /// A project as a brief asked at a door leaves it, stopped once it is made.
    async fn stopped_once_made(&self, name: &str, who: &Principal, through: &str) {
        let held = setup::started::holding(who, "project.brief");
        let given = projects::Given { through: Some(through.into()), ..Default::default() };
        self.studio.projects.create_given(name, None, &held, true, None, given).await.unwrap();
    }

    pub async fn end(self) {
        self.engine.halt();
        self.engine.halted().await;
    }
}

/// Through which door a project is made by a brief that is no step of a blueprint.
const DOOR: &str = "the factory, asked of a step";

#[tokio::test]
async fn a_project_whoever_asks_does_not_open_is_refused_as_a_taken_name_and_nothing_is_put_into_it() {
    let rig = rig().await;
    for name in ["Shop", "Store"] {
        rig.studio.projects.create(name, None, &rig.owner).await.unwrap();
    }
    // One with a channel called as it is, and one with none.
    rig.studio.channels.create("store", Some("store"), "", &rig.owner).await.unwrap();
    let before = [rig.within("shop").await, rig.within("store").await];
    let narrow = Principal { opens: Opens::project("yard"), key: Some("held".into()), ..rig.owner.clone() };
    for who in [&rig.key, &rig.grace, &narrow] {
        for action in ["project.brief", "project.begin"] {
            if action == "project.begin" && !who.can("projects:write") {
                continue;
            }
            let mut said = Vec::new();
            for name in ["Shop", "Store"] {
                for anew in [json!({ "name": name }), json!({ "name": name, "anew": true })] {
                    let why = rig.ask(action, who, anew).await.unwrap_err();
                    assert!(why.contains("is taken"), "{action} as {}: {why}", who.name);
                    said.push(why.replace(name, "It").replace(&name.to_lowercase(), "it"));
                }
            }
            assert!(said.iter().all(|one| *one == said[0]), "{action} as {}: {said:?}", who.name);
        }
    }
    assert_eq!([rig.within("shop").await, rig.within("store").await], before);
    rig.end().await;
}

/// What a step is refused with holds nothing of the project that has the name: not its id, its name, who made it, or
/// that the name is an id it had. The step is done holding more than whoever asked holds, and opens no more by it.
#[tokio::test]
async fn a_step_refused_for_a_hidden_projects_name_says_that_the_name_is_taken_and_nothing_more() {
    let rig = rig().await;
    let projects = &rig.studio.projects;
    for name in ["Shop", "Front", "Store"] {
        projects.create(name, None, &rig.owner).await.unwrap();
    }
    projects.rename("front", "Corner Window", &rig.owner).await.unwrap();
    // `store` was `depot`, as a start leaves an id once its files were carried.
    let carried = json!({ "to": "store", "by": rig.owner.actor(), "carried": {} });
    projects.journal().kv_set(projects::newid::RENAMING, "depot", &carried).await.unwrap();
    assert_eq!(projects.finish_new_ids().await.len(), 1);

    let narrow = Principal { opens: Opens::project("yard"), key: Some("held".into()), ..rig.owner.clone() };
    for who in [&rig.key, &rig.grace, &narrow] {
        for (step, _) in setup::started::HOLDS {
            assert_eq!(setup::started::holding(who, step).opens, who.opens, "{step} lends what is opened");
        }
        for action in ["project.brief", "project.begin"] {
            if action == "project.begin" && !who.can("projects:write") {
                continue;
            }
            for name in ["Shop", "shop", "Corner Window", "Front", "Depot"] {
                for asked in [json!({ "name": name }), json!({ "name": name, "anew": true })] {
                    let why = rig.ask(action, who, asked).await.unwrap_err();
                    let said = format!("`{name}` is taken: call this one something else");
                    assert_eq!(why, said, "{action} as {}", who.name);
                }
            }
        }
    }
    // The owner, who opens them all, is told which project has the name and who made it.
    for action in ["project.brief", "project.begin"] {
        let asked = json!({ "name": "Shop", "anew": true });
        let why = rig.ask(action, &rig.owner, asked).await.unwrap_err();
        let maker = rig.owner.actor();
        assert!(why.contains(&format!("already a project Shop (`shop`, made by {maker})")), "{why}");
    }
    rig.end().await;
}

#[tokio::test]
async fn whoever_opens_a_project_goes_on_in_it_and_is_asked_again_without_harm() {
    let rig = rig().await;
    for _ in 0..2 {
        let begun = rig.brief(&rig.key, "Yard").await.unwrap();
        assert_eq!((&begun["id"], &begun["page"]), (&json!("yard"), &json!("page")), "{begun}");
    }
    assert_eq!(rig.studio.projects.list().await.unwrap().len(), 1);
    rig.end().await;
}

#[tokio::test]
async fn a_brief_stopped_once_its_project_was_made_goes_on_in_that_project_though_held_as_before() {
    for by_key in [false, true] {
        let rig = rig().await;
        let who = if by_key { &rig.key } else { &rig.grace };
        rig.stopped_once_made("Shop", who, DOOR).await;
        assert!(!who.opens("shop"), "held as she was before it was there");
        let begun = rig.brief(who, "Shop").await.unwrap();
        assert_eq!(begun["id"], "shop", "{begun}");
        assert_eq!(rig.within("shop").await.0, ["shop"]);
        for (part, project, asker) in rig.asked.lock().unwrap().iter() {
            assert_eq!(project, "shop", "{part}");
            // The project she made beside what she opened, and no more.
            assert!(asker.opens("shop") && asker.opens("yard") && !asker.opens("store"), "{part}");
        }
        rig.end().await;
    }
}

#[tokio::test]
async fn a_project_is_nobody_elses_to_go_on_in_nor_its_makers_once_they_are_taken_off_it() {
    let rig = rig().await;
    rig.stopped_once_made("Shop", &rig.key, DOOR).await;
    // Another key of hers, herself, and a person who did not make it, each held as before it was there.
    let another = Principal { key: Some("another".into()), ..rig.key.clone() };
    let narrow = Principal { opens: Opens::project("yard"), ..rig.owner.clone() };
    for who in [&another, &rig.grace, &narrow] {
        let why = rig.brief(who, "Shop").await.unwrap_err();
        assert!(why.contains("is taken"), "{why}");
    }
    // One she made another way is no brief stopped half-way.
    rig.stopped_once_made("Store", &rig.key, "the API").await;
    assert!(rig.brief(&rig.key, "Store").await.unwrap_err().contains("is taken"));
    rig.studio.identity.unname_member("shop", &rig.key.actor(), &rig.owner).await.unwrap();
    assert!(rig.brief(&rig.key, "Shop").await.unwrap_err().contains("is taken"));
    assert_eq!(rig.within("shop").await, (vec![], 0, 0));
    assert_eq!(rig.within("store").await, (vec![], 0, 0));
    rig.end().await;
}

#[tokio::test]
async fn a_name_nobody_has_makes_a_project_and_its_parts_are_asked_by_somebody_who_opens_it() {
    let rig = rig().await;
    let begun = rig.brief(&rig.key, "Shop").await.unwrap();
    assert_eq!((&begun["id"], &begun["page"]), (&json!("shop"), &json!("page")), "{begun}");
    assert_eq!(rig.within("shop").await.0, ["shop"]);
    let asked = rig.asked.lock().unwrap().clone();
    assert_eq!(asked.iter().map(|(part, ..)| *part).collect::<Vec<_>>(), ["channel.ensure", "page.make"]);
    assert!(asked.iter().all(|(_, _, asker)| asker.opens("shop") && !asker.opens("store")));
    let made = rig.studio.projects.get("shop").await.unwrap();
    assert_eq!((made.made_by, made.made_through), (projects::made_by(&rig.key), DOOR.to_string()));
    rig.end().await;
}
