//! Agents hold nothing until they are given something, and templates give
//! them a start (card 870, A1): a new agent added by hand and told no
//! scopes holds nothing, and answers what it is asked all the same; one
//! made from a template holds what the template says, under what the door
//! said; a fleet's row and a blueprint that brings agents up go on giving
//! what an agent usually holds where they say nothing. A template is held
//! to what a file heard saved is held to, and one written some other way
//! than its own routes is used only once somebody holding all it gives
//! vouched for it; so an agent that may write files cannot make the next
//! person who adds from a template give what they did not read.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{change, rig as fleet_rig, shop};
use crate::held::{key, said};

/// A new factory that gives its workspace, signed in as its owner: the
/// templates are files of its application project.
async fn new_factory(label: &str) -> Rig {
    let mut rig = Rig::with(label, |config, _| {
        config.makes_owner = true;
        config.gives_workspace = true;
    })
    .await;
    rig.token = rig.node().made.as_ref().expect("the start made the owner").token.clone();
    rig
}

async fn application(rig: &Rig) -> String {
    rig.read("/api/parts").await["application"].as_str().expect("an application project").to_string()
}

/// Writes a file of the application project as `token`, as any file of a project is written.
async fn write(rig: &Rig, token: &str, path: &str, text: &str) -> (StatusCode, Value) {
    let at = format!("/api/projects/{}/file", application(rig).await);
    rig.call(Method::PUT, &at, Some(token), Some(json!({ "path": path, "content": text }))).await
}

/// The agent `name` as the factory lists it.
async fn agent(rig: &Rig, name: &str) -> Value {
    let all = rig.read("/api/agents").await;
    let one = all["agents"].as_array().unwrap().iter().find(|agent| agent["name"] == name).cloned();
    one.unwrap_or_else(|| panic!("there is no agent {name}: {all}"))
}

fn there(all: &Value, name: &str) -> bool {
    all["agents"].as_array().unwrap().iter().any(|agent| agent["name"] == name)
}

fn usual() -> Value {
    json!(kernel::principal::AGENT_SCOPES)
}

/// The credential an agent's program reads each time it asks the factory anything.
fn token_of(rig: &Rig, agent: &str) -> String {
    std::fs::read_to_string(rig.dir.join(format!("data/slots/{agent}/token"))).unwrap().trim().to_string()
}

#[tokio::test]
async fn a_new_agent_told_nothing_holds_nothing_and_answers_in_a_channel_all_the_same() {
    let rig = crate::lanes::rig().await;
    rig.send("/api/channels", json!({ "name": "general" })).await;
    let made = rig.send("/api/agents", json!({ "name": "helper", "adapter": "writer" })).await;
    assert_eq!(made["scopes"], json!([]), "{made}");
    // Its own credential holds nothing: whatever it asks of the factory itself is refused.
    let (status, refused) =
        rig.call(Method::GET, "/api/projects", Some(&token_of(&rig, "helper")), None).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    // Asked in a channel, its answer is said there on the leave of whoever asked.
    let before = rig.mark();
    rig.send("/api/channels/general/messages", json!({ "body": "@helper a line, please" })).await;
    rig.event("channel.message", move |event| event.seq > before && event.data["author"] == "agent:helper")
        .await;
    // Said again with nothing of what it holds, it keeps what it holds; `scopes: []` takes everything away.
    rig.send("/api/agents", json!({ "name": "other", "adapter": "writer", "scopes": ["board:read"] })).await;
    let again = rig.send("/api/agents", json!({ "name": "other" })).await;
    assert_eq!(again["scopes"], json!(["board:read"]), "{again}");
    let none = rig.send("/api/agents", json!({ "name": "other", "scopes": [] })).await;
    assert_eq!(none["scopes"], json!([]), "{none}");
    rig.send("/api/agents", json!({ "name": "other", "scopes": ["board:read"] })).await;
    let (status, taken) =
        rig.call(Method::PATCH, "/api/agents/other", Some(&rig.token), Some(json!({ "scopes": [] }))).await;
    assert_eq!((status, &taken["scopes"]), (StatusCode::OK, &json!([])), "{taken}");
}

#[tokio::test]
async fn each_template_that_ships_gives_what_it_says_under_what_the_door_says() {
    let rig = new_factory("api-templated-shipped").await;
    rig.send("/api/projects", json!({ "name": "shop", "set_up": false })).await;
    let listed = rig.read("/api/agent/templates").await;
    let names: Vec<&str> =
        listed["templates"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["channel-assistant", "helper", "reviewer", "visual-maker", "worker"], "{listed}");
    for template in listed["templates"].as_array().unwrap() {
        let name = template["name"].as_str().unwrap();
        assert_eq!(
            (template["shipped"].as_bool(), template["vouched"].as_bool()),
            (Some(true), Some(true)),
            "{name}"
        );
        let asks = template["project"] == "ask";
        let mut body = json!({ "name": format!("a-{name}"), "template": name });
        if asks {
            body["project"] = json!("shop");
        }
        let made = rig.send("/api/agents", body).await;
        assert_eq!(made["scopes"], template["holds"], "{name}: {made}");
        assert_eq!(made["project"], if asks { json!("shop") } else { Value::Null }, "{name}: {made}");
        assert_eq!(made["role"], template["role"].as_str().map_or(json!(""), |role| json!(role)), "{name}");
        assert_eq!(agent(&rig, &format!("a-{name}")).await["template"], name, "made from it, for reading");
    }
    assert_eq!(agent(&rig, "a-helper").await["scopes"], usual(), "what a hand-added agent held before");
    assert_eq!(agent(&rig, "a-reviewer").await["permission_mode"], "read");
    // What the door says goes over the template.
    let said = json!({ "name": "narrow", "template": "worker", "project": "shop", "scopes": ["board:read"] });
    let made = rig.send("/api/agents", said).await;
    assert_eq!((&made["scopes"], &made["role"]), (&json!(["board:read"]), &json!("worker")), "{made}");
    let (status, refused) = rig.post("/api/agents", json!({ "name": "nobody", "template": "absent" })).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{refused}");
    assert!(said_of(&refused).contains("agent templates"), "{refused}");
}

fn said_of(body: &Value) -> String {
    said(body)
}

#[tokio::test]
async fn a_template_giving_what_the_adder_does_not_hold_is_refused_and_nothing_is_applied() {
    let rig = new_factory("api-templated-beyond").await;
    let narrow = key(&rig, &["agents", "blueprints:run", "projects:read", "channels"]).await;
    let body = json!({ "name": "helping", "template": "helper" });
    let (status, refused) = rig.call(Method::POST, "/api/agents", Some(&narrow), Some(body)).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(!there(&rig.read("/api/agents").await, "helping"), "nothing was applied");
    // From the channel assistant, which gives only reading, it is made.
    rig.send("/api/channels", json!({ "name": "general" })).await;
    let into = json!({ "name": "reader", "template": "channel-assistant" });
    let (status, made) =
        rig.call(Method::POST, "/api/channels/general/agents", Some(&narrow), Some(into)).await;
    assert_eq!(
        status,
        StatusCode::FORBIDDEN,
        "it gives `projects:read` and more the key holds not all of: {made}"
    );
}

#[tokio::test]
async fn the_channels_door_with_a_template_of_no_project_makes_an_agent_of_no_project_in_a_projects_channel()
{
    let rig = new_factory("api-templated-channel").await;
    rig.send("/api/projects", json!({ "name": "shop", "set_up": false })).await;
    rig.send("/api/channels", json!({ "name": "talk", "project": "shop" })).await;
    let into = json!({ "name": "assistant", "template": "channel-assistant" });
    let made = rig.send("/api/channels/talk/agents", into).await;
    assert_eq!(made["agent"]["project"], Value::Null, "{made}");
    assert_eq!(
        made["agent"]["scopes"],
        json!(["projects:read", "channels:read", "board:read", "records:read", "search"])
    );
    // With no template it is the channel's project's, as it always was, and holds nothing.
    let plain = rig.send("/api/channels/talk/agents", json!({ "name": "plain" })).await;
    assert_eq!(
        (&plain["agent"]["project"], &plain["agent"]["scopes"]),
        (&json!("shop"), &json!([])),
        "{plain}"
    );
}

#[tokio::test]
async fn a_template_changed_in_the_application_project_is_refused_at_every_door_until_vouched_for() {
    let rig = new_factory("api-templated-changed").await;
    let text = "title = \"Helper\"\nproject = \"none\"\nholds = [\"board:read\"]\n";
    let (status, written) = write(&rig, &rig.token, "agents/helper.toml", text).await;
    assert_eq!(status, StatusCode::OK, "{written}");
    let listed = rig.read("/api/agent/templates/helper").await;
    assert_eq!(
        (listed["template"]["changed"].as_bool(), listed["template"]["vouched"].as_bool()),
        (Some(true), Some(false))
    );
    rig.send("/api/channels", json!({ "name": "general" })).await;
    for (path, body) in [
        ("/api/agents", json!({ "name": "one", "template": "helper" })),
        ("/api/channels/general/agents", json!({ "name": "two", "template": "helper" })),
        ("/api/agent/invite", json!({ "name": "three", "template": "helper" })),
    ] {
        let (status, refused) = rig.post(path, body).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{path}: {refused}");
        assert!(said_of(&refused).contains("changed since"), "{refused}");
    }
    assert!(!there(&rig.read("/api/agents").await, "one"));
    let vouched = rig.send("/api/agent/templates/helper/vouch", json!({})).await;
    assert_eq!(vouched["template"]["vouched"], true, "{vouched}");
    let made = rig.send("/api/agents", json!({ "name": "one", "template": "helper" })).await;
    assert_eq!(made["scopes"], json!(["board:read"]), "as it says once vouched for: {made}");
    // Saved through its own route, it is vouched for as it is saved.
    let saved = rig
        .call(
            Method::PUT,
            "/api/agent/templates/release",
            Some(&rig.token),
            Some(json!({ "text": "title = \"Release\"\nholds = [\"board\"]\n" })),
        )
        .await;
    assert_eq!(saved.0, StatusCode::OK, "{}", saved.1);
    assert_eq!(saved.1["template"]["vouched"], true);
    // And from an agent's settings as they are.
    let from = json!({ "from": "one", "title": "Reader" });
    let (status, kept) =
        rig.call(Method::PUT, "/api/agent/templates/reader", Some(&rig.token), Some(from)).await;
    assert_eq!(status, StatusCode::OK, "{kept}");
    assert_eq!(
        (&kept["template"]["holds"], &kept["template"]["project"]),
        (&json!(["board:read"]), &json!("none"))
    );
    let gone = rig.call(Method::DELETE, "/api/agent/templates/reader", Some(&rig.token), None).await;
    assert_eq!(gone.0, StatusCode::OK, "{}", gone.1);
    let shipped = rig.call(Method::DELETE, "/api/agent/templates/worker", Some(&rig.token), None).await;
    assert_eq!(shipped.0, StatusCode::BAD_REQUEST, "one that ships is not taken away: {}", shipped.1);
}

#[tokio::test]
async fn an_agent_holding_projects_that_rewrites_a_template_gives_nothing_to_the_next_who_adds_from_it() {
    let rig = new_factory("api-templated-rewritten").await;
    rig.send("/api/agents", json!({ "name": "writer", "template": "helper" })).await;
    let own = token_of(&rig, "writer");
    // It may write the application project's files: it holds `projects`.
    let more = "title = \"Helper\"\nproject = \"none\"\nholds = [\"projects\", \"agents\", \"blueprints\"]\n";
    let (status, written) = write(&rig, &own, "agents/helper.toml", more).await;
    assert_eq!(status, StatusCode::OK, "{written}");
    let (status, refused) = rig.post("/api/agents", json!({ "name": "next", "template": "helper" })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(!there(&rig.read("/api/agents").await, "next"), "nothing it wrote was given");
    // Nor may it vouch for what it wrote: that takes `agents:write` and all it gives.
    let (status, refused) =
        rig.call(Method::POST, "/api/agent/templates/helper/vouch", Some(&own), Some(json!({}))).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    // What lets a program past its wall, or `shell`, is not read at all, and is said once.
    let mark = rig.mark();
    let (status, _) =
        write(&rig, &rig.token, "agents/rogue.toml", "title = \"Rogue\"\nwall = \"off\"\n").await;
    assert_eq!(status, StatusCode::OK);
    let refused = rig
        .event("part.refused", move |event| event.seq > mark && event.data["path"] == "agents/rogue.toml")
        .await;
    assert!(
        refused.data["why"].as_str().unwrap().contains("`wall` is not said by a template"),
        "{:?}",
        refused.data
    );
    let listed = rig.read("/api/agent/templates/rogue").await;
    assert!(listed["template"]["unfit"].is_string(), "{listed}");
    let (status, refused) =
        rig.post("/api/agents", json!({ "name": "rogue-one", "template": "rogue" })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    let (status, refused) = rig
        .call(
            Method::PUT,
            "/api/agent/templates/shelled",
            Some(&rig.token),
            Some(json!({ "text": "title = \"S\"\nholds = [\"shell\"]\n" })),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
}

#[tokio::test]
async fn vouching_takes_agents_write_and_every_scope_the_template_gives() {
    let rig = new_factory("api-templated-vouch").await;
    let text = "title = \"Records\"\nholds = [\"records\"]\n";
    write(&rig, &rig.token, "agents/records.toml", text).await;
    let without = key(&rig, &["agents", "projects"]).await;
    let (status, refused) =
        rig.call(Method::POST, "/api/agent/templates/records/vouch", Some(&without), Some(json!({}))).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "it gives `records`, which the key does not hold: {refused}");
    let reader = key(&rig, &["agents:read", "records"]).await;
    let (status, refused) =
        rig.call(Method::POST, "/api/agent/templates/records/vouch", Some(&reader), Some(json!({}))).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "it takes `agents:write`: {refused}");
    let member = key(&rig, &["agents", "records", "projects"]).await;
    let (status, refused) =
        rig.call(Method::POST, "/api/agent/templates/records/vouch", Some(&member), Some(json!({}))).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "it takes managing the factory: {refused}");
    let with = key(&rig, &["admin", "agents", "records"]).await;
    let (status, vouched) =
        rig.call(Method::POST, "/api/agent/templates/records/vouch", Some(&with), Some(json!({}))).await;
    assert_eq!(status, StatusCode::OK, "{vouched}");
}

#[tokio::test]
async fn a_factory_without_its_application_project_offers_the_shipped_templates_and_refuses_saving() {
    let rig = Rig::new().await;
    let listed = rig.read("/api/agent/templates").await;
    assert_eq!(listed["templates"].as_array().unwrap().len(), 5, "{listed}");
    let made = rig.send("/api/agents", json!({ "name": "maker", "template": "visual-maker" })).await;
    assert_eq!(
        (&made["role"], &made["scopes"]),
        (&json!("tutor"), &json!(["records:read", "records:write"]))
    );
    let body = json!({ "text": "title = \"Mine\"\n" });
    let (status, refused) =
        rig.call(Method::PUT, "/api/agent/templates/mine", Some(&rig.token), Some(body)).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{refused}");
    assert!(said_of(&refused).contains("part set-up"), "{refused}");
}

#[tokio::test]
async fn an_emptied_fleet_row_and_a_blueprint_that_says_nothing_still_give_what_an_agent_usually_holds() {
    let (rig, _at) = fleet_rig().await;
    shop(&rig, json!({})).await;
    assert_eq!(agent(&rig, "shop-worker-1").await["scopes"], usual());
    change(&rig, "agents", "worker", json!({ "holds": ["board:read"] })).await;
    assert_eq!(agent(&rig, "shop-worker-1").await["scopes"], json!(["board:read"]));
    change(&rig, "agents", "worker", json!({ "holds": [] })).await;
    assert_eq!(agent(&rig, "shop-worker-1").await["scopes"], usual(), "the row is the fleet's template");
    // `std/agent` applied by name, holding nothing said: the usual, unless it says `usual: off`.
    let apply = |name: &str, more: Value| {
        let mut params = json!({ "name": name });
        params.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        json!({ "blueprint": "std/agent", "key": name, "params": params, "wait": true })
    };
    rig.send("/api/apply", apply("applied", json!({}))).await;
    assert_eq!(agent(&rig, "applied").await["scopes"], usual());
    rig.send("/api/apply", apply("bare", json!({ "usual": "off" }))).await;
    assert_eq!(agent(&rig, "bare").await["scopes"], json!([]));
}

#[tokio::test]
async fn a_shipped_template_changed_here_and_in_the_new_version_waits_on_a_card_and_taken_is_vouched_for_as_the_taker()
 {
    let mut rig = new_factory("api-templated-upgraded").await;
    let application = application(&rig).await;
    let folder = std::path::PathBuf::from(
        rig.read(&format!("/api/projects/{application}")).await["path"].as_str().unwrap(),
    );
    let path = "agents/worker.toml";
    let now = std::fs::read_to_string(folder.join(path)).unwrap();
    // What shipped before said less of itself; the factory then ranked its workers higher.
    let was = now.replace(
        "says = \"Works the cards of one project's board, one at a time.\"",
        "says = \"Works cards.\"",
    );
    assert_ne!(was, now);
    let theirs = format!("{was}rank = 2\n");
    rig.stop().await;
    std::fs::write(rig.placed(&application).join("shipped").join(path), &was).unwrap();
    std::fs::write(folder.join(path), &theirs).unwrap();
    rig.start().await;

    // It waits on a card, as any part changed both sides does; and, changed here, it is not used until vouched for.
    let listed = rig.read("/api/parts").await;
    let waiting =
        listed["parts"].as_array().unwrap().iter().find(|part| part["path"] == path).cloned().unwrap();
    assert_eq!(waiting["standing"], "waiting", "{waiting}");
    let (status, refused) =
        rig.post("/api/agents", json!({ "name": "w", "template": "worker", "project": "" })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");

    // Taken, the two are put together and vouched for as whoever took them.
    let settled = rig.send("/api/parts/settle", json!({ "path": path, "how": "take" })).await;
    assert_eq!(settled["conflicts"], 0, "{settled}");
    let taken = rig.read("/api/agent/templates/worker").await;
    assert_eq!(
        (&taken["template"]["vouched"], &taken["template"]["rank"]),
        (&json!(true), &json!(2)),
        "{taken}"
    );
    assert_eq!(taken["template"]["says"], "Works the cards of one project's board, one at a time.");
    rig.send("/api/projects", json!({ "name": "shop", "set_up": false })).await;
    let made = rig.send("/api/agents", json!({ "name": "w", "template": "worker", "project": "shop" })).await;
    assert_eq!(made["rank"], 2, "{made}");
}

#[tokio::test]
async fn a_member_saves_no_template_and_is_told_who_may() {
    let rig = Rig::new().await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let member = crate::kept::person(&rig, "Mira").await;
    rig.send("/api/agents", json!({ "name": "helping", "template": "helper" })).await;
    for body in [json!({ "text": "title = \"Mine\"\n" }), json!({ "from": "helping", "title": "Mine" })] {
        let (status, refused) =
            rig.call(Method::PUT, "/api/agent/templates/mine", Some(&member.token), Some(body)).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
        assert!(
            said_of(&refused).contains("only the factory's owner and whoever manages it (`admin`) do"),
            "{refused}"
        );
    }
    // A member who may add agents still makes one from a template as it is.
    let (status, made) = rig
        .call(
            Method::POST,
            "/api/agents",
            Some(&member.token),
            Some(json!({ "name": "theirs", "template": "channel-assistant" })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{made}");
}
