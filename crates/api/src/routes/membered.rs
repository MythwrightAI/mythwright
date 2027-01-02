//! Everyone on a card, and what each is to do there (a card's Members, `mw
//! board members`): who added it (`author`, which gives them nothing),
//! who it is given to, whoever the fleet has given it to
//! just now (`agents::holding`), the reviewers it names and the seats of its
//! review under way, whoever said something on it, the agents following
//! what is said there, whoever was brought onto it, and whoever else did
//! anything with it (`part`), also one who has left; each marked as which, with their settings for this card (`kernel::members`) and, beside
//! each, what applies and where that comes from: the card's own, their role
//! here's, the board's, or their own.
//!
//! Read by whoever may read the board; changed by whoever may change the
//! card (`studio::Board::set_members`), which says it in the card's history
//! as theirs. What each setting does is done where it applies: who answers
//! on the card (`agents::carded`), what an agent may do to it
//! (`studio::board`), its turns' model and spend (`agents::oncard`), the
//! seats of its review (`deciding::policy`), and who is told what is said
//! on it (`talk::commented`).

use agents::seenon::Seen;
use axum::extract::{Path, Query, State};
use axum::routing::get;
use axum::{Json, Router};
use kernel::members::{self, Member};
use kernel::{Error, Principal};
use serde_json::{Map, Value, json};
use studio::history::Line;

use crate::http::ApiResult;
use crate::state::{App, Auth};

pub fn routes() -> Router<App> {
    Router::new().route("/board/items/{id}/members", get(listed).post(changed))
}

/// Somebody on the card, as the listing gathers them.
struct On {
    actor: String,
    marks: Vec<String>,
}

fn mark(all: &mut Vec<On>, actor: &str, what: &str) {
    let at = match all.iter().position(|one| one.actor == actor) {
        Some(at) => at,
        None => {
            all.push(On { actor: actor.to_string(), marks: Vec::new() });
            all.len() - 1
        }
    };
    if !all[at].marks.iter().any(|one| one == what) {
        all[at].marks.push(what.to_string());
    }
}

/// What a conversation about a card says its agent is doing with it.
fn doing(thread: &str) -> &'static str {
    match thread.split(':').next().unwrap_or_default() {
        "lane" | "contend" => "working",
        "review" | "chain" | "judge" => "reviewing",
        "plan" => "planning",
        _ => "answering",
    }
}

/// What `who` may read of who is on `id`, and what each does there; with
/// `counted`, only how many they are, read without laying out what each
/// does.
async fn listing(app: &App, id: &str, who: &Principal) -> kernel::Result<Value> {
    listed_as(app, id, who, false).await
}

async fn listed_as(app: &App, id: &str, who: &Principal, counted: bool) -> kernel::Result<Value> {
    who.require("board:read")?;
    let card = app.studio.board.get(id).await?;
    app.studio.collections.get(&card.project, studio::board::BOARD).await?.may_read(who)?;
    let named = members::read(&card.card.members);
    let mut all: Vec<On> = Vec::new();
    let history = app.studio.collections.history(id).await.unwrap_or_default();
    // The factory's bot, where what did something was the factory: the card's project's conductor.
    let bot = talk::channels::conductor_actor(&card.project);
    let parts = studio::done::parts(&history);
    if let Some(author) = &parts.author {
        mark(&mut all, author.as_deref().unwrap_or(&bot), "author");
    }
    if let Some(assignee) = card.assignee.as_deref().filter(|one| !one.is_empty()) {
        mark(&mut all, assignee, "assignee");
    }
    let mut seats: Vec<(String, String)> = Vec::new();
    for held in app.agents.on_cards(who).await?.into_iter().filter(|held| held.card == id) {
        let actor = format!("agent:{}", held.slot);
        mark(&mut all, &actor, "holding");
        if doing(&held.thread) == "reviewing" {
            mark(&mut all, &actor, "seated");
            seats.push((actor.clone(), held.thread.clone()));
        }
        if doing(&held.thread) == "answering" {
            mark(&mut all, &actor, "answering");
        }
    }
    for name in members::reviewers(&named) {
        mark(&mut all, &format!("agent:{name}"), "reviewer");
    }
    for line in history.iter().filter(|line| line.topic == studio::records::COMMENTED) {
        let by = line.data.get("by").and_then(Value::as_str).or(line.actor.as_deref()).unwrap_or_default();
        if by.starts_with("user:") || by.starts_with("agent:") {
            mark(&mut all, by, "commented");
        }
    }
    // The bot, where it moved the card or gave it to somebody.
    for did in studio::done::on_card(&history) {
        mark(&mut all, &bot, did);
    }
    let (talk, followed) = app.agents.following(&card).await;
    for name in &talk.following {
        mark(&mut all, &format!("agent:{name}"), "following");
    }
    for member in &named {
        mark(&mut all, &member.actor, "member");
    }
    // And whoever did anything else with it.
    for (actor, _) in &parts.all {
        let actor = actor.as_deref().unwrap_or(&bot);
        if !all.iter().any(|one| one.actor == actor) {
            mark(&mut all, actor, "part");
        }
    }
    if counted {
        return Ok(json!({ "card": id, "count": all.len() }));
    }
    let mut shown = Vec::new();
    for on in &all {
        let member = members::of(&named, &on.actor);
        let mut laid = one(app, &card, on, member, followed.follows, &seats, (&history, who)).await?;
        // Somebody who has left is called what they were as they last did something with it.
        let was =
            parts.all.iter().find(|(actor, _)| actor.as_deref() == Some(&on.actor)).map(|(_, name)| name);
        if let Some(was) = was.filter(|was| laid["known"] == false && !was.is_empty()) {
            laid["name"] = json!(was);
        }
        shown.push(laid);
    }
    // Whoever may change the card may change who is on it.
    let may = who.can("board:write")
        && app.studio.collections.get(&card.project, studio::board::BOARD).await?.may_read(who).is_ok();
    Ok(json!({ "card": id, "members": shown, "may_change": may, "follows": followed.follows }))
}

/// One of those on the card: who, marked as which, with what the card says
/// of them and what applies, as `who` is shown it. An agent they are not
/// shown is laid out as a name nobody has, or, where it is rightly on the
/// card, by what it does there alone (`agents::seenon`): nothing of its
/// program, its model or what it holds.
async fn one(
    app: &App,
    card: &studio::Item,
    on: &On,
    member: Option<&Member>,
    board_follows: bool,
    seats: &[(String, String)],
    (history, who): (&[Line], &Principal),
) -> kernel::Result<Value> {
    let agent = on.actor.strip_prefix("agent:");
    let seen = match agent {
        Some(name) => app.agents.seen_on(name, &card.id, history, who).await?,
        None => Seen::Whole,
    };
    let held = match seen {
        Seen::Nobody => None,
        _ => app.studio.identity.holder(&on.actor).await.ok().flatten(),
    };
    let name = match &held {
        Some(held) => held.name.clone(),
        None => on.actor.split_once(':').map_or(on.actor.as_str(), |(_, name)| name).to_string(),
    };
    let assigned = card.assignee.as_deref() == Some(on.actor.as_str());
    let seated = seats.iter().any(|(actor, _)| *actor == on.actor);
    let role = match (member.and_then(|one| one.role.clone()), assigned, seated) {
        (_, true, _) => json!({ "value": "worker", "from": "assignee" }),
        (Some(role), _, _) => json!({ "value": role, "from": members::FROM_CARD }),
        (None, _, true) => json!({ "value": "reviewer", "from": "fleet" }),
        (None, ..) if on.marks.iter().any(|mark| mark == "holding") => {
            json!({ "value": "worker", "from": "fleet" })
        }
        _ => json!({ "value": null, "from": null }),
    };
    let mut applies = Map::new();
    applies.insert("role".into(), role);
    let mut models = Value::Null;
    if let Some(slot_name) = agent {
        let (follows, from) = members::follows(member, board_follows);
        applies.insert("follows".into(), json!({ "value": follows, "from": from }));
        let holds = held.as_ref().is_some_and(|held| held.can("board:write"));
        let (may, from) = members::may_change(member, holds);
        let may = json!({ "value": if may { "change" } else { "read" }, "from": from, "holds": holds });
        // What it holds is its own: of one they are not shown, only what the card itself says it may do here.
        let said = member.and_then(|one| one.may.as_deref());
        let may = match seen {
            Seen::Here => json!({ "value": said, "from": said.map(|_| members::FROM_CARD), "holds": null }),
            _ => may,
        };
        applies.insert("may".into(), may);
        let slot = match seen {
            Seen::Whole => app.agents.slot(slot_name).await.ok(),
            _ => None,
        };
        let own = slot.as_ref().and_then(|slot| slot.model.clone());
        let (model, from) = match member.and_then(|one| one.model.clone()) {
            Some(model) => (Some(model), members::FROM_CARD),
            None => (own, members::FROM_OWN),
        };
        applies.insert("model".into(), json!({ "value": model, "from": from }));
        if let Some(slot) = &slot
            && app.agents.knows_models(&slot.adapter)
        {
            let offered = app.agents.models(&slot.adapter, false).await.unwrap_or_default();
            models = json!(
                offered.iter().map(|one| json!({ "id": one.id, "label": one.label })).collect::<Vec<_>>()
            );
        }
        let (turns, cost) = app.agents.spent_on(slot_name, &card.id).await.unwrap_or((0, 0.0));
        let stops = members::spent(member, turns, cost);
        applies.insert(
            "spend".into(),
            json!({
                "turns": member.and_then(|one| one.turns), "cost": member.and_then(|one| one.cost),
                "had": turns, "spent": cost, "stopped": stops,
            }),
        );
        applies.insert("program".into(), json!(slot.as_ref().map(|slot| slot.adapter.clone())));
    } else if !matches!(talk::channels::kind_of(&on.actor), "bot" | "council" | "conductor") {
        let (notify, from) = members::notify(member);
        applies.insert("notify".into(), json!({ "value": notify, "from": from }));
    }
    Ok(json!({
        "actor": on.actor,
        "name": name,
        // Whether there is such a person or agent still.
        "known": held.is_some() || !(on.actor.starts_with("user:") || on.actor.starts_with("agent:")),
        "kind": match talk::channels::kind_of(&on.actor) { kind @ ("agent" | "bot" | "council" | "conductor") => kind, _ => "person" },
        "marks": on.marks,
        "own": member.map(Member::settings).unwrap_or_default(),
        "applies": applies,
        "models": models,
    }))
}

/// What an agent answering on a card its Members set to read and comment
/// only is refused as it adds a card: one split off it is a change of it,
/// and it may not change it.
pub(crate) async fn may_split(app: &App, who: &Principal) -> kernel::Result<()> {
    if who.kind != kernel::PrincipalKind::Agent {
        return Ok(());
    }
    let Some(card) = app.agents.card_in_hand(&who.id).await else { return Ok(()) };
    let on = app.agents.members_of(&card).await;
    match members::may_change(members::of(&on, &who.actor()), true).0 {
        true => Ok(()),
        false => Err(Error::denied(format!(
            "{} is answering on {card}, which its Members set it only to read and comment on: it adds no card              split off it; whoever may change the card can, or can let it there",
            who.id
        ))),
    }
}

#[derive(serde::Deserialize)]
struct Counted {
    #[serde(default)]
    count: bool,
}

async fn listed(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Query(asked): Query<Counted>,
) -> ApiResult<Json<Value>> {
    Ok(Json(listed_as(&app, &id, &who, asked.count).await?))
}

/// Brings somebody onto the card (`who`, by name, handle, email or actor),
/// changes what they do there (`set`, each setting by its name, nothing to
/// leave one unsaid), or takes them off it (`remove`).
async fn changed(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let word = body.get("who").and_then(Value::as_str).unwrap_or_default().trim().to_string();
    if word.is_empty() {
        return Err(
            Error::invalid("say who: an agent by its name, or a person by their handle or email").into()
        );
    }
    let actor = app.agents.somebody(&word, &who).await?;
    let card = app.studio.board.get(&id).await?;
    let on = members::read(&card.card.members);
    let taken = body.get("remove").and_then(Value::as_bool).unwrap_or(false);
    // Brought on, it is somebody there is: an agent whoever asks is shown, or a person with an account.
    if !taken && members::of(&on, &actor).is_none() {
        let there = match actor.split_once(':') {
            Some(("agent", name)) => app.agents.find_for(name, &who).await?.is_some(),
            Some(("user", account)) => app.studio.identity.account(account).await.is_ok(),
            _ => false,
        };
        if !there {
            return Err(Error::invalid(format!("`{word}` is nobody here who can be on a card")).into());
        }
    }
    let set = body.get("set").and_then(Value::as_object).cloned().unwrap_or_default();
    // A model is one its program offers, where its package has said which: said only of an agent they are shown.
    if let (Some(model), Some(name)) = (
        set.get("model").and_then(Value::as_str).filter(|model| !model.is_empty()),
        actor.strip_prefix("agent:"),
    ) && let Ok(slot) = app.agents.slot_for(name, &who).await
        && app.agents.knows_models(&slot.adapter)
    {
        let offered = app.agents.models(&slot.adapter, false).await?;
        if !offered.is_empty() && !offered.iter().any(|one| one.id == model) {
            let ids: Vec<&str> = offered.iter().map(|one| one.id.as_str()).collect();
            return Err(Error::invalid(format!(
                "`{model}` is not a model {name}'s program offers; it offers {}",
                ids.join(", ")
            ))
            .into());
        }
    }
    let name = match app.studio.identity.holder(&actor).await.ok().flatten() {
        Some(held) => held.name,
        None => actor.split_once(':').map_or(actor.as_str(), |(_, name)| name).to_string(),
    };
    let change = studio::Membered { actor, name, set, taken };
    app.studio.board.set_members(&id, change, &who).await?;
    Ok(Json(listing(&app, &id, &who).await?))
}
