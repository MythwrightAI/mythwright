//! In which project a brief goes on: one whoever asks opens, or the one this very asking made before the daemon
//! stopped. A project somebody does not open is refused as every taken name is, by each door and with `anew` said or
//! not, and nothing is put into it.
//!
//! Grace opens `yard`. The owner has `shop`, which has no channel, and `store`, which has one called as it is.
use super::*;
use crate::kept::Person;

const HIDDEN: [(&str, &str); 2] = [("Shop", "shop"), ("Store", "store")];

/// What a project begun by a step asked at a door says made it.
const DOOR: &str = "the factory, asked of a step";

async fn hidden() -> (Rig, Person) {
    let (rig, _) = rig().await;
    let grace = crate::following::grace(&rig).await;
    for name in ["Yard", "Shop", "Store"] {
        rig.send("/api/projects", json!({"name":name,"set_up":false})).await;
    }
    rig.send("/api/channels", json!({"name":"store","project":"store"})).await;
    crate::following::membership(&rig, &grace, "yard", Method::PUT).await;
    // A factory's first page sets its pages up, which takes managing it: the owner's, before anything is compared.
    rig.send("/api/pages", json!({"title":"Yard","body":"What is in it.","project":"yard"})).await;
    (rig, grace)
}

/// A blueprint that asks the step it is told to, and says what that came to.
async fn beginning(rig: &Rig) -> String {
    let text = r#"
var meta = { name: "beginning", version: 1, description: "Begins a project.",
  takes: [{ name: "step", kind: "text" }, { name: "name", kind: "text" }],
  does: ["project.begin", "project.brief"], holds: ["projects"], ends: ["done", "failed"] };
function next(view) {
  var about = view.about || {};
  var done = (view.done || [])[0];
  var asked = { name: about.name };
  if (about.step === "project.begin") asked.set_up = ["board"];
  if (!done || done.status === "in hand") return { do: [{ key: "begun", do: about.step, with: asked }] };
  if (done.status !== "ended") return { end: "failed", said: { why: done.why } };
  return { end: "done", said: { project: done.output.id } };
}"#;
    let loaded = rig.send("/api/blueprints", json!({"source":text,"file":"beginning.js"})).await;
    format!("beginning@{}", loaded["version"].as_str().unwrap())
}

/// `blueprint` applied by `token`, in no project, to ask `step` for `name`: what it said as it ended.
async fn by_blueprint(rig: &Rig, token: &str, blueprint: &str, step: &str, name: &str) -> Value {
    let asked = json!({
        "blueprint": blueprint, "key": format!("{step}-{name}"), "params": {"step":step,"name":name}, "wait": true,
    });
    let (status, came) = rig.call(Method::POST, "/api/apply", Some(token), Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{came}");
    came["finished"]["outputs"].clone()
}

/// What is in the two projects, and every page there is: what a brief would add to.
async fn within(rig: &Rig) -> Value {
    let hidden = |project: &Value| HIDDEN.iter().any(|(_, id)| project == id);
    let channels = rig.read("/api/channels").await;
    let channels: Vec<Value> = channels["channels"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|one| hidden(&one["project"]))
        .map(|one| one["name"].clone())
        .collect();
    let pages = rig.read("/api/pages?words=off").await;
    let mut pages: Vec<String> =
        pages["pages"].as_array().unwrap().iter().map(|one| one["id"].to_string()).collect();
    pages.sort();
    let mut running = Vec::new();
    for (_, project) in HIDDEN {
        for (key, what) in crate::replaced::running(rig, project).await {
            if ["std/project", "std/board", "std/docs"].contains(&kernel::text::unversioned(&what)) {
                running.push(json!([project, key, what]));
            }
        }
    }
    json!({ "channels": channels, "pages": pages, "running": running })
}

/// What says a first step was done.
const STEPPED: &str = "project.begin.step";

/// What `actor` did in the two projects since `mark`, and every first step done. What their conductors say as they
/// come up is their own.
async fn said_since(rig: &Rig, mark: u64, actor: &str) -> Vec<String> {
    let topics = format!("{STEPPED},project.**,channel.**,record.**");
    let query = journal::EventQuery { topics, after: mark, ..Default::default() };
    let theirs = |event: &kernel::Event| {
        event.source.actor.as_deref() == Some(actor)
            && HIDDEN.iter().any(|(_, id)| event.data["project"] == *id)
    };
    let said = rig.said(query).await.into_iter().filter(|event| event.topic == STEPPED || theirs(event));
    said.map(|event| format!("{} {}", event.topic, event.data)).collect()
}

/// `words`, with what the project asked for is called taken out of them.
fn nameless(words: &str, (name, id): (&str, &str)) -> String {
    words.replace(name, "It").replace(id, "it")
}

/// Every one of `refused` says the name is taken, and all in the same words but for the name.
fn alike(refused: &[String]) {
    assert!(refused[0].contains("is taken"), "{refused:?}");
    assert!(refused.iter().all(|one| *one == refused[0]), "{refused:?}");
}

#[tokio::test]
async fn a_brief_for_a_hidden_project_is_refused_as_a_taken_name_with_anew_and_without_and_puts_nothing_there()
 {
    let (rig, grace) = hidden().await;
    let small = crate::kept::key(&rig, &grace.token, &["projects:begin"]).await;
    let (before, mark) = (within(&rig).await, rig.mark());
    let mut refused = Vec::new();
    for of in HIDDEN {
        for body in [json!({"name":of.0,"brief":"# Mine"}), json!({"name":of.0,"brief":"# Mine","anew":true})]
        {
            let (status, came) = step(&rig, &small, "project.brief", body).await;
            assert!(!status.is_success(), "{came}");
            refused.push(format!("{status} {}", nameless(&came.to_string(), of)));
        }
    }
    alike(&refused);
    assert_eq!(within(&rig).await, before);
    assert_eq!(said_since(&rig, mark, &grace.actor).await, Vec::<String>::new());
}

#[tokio::test]
async fn the_bot_and_a_blueprint_of_hers_put_nothing_into_a_hidden_project_either() {
    let (rig, grace) = hidden().await;
    let blueprint = beginning(&rig).await;
    // A channel of no project that she is in: her own workspace's.
    rig.send("/api/workspaces", json!({"name":"Desk"})).await;
    let member = format!("/api/workspaces/desk/members/{}", grace.actor);
    let (status, came) =
        rig.call(Method::PUT, &member, Some(&rig.token), Some(json!({"reach":"whole"}))).await;
    assert_eq!(status, StatusCode::OK, "{came}");
    rig.send("/api/channels", json!({"name":"desk-talk","workspace":"desk"})).await;
    let (before, mark) = (within(&rig).await, rig.mark());

    let mut refused = Vec::new();
    for of in HIDDEN {
        let words = format!("@conductor project brief {} --brief \"Mine\"", of.0);
        let id = crate::kept::say(&rig, &grace.token, "desk-talk", json!({"body":words})).await;
        let answer = rig.event("channel.message", |event| event.data["reply_to"] == id.as_str()).await;
        refused.push(nameless(answer.data["body"].as_str().unwrap(), of));
    }
    alike(&refused);
    for step in ["project.begin", "project.brief"] {
        let mut refused = Vec::new();
        for of in HIDDEN {
            let said = by_blueprint(&rig, &grace.token, &blueprint, step, of.0).await;
            assert!(said["project"].is_null(), "{step}: {said}");
            refused.push(nameless(said["why"].as_str().unwrap_or_default(), of));
        }
        alike(&refused);
    }
    assert_eq!(within(&rig).await, before);
    assert_eq!(said_since(&rig, mark, &grace.actor).await, Vec::<String>::new());

    // The same words of the bot, and the same blueprint, in the project she opens.
    let said = by_blueprint(&rig, &grace.token, &blueprint, "project.begin", "Yard").await;
    assert_eq!(said["project"], "yard", "{said}");
    let words = json!({"body":"@conductor project brief Yard --brief \"Mine\""});
    let id = crate::kept::say(&rig, &grace.token, "desk-talk", words).await;
    let answer = rig.event("channel.message", |event| event.data["reply_to"] == id.as_str()).await;
    assert!(answer.data["body"].as_str().unwrap().starts_with("`yard` is begun"), "{}", answer.data);
}

/// No route makes a key held to one project, so what one would be asked as is put to the runner itself.
#[tokio::test]
async fn a_key_of_the_owners_held_to_one_project_begins_nothing_in_the_owners_others() {
    let (rig, _) = hidden().await;
    let app = &rig.node().app;
    let token = key(&rig, &["projects:begin"]).await;
    let whole = app.studio.identity.authenticate(&token).await.unwrap();
    assert!(whole.opens("shop"), "her person's own key opens what they do");
    let held = kernel::Principal { opens: kernel::Opens::project("yard"), ..whole };
    let (before, mark) = (within(&rig).await, rig.mark());
    let mut refused = Vec::new();
    for of in HIDDEN {
        for anew in [false, true] {
            let args = json!({"name":of.0,"brief":"# Mine","anew":anew});
            let args = args.as_object().unwrap().clone().into_iter().collect();
            let came = app.engine.act("project.brief", None, held.clone(), args).await;
            refused.push(nameless(&came.unwrap_err().message, of));
        }
    }
    alike(&refused);
    assert_eq!(within(&rig).await, before);
    assert_eq!(said_since(&rig, mark, &held.actor()).await, Vec::<String>::new());
}

/// The project has what a brief gives one: its board, its library, its channel and the brief.
async fn whole(rig: &Rig, project: &str, came: &Value) {
    assert_eq!(came["id"], project, "{came}");
    assert!(came["set_up"]["left"].is_null(), "{came}");
    let channels = rig.read("/api/channels").await;
    let channel = channels["channels"].as_array().unwrap().iter().find(|one| one["id"] == came["channel"]);
    assert_eq!(channel.unwrap()["project"], project, "{channels}");
    let page = rig.read(&format!("/api/pages/{}", came["page"].as_str().unwrap())).await;
    assert!(page.to_string().contains("What it is for."), "{page}");
    let running = crate::replaced::running(rig, project).await;
    for part in ["std/board", "std/docs"] {
        let there = running.iter().filter(|(_, what)| kernel::text::unversioned(what) == part).count();
        assert_eq!(there, 1, "{part}: {running:?}");
    }
}

fn brief(name: &str) -> Value {
    json!({"name":name,"brief":"# Mine\n\nWhat it is for."})
}

#[tokio::test]
async fn whoever_opens_a_project_is_given_what_it_had_not_and_a_free_name_makes_one_for_a_key_that_begins() {
    let (rig, grace) = hidden().await;
    let small = crate::kept::key(&rig, &grace.token, &["projects:begin"]).await;
    // `yard` was there with nothing. Asked again, what it has by then is said to be there.
    for again in [false, true] {
        let (status, came) = step(&rig, &small, "project.brief", brief("Yard")).await;
        assert_eq!(status, StatusCode::OK, "{came}");
        whole(&rig, "yard", &came).await;
        assert_eq!(came["set_up"]["there"].is_array(), again, "{came}");
    }
    let (status, came) = step(&rig, &small, "project.brief", brief("Kiosk")).await;
    assert_eq!(status, StatusCode::OK, "{came}");
    whole(&rig, "kiosk", &came).await;
    // And the owner, who opens everything, goes on in what somebody else made.
    whole(&rig, "kiosk", &done(&rig, "project.brief", brief("Kiosk")).await).await;
}

/// A brief's project made and nothing after it, and the daemon stopped there. Then asked again as somebody would,
/// and as a step still held as it was before the project was there.
#[tokio::test]
async fn a_brief_stopped_once_its_project_was_made_goes_on_in_it_for_a_person_and_for_a_key() {
    let (mut rig, grace) = hidden().await;
    let small = crate::kept::key(&rig, &grace.token, &["projects:begin"]).await;
    for (token, names) in [(&grace.token, ["Kiosk", "Stall"]), (&small, ["Booth", "Tent"])] {
        let studio = &rig.node().app.studio;
        let before = studio.identity.authenticate(token).await.unwrap();
        let held = setup::started::holding(&before, "project.brief");
        for name in names {
            let given = projects::Given { through: Some(DOOR.into()), ..Default::default() };
            studio.projects.create_given(name, None, &held, true, None, given).await.unwrap();
        }
        rig.restart().await;
        let (status, came) = step(&rig, token, "project.brief", brief(names[0])).await;
        assert_eq!(status, StatusCode::OK, "{came}");
        whole(&rig, &names[0].to_lowercase(), &came).await;

        let project = names[1].to_lowercase();
        assert!(!before.opens(&project));
        let args = brief(names[1]).as_object().unwrap().clone().into_iter().collect();
        let came = rig.node().app.engine.act("project.brief", None, before, args).await;
        whole(&rig, &project, &came.map_err(|why| why.message).unwrap()).await;
    }
}
