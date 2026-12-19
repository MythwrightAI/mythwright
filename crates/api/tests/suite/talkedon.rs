//! Talking with an agent on a card (`agents::carded`): named in a comment
//! it is given the card and answers there once, as its own comment; it
//! follows what people say on the card after, until it is told to stop or
//! another agent is named; agents that name each other are each asked
//! once between two comments by people; what it changes is its own in the
//! card's history; it is asked only where it may read the card and by
//! whoever holds what it holds; and stopped anywhere, it answers once,
//! counted once in what the card cost.

use kernel::Event;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::found::Grain;
use crate::observed::node_with_stand_ins;
use crate::simulation::{Came, Place, Play, Scenario, simulate};

/// A factory whose agents run on the stand-ins `adapters` names, each by
/// what it does, with a project whose board is the one that ships.
async fn rig(label: &str, adapters: &[(&str, &[&str])]) -> Rig {
    let adapters: Vec<(String, Vec<String>)> =
        adapters.iter().map(|(name, does)| (name.to_string(), crate::standin::argv(does))).collect();
    let rig = Rig::with(label, move |config, _| config.adapters.extend(adapters)).await;
    let rig = Rig::owned(rig).await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let applied =
        rig.send("/api/apply", json!({ "blueprint": "std/board", "project": "shop", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    rig
}

/// A card of the shop's board, by its id.
async fn card(rig: &Rig, title: &str, body: &str) -> String {
    let made = rig.send("/api/board/shop/items", json!({ "title": title, "body": body })).await;
    made["id"].as_str().unwrap().to_string()
}

async fn say(rig: &Rig, card: &str, words: &str) {
    rig.send(&format!("/api/records/{card}/comments"), json!({ "body": words })).await;
}

/// What was said on `card`, oldest first, once there are `count` comments: who and what, each.
async fn said(rig: &Rig, card: &str, count: usize) -> Vec<Value> {
    loop {
        let mark = rig.mark();
        let history = rig.read(&format!("/api/records/{card}/history")).await;
        let said: Vec<Value> = history["history"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|line| line["topic"] == "record.commented")
            .cloned()
            .collect();
        if said.len() >= count {
            return said;
        }
        rig.event("collection.history", |event| event.seq > mark).await;
    }
}

fn by(line: &Value) -> &str {
    line["data"]["by"].as_str().unwrap_or_default()
}

fn body(line: &Value) -> &str {
    line["data"]["body"].as_str().unwrap_or_default()
}

/// How many turns `slot` has been given.
async fn turns_of(rig: &Rig, slot: &str) -> usize {
    let query = journal::EventQuery { topics: "agent.turn.queued".into(), limit: 1000, ..Default::default() };
    // Every journal once: kept one way, the factory's and the project's are one, and read as two each turn was
    // counted twice (card 629).
    rig.said(query).await.iter().filter(|event| event.data["slot"] == slot).count()
}

async fn following(rig: &Rig, card: &str) -> Value {
    rig.read(&format!("/api/board/items/{card}/talking")).await["following"].clone()
}

fn token_of(rig: &Rig, agent: &str) -> String {
    std::fs::read_to_string(rig.dir.join(format!("data/slots/{agent}/token"))).unwrap().trim().to_string()
}

#[tokio::test]
async fn the_assistant_named_on_a_projects_card_is_given_the_card_and_answers_there_once_as_its_own_comment()
{
    // Says back what it was handed: what it was given is what it answers.
    let rig = rig("api-talkedon-named", &[("echo", &["cat"])]).await;
    // The factory's own agent, of no project.
    rig.send("/api/agents", json!({ "name": "assistant", "adapter": "echo" , "template": "helper" })).await;
    let id = card(&rig, "Sell mugs", "Mugs with the shop's name on them.").await;
    for change in [json!({ "labels": ["merch"], "seats": 2 }), json!({ "status": "ready" })] {
        let (status, changed) =
            rig.call(Method::PATCH, &format!("/api/board/items/{id}"), Some(&rig.token), Some(change)).await;
        assert_eq!(status, StatusCode::OK, "{changed}");
    }
    say(&rig, &id, "Blue ones sell best.").await;
    say(&rig, &id, "@assistant what is left to decide here?").await;
    rig.event("agent.turn.finished", |event| event.data["slot"] == "assistant").await;
    let lines = said(&rig, &id, 3).await;
    let answer = &lines[2];
    assert_eq!(by(answer), "agent:assistant", "said as the agent: {lines:?}");
    let asked_at = lines[1]["seq"].as_u64().unwrap();
    assert_eq!(
        answer["data"]["parent"].as_u64(),
        Some(rig.number(asked_at)),
        "under what asked it: {answer}"
    );
    let given = body(answer);
    for shown in [
        &format!("The card {id}: Sell mugs"),
        "Mugs with the shop's name on them.",
        "It is in ready, of backlog, ready, doing, review, done.",
        "Its labels: merch.",
        "Its own review policy: seats=2",
        "moved it from backlog to ready",
        "[Ada] Blue ones sell best.",
        "The newest comment, from Ada, is for you:\n@assistant what is left to decide here?",
        "Nothing has been worked on it on a branch of its own yet.",
        &format!("board move {id} <column>"),
        "You follow this card's comments from here on",
    ] {
        assert!(given.contains(shown), "it was given {shown:?}: {given}");
    }
    assert_eq!(turns_of(&rig, "assistant").await, 1, "one turn, and none for its own answer");
    assert_eq!(following(&rig, &id).await, json!(["assistant"]));
}

#[tokio::test]
async fn an_agent_named_on_a_card_answers_what_is_said_after_without_being_named_until_it_is_told_to_stop() {
    let rig = rig("api-talkedon-follows", &[("plain", &["swallow", "say", "Noted."])]).await;
    rig.send("/api/agents", json!({ "name": "helper", "adapter": "plain" , "template": "helper" })).await;
    let id = card(&rig, "Sell mugs", "").await;
    say(&rig, &id, "@helper hello").await;
    said(&rig, &id, 2).await;
    // Said to it without naming it, it answers: it follows the card.
    say(&rig, &id, "And the price?").await;
    let lines = said(&rig, &id, 4).await;
    assert_eq!((by(&lines[3]), body(&lines[3])), ("agent:helper", "Noted."), "{lines:?}");
    // Told to stop, it is asked nothing, and nothing after either.
    say(&rig, &id, "@helper stop").await;
    say(&rig, &id, "Thanks all.").await;
    // Something it would answer, named: the listener has come past both.
    say(&rig, &id, "@helper one last thing").await;
    let lines = said(&rig, &id, 8).await;
    let spoken: Vec<(&str, &str)> = lines.iter().map(|line| (by(line), body(line))).collect();
    assert_eq!(spoken[4..].iter().filter(|(who, _)| *who == "agent:helper").count(), 1, "{spoken:?}");
    assert_eq!(spoken[7], ("agent:helper", "Noted."), "{spoken:?}");
    assert_eq!(turns_of(&rig, "helper").await, 3);
}

#[tokio::test]
async fn a_board_that_says_agents_follow_nothing_has_an_agent_answer_only_where_it_is_named() {
    let rig = rig("api-talkedon-unfollowed", &[("plain", &["swallow", "say", "Noted."])]).await;
    let set = json!({ "blueprint": "std/cards", "project": "shop", "params": { "project": "shop", "follows": "off" }, "wait": true });
    rig.send("/api/apply", set).await;
    rig.send("/api/agents", json!({ "name": "helper", "adapter": "plain" , "template": "helper" })).await;
    let id = card(&rig, "Sell mugs", "").await;
    say(&rig, &id, "@helper hello").await;
    said(&rig, &id, 2).await;
    assert_eq!(rig.read(&format!("/api/board/items/{id}/talking")).await["follows"], false);
    say(&rig, &id, "And the price?").await;
    say(&rig, &id, "@helper and the price?").await;
    let lines = said(&rig, &id, 5).await;
    assert_eq!(by(&lines[4]), "agent:helper", "{lines:?}");
    assert_eq!(turns_of(&rig, "helper").await, 2, "not asked where it was not named");
    assert_eq!(following(&rig, &id).await, json!([]));
}

#[tokio::test]
async fn two_agents_that_name_each_other_on_a_card_are_each_asked_once_and_go_no_further() {
    let rig = rig(
        "api-talkedon-ring",
        &[
            ("one", &["swallow", "say", "@scout over to you."]),
            ("two", &["swallow", "say", "@helper back to you."]),
            ("three", &["swallow", "say", "Seen."]),
        ],
    )
    .await;
    for (name, adapter) in [("helper", "one"), ("scout", "two"), ("clerk", "three")] {
        rig.send("/api/agents", json!({ "name": name, "adapter": adapter , "template": "helper" })).await;
    }
    let id = card(&rig, "Sell mugs", "").await;
    say(&rig, &id, "@helper start, please").await;
    // The helper hands it to the scout, which hands it back, and that asks nobody.
    let lines = said(&rig, &id, 3).await;
    assert_eq!(by(&lines[2]), "agent:scout", "{lines:?}");
    // What comes after is heard after the scout's answer: the helper was not asked by it.
    say(&rig, &id, "@clerk note it").await;
    said(&rig, &id, 5).await;
    assert_eq!(turns_of(&rig, "helper").await, 1);
    assert_eq!(turns_of(&rig, "scout").await, 1);
    // Handed on, the card's conversation is the clerk's now.
    assert_eq!(following(&rig, &id).await, json!(["clerk"]));
}

#[tokio::test]
async fn what_an_agent_asked_on_a_card_changes_with_its_own_credential_is_its_own_in_the_cards_history() {
    let rig = rig("api-talkedon-moved", &[("plain", &["swallow", "say", "Moved it on."])]).await;
    rig.send("/api/agents", json!({ "name": "assistant", "adapter": "plain" , "template": "helper" })).await;
    let id = card(&rig, "Sell mugs", "").await;
    say(&rig, &id, "@assistant this is ready to work, move it on").await;
    said(&rig, &id, 2).await;
    // What its program does with the factory's command, as itself.
    let token = token_of(&rig, "assistant");
    let path = format!("/api/board/items/{id}");
    let (status, moved) =
        rig.call(Method::PATCH, &path, Some(&token), Some(json!({ "status": "doing" }))).await;
    assert_eq!(status, StatusCode::OK, "{moved}");
    // Its line is written by the keeper of histories as it reads the journal, after the answer.
    rig.event("collection.history", |event| {
        event.data["record"] == id.as_str() && event.data["topic"] == "board.item.moved"
    })
    .await;
    let history = rig.read(&format!("/api/records/{id}/history")).await;
    let line = history["history"].as_array().unwrap().iter().find(|line| line["topic"] == "board.item.moved");
    let line = line.unwrap_or_else(|| panic!("the move is in its history: {history}"));
    assert_eq!(line["actor"], "agent:assistant", "{line}");
    assert!(line["said"].as_str().unwrap().starts_with("assistant moved it from backlog to doing"), "{line}");
}

#[tokio::test]
async fn an_agent_that_may_not_change_the_card_is_told_so_and_to_say_so_and_is_refused_the_change() {
    let rig = rig("api-talkedon-unheld", &[("echo", &["cat"])]).await;
    let scopes = json!(["projects", "channels", "board:read", "records:read"]);
    rig.send("/api/agents", json!({ "name": "reader", "adapter": "echo", "scopes": scopes })).await;
    let id = card(&rig, "Sell mugs", "").await;
    say(&rig, &id, "@reader move this to doing").await;
    let lines = said(&rig, &id, 2).await;
    let given = body(&lines[1]);
    assert!(given.contains("may not change it: you do not hold `board:write`"), "{given}");
    assert!(given.contains("say in your answer that you may not"), "{given}");
    assert!(!given.contains(&format!("board move {id} <column>")), "offered nothing it may not run: {given}");
    let token = token_of(&rig, "reader");
    let path = format!("/api/board/items/{id}");
    let (status, _) = rig.call(Method::PATCH, &path, Some(&token), Some(json!({ "status": "doing" }))).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn an_agent_is_asked_on_a_card_only_by_whoever_holds_what_it_holds_and_only_where_it_may_read_the_card()
{
    let rig = rig("api-talkedon-held", &[("plain", &["swallow", "say", "Noted."])]).await;
    rig.send("/api/agents", json!({ "name": "assistant", "adapter": "plain" , "template": "helper" })).await;
    let blind = json!({ "name": "blind", "adapter": "plain", "scopes": ["channels"] });
    rig.send("/api/agents", blind).await;
    let id = card(&rig, "Sell mugs", "").await;
    // A key that holds less than the assistant does.
    let made =
        rig.send("/api/credentials", json!({ "name": "narrow", "scopes": ["board", "records"] })).await;
    let narrow = made["token"].as_str().unwrap().to_string();
    let path = format!("/api/records/{id}/comments");
    let (status, _) =
        rig.call(Method::POST, &path, Some(&narrow), Some(json!({ "body": "@assistant hi" }))).await;
    assert_eq!(status, StatusCode::OK);
    let lines = said(&rig, &id, 2).await;
    assert_eq!(by(&lines[1]), "system", "{lines:?}");
    assert!(
        body(&lines[1]).starts_with("assistant was not asked: it holds `projects`, `channels`"),
        "{lines:?}"
    );
    // One that may not read the board is not asked, and that is said.
    say(&rig, &id, "@blind have a look").await;
    let lines = said(&rig, &id, 4).await;
    assert!(body(&lines[3]).starts_with("blind was not asked: it may not read this card"), "{lines:?}");
    assert_eq!(turns_of(&rig, "assistant").await + turns_of(&rig, "blind").await, 0);
}

#[tokio::test]
async fn what_an_agent_asks_for_while_it_answers_on_a_card_is_told_back_on_that_card() {
    let mut hold = None;
    let rig = Rig::with("api-talkedon-asks", |config, dir| {
        let at = dir.join("hold");
        let waits = ["swallow", "held", &at.to_string_lossy(), "reader", "say", "Asked for it."];
        config.adapters.push(("waits".into(), crate::standin::argv(&waits)));
        hold = Some(at);
    })
    .await;
    let rig = Rig::owned(rig).await;
    let hold = hold.unwrap();
    crate::hold(&hold);
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.send("/api/apply", json!({ "blueprint": "std/board", "project": "shop", "wait": true })).await;
    let scopes = json!(["projects", "channels", "board:read", "records:read"]);
    rig.send("/api/agents", json!({ "name": "reader", "adapter": "waits", "scopes": scopes })).await;
    let id = card(&rig, "Sell mugs", "").await;
    say(&rig, &id, "@reader call it blue mugs").await;
    rig.event("agent.turn.started", |event| event.data["slot"] == "reader").await;
    // Its program asks, with its own credential, for what it may not change itself.
    let asking = json!({ "record": id, "set": { "title": "Sell blue mugs" }, "why": "asked to" });
    let (status, came) =
        rig.call(Method::POST, "/api/asked", Some(&token_of(&rig, "reader")), Some(asking)).await;
    assert_eq!((status, came["came"].as_str()), (StatusCode::OK, Some("asked")), "{came}");
    crate::let_go("the reader to be answering", &hold).await;
    said(&rig, &id, 2).await;
    let ask = came["ask"]["ask"].as_str().unwrap();
    rig.send(&format!("/api/asked/{ask}/approve"), json!({})).await;
    let lines = said(&rig, &id, 3).await;
    assert_eq!(by(&lines[2]), "system", "{lines:?}");
    assert!(body(&lines[2]).starts_with("@reader "), "told back on the card, naming it: {lines:?}");
    assert_eq!(rig.read(&format!("/api/records/{id}")).await["data"]["title"], "Sell blue mugs");
}

#[tokio::test]
async fn a_cards_work_on_its_branch_is_shown_with_its_commits_and_whole_where_asked() {
    let rig = rig("api-talkedon-diff", &[]).await;
    let id = card(&rig, "Sell mugs", "").await;
    let (status, none) =
        rig.call(Method::GET, &format!("/api/board/items/{id}/diff"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{none}");
    assert!(
        none["worked"].is_null() && none["said"].as_str().unwrap().contains("no branch of its own"),
        "{none}"
    );
    let dir = rig.node().app.studio.projects.dir_of("shop").unwrap();
    let git = |args: &[&str]| {
        let who = ["-c", "user.name=Ada", "-c", "user.email=ada@example.com"];
        crate::lanes::git(&dir, &[&who[..], args].concat());
    };
    crate::lanes::git(&dir, &["init", "--quiet", "--initial-branch", "main", "."]);
    std::fs::write(dir.join("README.md"), "Shop\n").unwrap();
    git(&["add", "README.md"]);
    git(&["commit", "--quiet", "-m", "A shop"]);
    git(&["switch", "--quiet", "-c", &format!("lane/{id}")]);
    std::fs::write(dir.join("mugs.md"), "Blue mugs\n").unwrap();
    git(&["add", "mugs.md"]);
    git(&["commit", "--quiet", "-m", "Mugs"]);
    git(&["switch", "--quiet", "main"]);
    let worked = rig.read(&format!("/api/board/items/{id}/diff")).await;
    assert_eq!(worked["worked"]["branch"], format!("lane/{id}"), "{worked}");
    assert_eq!(worked["worked"]["onto"], "main", "{worked}");
    assert_eq!(worked["worked"]["commits"][0]["subject"], "Mugs", "{worked}");
    assert!(worked["worked"]["stat"].as_str().unwrap().contains("mugs.md"), "{worked}");
    assert_eq!(worked["worked"]["patch"], "", "the change itself only where asked");
    let whole = rig.read(&format!("/api/board/items/{id}/diff?whole=true")).await;
    assert!(whole["worked"]["patch"].as_str().unwrap().contains("+Blue mugs"), "{whole}");
    // A file as it stands at the branch's tip, as its review draws a document rendered (card 983).
    let file = rig.read(&format!("/api/board/items/{id}/file?path=mugs.md")).await;
    assert_eq!((&file["text"], &file["cut"]), (&json!("Blue mugs\n"), &json!(false)), "{file}");
    // One the branch has not got is not there; one that leaves the repository is refused; and a reader who may not
    // read the board is told nothing of it.
    let (status, _) = rig
        .call(Method::GET, &format!("/api/board/items/{id}/file?path=none.md"), Some(&rig.token), None)
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    for path in ["../secret", "/etc/hosts", "-p"] {
        let asked = format!("/api/board/items/{id}/file?path={}", path.replace('/', "%2F"));
        let (status, said) = rig.call(Method::GET, &asked, Some(&rig.token), None).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{path}: {said}");
    }
    let key = rig.send("/api/credentials", json!({ "name": "boardless", "scopes": ["channels:read"] })).await;
    let token = key["token"].as_str().unwrap_or_default().to_string();
    let (status, _) =
        rig.call(Method::GET, &format!("/api/board/items/{id}/file?path=mugs.md"), Some(&token), None).await;
    assert_ne!(status, StatusCode::OK);
}

/// What a person says on the card to the agent.
const ASKED: &str = "@helper what is left here?";

/// A person names an agent on a card, which answers there.
#[derive(Clone)]
struct Named;

impl Scenario for Named {
    const ACTS: usize = 1;

    async fn stage(&self) -> Play {
        let (rig, at) = node_with_stand_ins("api-talkedon").await;
        rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
        rig.send("/api/apply", json!({ "blueprint": "std/board", "project": "shop", "wait": true })).await;
        rig.send("/api/agents", json!({ "name": "helper", "adapter": "critic", "template": "helper" })).await;
        let id = card(&rig, "Sell mugs", "").await;
        let mut play = Play::on(rig, &at).await;
        play.notes.insert("card", id);
        play
    }

    /// Looking first, as a person does: what they said as the daemon went is there.
    async fn act(&self, _: usize, play: &mut Play) {
        let id = play.note("card").to_string();
        if !comments(play, &id).await.iter().any(|said| said[1] == ASKED) {
            say(&play.rig, &id, ASKED).await;
        }
    }

    fn heard(&self, _: usize, _: &Play, event: &Event) -> bool {
        event.topic == "record.commented" && event.data["by"] == "agent:helper"
    }

    /// What it said, and what answering cost the card: one turn, counted once however the daemon was stopped.
    async fn came_to(&self, play: &Play) -> Came {
        let id = play.note("card").to_string();
        let cost = play.rig.read(&format!("/api/board/items/{id}/cost")).await;
        let answering: Vec<Value> = cost["answering"]["turns"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|one| json!([one["agent"], one["does"]]))
            .collect();
        let counted =
            json!([answering, cost["answering"]["spent"]["turns"], cost["spent"]["turns"], cost["rounds"]]);
        Came::default().with("said", json!(comments(play, &id).await)).with("answering", counted)
    }
}

/// Who said what on the card, as its history keeps it.
async fn comments(play: &Play, card: &str) -> Vec<Value> {
    let history = play.rig.read(&format!("/api/records/{card}/history")).await;
    let lines = history["history"].as_array().into_iter().flatten();
    // A person by what they are, since each play has its own accounts.
    let who = |line: &Value| match by(line) {
        person if person.starts_with("user:") => "a person".to_string(),
        other => other.to_string(),
    };
    lines
        .filter(|line| line["topic"] == "record.commented")
        .map(|line| json!([who(line), body(line)]))
        .collect()
}

/// As the comment is said, as the agent's turn is queued, begun and ended,
/// as its answer is said, and as each line of the card's history is written.
fn in_the_asking(place: &Place) -> bool {
    matches!(place.topic.as_str(), "record.commented" | "collection.history")
        || place.topic.starts_with("agent.turn.")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_agent_named_on_a_card_answers_once_wherever_the_daemon_is_stopped_in_the_asking() {
    let found =
        simulate("an agent named on a card", Named, Grain::asked_or(Grain::Where(in_the_asking))).await;
    found.holds();
}

/// The file `tests/suite/told/<name>.txt`, which `text` must be byte for
/// byte, or which is written from it where `WRITE_TOLD` is set: what an
/// agent asked on a card is told of it was written in the code before it
/// was words of `prompts/`, and as they ship they say what was kept then.
fn as_kept(name: &str, text: &str) {
    let at =
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("tests/suite/told/{name}.txt"));
    if std::env::var_os("WRITE_TOLD").is_some() {
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(&at, text).unwrap();
        return;
    }
    let kept = std::fs::read_to_string(&at)
        .unwrap_or_else(|_| panic!("nothing is kept as `{name}`: WRITE_TOLD=1 cargo test -p api writes it"));
    assert!(text == kept, "what was told is not what is kept as `{name}`:\n{text}\n--- kept:\n{kept}");
}

#[tokio::test]
async fn what_an_agent_asked_on_a_card_is_told_of_it_as_the_words_ship_is_what_was_kept() {
    let rig = rig("api-talkedon-kept", &[("echo", &["cat"])]).await;
    rig.send("/api/agents", json!({ "name": "assistant", "adapter": "echo" , "template": "helper" })).await;
    // One with nothing said of it, and one given, labelled, wanted by a day, held to a policy and worked on a branch.
    let bare = card(&rig, "Sell cups", "").await;
    let id = card(&rig, "Sell mugs", "Mugs with the shop's name on them.").await;
    let change = json!({ "labels": ["merch", "blue"], "seats": 2, "assignee": "Ada", "due": "2026-12-24" });
    let (status, changed) =
        rig.call(Method::PATCH, &format!("/api/board/items/{id}"), Some(&rig.token), Some(change)).await;
    assert_eq!(status, StatusCode::OK, "{changed}");
    let dir = rig.node().app.studio.projects.dir_of("shop").unwrap();
    let git = |args: &[&str]| {
        let who = ["-c", "user.name=Ada", "-c", "user.email=ada@example.com"];
        crate::lanes::git(&dir, &[&who[..], args].concat())
    };
    crate::lanes::git(&dir, &["init", "--quiet", "--initial-branch", "main", "."]);
    std::fs::write(dir.join("README.md"), "Shop\n").unwrap();
    git(&["add", "README.md"]);
    git(&["commit", "--quiet", "-m", "A shop"]);
    git(&["switch", "--quiet", "-c", &format!("lane/{id}")]);
    for (file, subject) in [("mugs.md", "Mugs"), ("cups.md", "Cups too")] {
        std::fs::write(dir.join(file), "Blue\n").unwrap();
        git(&["add", file]);
        git(&["commit", "--quiet", "-m", subject]);
    }
    let commits = git(&["log", "--format=%H", "main..HEAD"]);
    git(&["switch", "--quiet", "main"]);
    let mut shown = Vec::new();
    for (card, count) in [(&bare, 2), (&id, 2)] {
        say(&rig, card, "@assistant what is left to decide here?").await;
        let lines = said(&rig, card, count).await;
        let given = body(&lines[1]).to_string();
        let from = given.find("The card ").expect("the card is shown");
        let to = given.find("What was said on it before").expect("and what was said on it");
        let mut text = given[from..to].replace(card.as_str(), "<card>");
        // Whom it is given to, by an account made for this run.
        if let Some((before, after)) = text.split_once("It is given to user:") {
            let rest = after.split_once('.').map_or("", |(_, rest)| rest);
            text = format!("{before}It is given to <ada>.{rest}");
        }
        for commit in commits.lines() {
            // Ten of it where a diff says it, seven in a line of the card's history.
            text = text.replace(&commit[..10], "<commit>").replace(&commit[..7], "<commit>");
        }
        shown.push(text);
    }
    as_kept("card-bare", &shown[0]);
    as_kept("card-worked", &shown[1]);
}
