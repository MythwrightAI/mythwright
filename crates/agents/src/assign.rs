//! A card a board's rule takes, given to an agent by the factory's bot:
//! the card's assignee set to whom the rule says (`deciding::rules`),
//! said in its history as the bot's, by the rule (`assigned it to
//! shop-worker-1 · by the rule for Ready`), and the agent told where it has
//! a box to be told in (an agent the factory does not start). The agent
//! the factory starts is told by the turn on the card it is then given,
//! which goes to whoever the card names.
//!
//! Who is chosen is chosen and kept as one thing, under the lock work is
//! chosen under (`Agents::choosing`): two cards taken at once would both
//! find the same agent with nothing in hand, the first not having been
//! given its turn yet. So a card given here is counted as in its agent's
//! hand until that agent is given a turn on it (`promised`), or for a
//! while at most, should no turn ever come of it.

use behaviour::ActionSpec;
use behaviour::ValueType as T;
use deciding::rules::{Choosing, Chosen, assigned_words, chosen};
use kernel::Fields;
use runner::{ActionCx, ActionError, ActionResult, Registry};
use serde_json::{Map, Value, json};
use studio::board::{Changes, Through};

use crate::actions::{add, listed, text};
use crate::{Agents, Candidate, Order, Slot};

/// How long a card given here counts as in its agent's hand with no turn
/// on it, in milliseconds: a round asks its agent within moments of the
/// card being given, unless its place could not be made.
const PROMISED_FOR: i64 = 120_000;

impl Agents {
    /// Counts `card` as in `slot`'s hand until a turn on it is given.
    fn promise(&self, card: &str, slot: &str) {
        let now = self.inner.journal.now_ms();
        self.inner.promised.lock().expect("agents lock").insert(card.to_string(), (slot.to_string(), now));
    }

    /// A turn on a card was given to `slot`: the card is in its hand now
    /// as that turn, and no longer as promised.
    /// Whichever agent it is given to: a row of the card's list may name
    /// another for its work than the one it was given to.
    pub(crate) fn kept_promise(&self, thread: &str, _slot: &str) {
        let Some(card) = crate::holding::card_in(thread) else { return };
        self.inner.promised.lock().expect("agents lock").remove(card);
    }

    /// How many cards each agent was given here and has no turn on yet.
    fn promised(&self) -> std::collections::HashMap<String, usize> {
        let now = self.inner.journal.now_ms();
        let mut promised = self.inner.promised.lock().expect("agents lock");
        promised.retain(|_, (_, at)| now - *at < PROMISED_FOR);
        let mut counted = std::collections::HashMap::new();
        for (slot, _) in promised.values() {
            *counted.entry(slot.clone()).or_default() += 1;
        }
        counted
    }
}

pub(crate) fn register(registry: &mut Registry, agents: &Agents) {
    add(
        registry,
        agents,
        ActionSpec::new(
            "agent.assign",
            "Give a card a board's rule takes to the agent the rule says, as its assignee: said in the card's \
             history as the factory's bot's doing, by the rule, and told to the agent where it has a box.",
        )
        .required("id", T::String, "the card")
        .required("column", T::String, "the column whose rule takes it, for the words its history says it in")
        .arg("role", T::String, "the rule's role")
        .arg("pick", T::String, "how the rule orders those of its role who are equally free (`picks`)")
        .arg("gives", T::String, "who the rule gives a card to (`gives`): `role`, `labels`, `members`, `least` or `person`")
        .arg("gives_to", T::List, "with `gives: labels`: each line what a card fits and whom (`ui=shop-worker-2`, `kind:bug=role:fixer`)")
        .arg("thread", T::String, "the card's conversation where it is worked: whoever it was held with has every round of it")
        .arg("to", T::String, "the agent it is given to, by name, whoever the rule would choose: the one that did its work, where something else named that one for it")
        .capability("board:write")
        .capability("agents:write")
        .output("came", "how it was chosen: `had`, it was given to an agent already, and nothing was written; `held`, `named`, `among` or `role`, it is given now; `nobody`, nobody of the role could take it")
        .output("agent", "the agent it is given to, where it is")
        .output("given", "whether it was given now")
        .output("meant", "whether the rule could give it to that agent, of its role or named by a line of it")
        .output("role", "that agent's role: a rule's line may name an agent of another role than the rule's, whose role the card's work is then asked of")
        .idempotent(),
        assign,
    );
}

async fn assign(agents: Agents, cx: ActionCx, args: Fields) -> ActionResult {
    let id = text(&args, "id").unwrap_or_default();
    let card = agents.inner.studio.board.get(&id).await?;
    let role = text(&args, "role").unwrap_or_default();
    let project = card.project.clone();
    let holder = match text(&args, "thread") {
        Some(thread) => agents.holding(&thread).await?,
        None => None,
    };
    let holder = holder.filter(|slot| slot.role == role && slot.project.as_deref() == Some(&project));
    let asked = Choosing {
        gives: text(&args, "gives").unwrap_or_default(),
        gives_to: listed(&args, "gives_to").unwrap_or_default(),
        role: role.clone(),
        picks: text(&args, "pick").unwrap_or_default(),
        labels: card.labels.clone(),
        kind: kind_of(&agents, &card.more).await,
        members: card.members.clone(),
        assignee: card.assignee.clone().unwrap_or_default(),
        holder: holder.map(|slot| slot.name).unwrap_or_default(),
    };
    let came = match text(&args, "to") {
        Some(to) => Chosen::Named(to),
        None => chosen(&asked).map_err(ActionError::new)?,
    };
    // What the rule for who work goes to is told of the card, as a turn tells it.
    let about = json!({ "card": id, "title": card.title, "labels": card.labels });
    let lines = deciding::rules::gives_to(&asked.gives_to).map_err(ActionError::new)?;
    // Whether the rule could give it to `slot`: one of its role, or one a
    // line of it names, by name or by role. A round is then asked of that
    // agent by name, whatever its role.
    let meant = |slot: &Slot| {
        slot.role == role
            || lines.iter().any(|line| match &line.to {
                deciding::rules::Whom::Agent(name) => *name == slot.name,
                deciding::rules::Whom::Role(of) => *of == slot.role,
            })
    };
    if let Chosen::Had(name) = &came {
        let slot = agents.find(name).await?;
        let meant = slot.as_ref().is_some_and(|slot| meant(slot) && ours(&agents, slot, &project));
        let role = slot.map(|slot| slot.role).unwrap_or_default();
        return Ok(json!({ "came": "had", "agent": name, "given": false, "meant": meant, "role": role }));
    }
    // Chosen and kept as one, as work is.
    let choosing = agents.inner.choosing.lock().await;
    let slot = match &came {
        Chosen::Had(_) => None,
        Chosen::Held(name) | Chosen::Named(name) => agents
            .find(name)
            .await?
            .filter(|slot| slot.active && !slot.leaving && ours(&agents, slot, &project)),
        Chosen::Among(names) => {
            let could =
                freest(&agents, &project, &role, Order::named(&asked.picks).unwrap_or(Order::First)).await?;
            match could.iter().find(|one| names.contains(&one.slot.name)) {
                Some(one) => Some(one.slot.clone()),
                None => of_role(&agents, &cx, (&project, &role, &asked.picks), &about).await?,
            }
        }
        Chosen::Role { role, picks } => of_role(&agents, &cx, (&project, role, picks), &about).await?,
    };
    let Some(slot) = slot else {
        drop(choosing);
        return Ok(json!({ "came": "nobody", "agent": "", "given": false, "meant": false }));
    };
    agents.promise(&id, &slot.name);
    drop(choosing);
    let column = text(&args, "column").unwrap_or_default();
    let words = assigned_words(&slot.name, &column);
    let mut said = Map::new();
    said.insert(kernel::became::WORDED.into(), json!({ "assignee": words }));
    let changes =
        Changes { assignee: Some(Some(format!("agent:{}", slot.name))), said, ..Changes::default() };
    let through = Through {
        behaviour: kernel::worded::bare(cx.behaviour()).to_string(),
        source: cx.source(),
        doing: Some(cx.doing().to_string()),
        ..Default::default()
    };
    agents.inner.studio.board.update_through(&id, changes, cx.principal(), Some(&through)).await?;
    tell(&agents, &cx, &slot, &card, &column).await;
    Ok(
        json!({ "came": came.word(), "agent": slot.name, "given": true, "meant": meant(&slot), "role": slot.role }),
    )
}

/// Whether an agent may be given a card of `project`: one of its own; or
/// one that is no project's where it can work in the card's folder, which
/// one this factory starts does only where it works where it is asked
/// (`crate::placed`), and one it does not start does wherever its program is.
fn ours(agents: &Agents, slot: &Slot, project: &str) -> bool {
    match slot.project.as_deref() {
        Some(of) => of == project,
        None => slot.external() || agents.can_work_in(slot, project),
    }
}

/// The card's kind as a rule's line names one: the word a kind of the
/// board ships as, else what it is called, in small letters; or what the
/// card says, where that names no kind.
async fn kind_of(agents: &Agents, more: &Map<String, Value>) -> String {
    let Some(kind) = more.get("kind").and_then(Value::as_str).filter(|kind| !kind.is_empty()) else {
        return String::new();
    };
    match agents.inner.studio.collections.record(kind).await {
        Ok((_, record)) => {
            let said =
                |name: &str| record.data.get(name).and_then(Value::as_str).unwrap_or_default().to_string();
            let word = if said("shipped").is_empty() { said("title") } else { said("shipped") };
            word.to_lowercase()
        }
        Err(_) => kind.to_lowercase(),
    }
}

/// Those of `role` in `project` who could take a card, the freest first:
/// what they have in hand, with what was given here and has no turn yet.
async fn freest(agents: &Agents, project: &str, role: &str, order: Order) -> kernel::Result<Vec<Candidate>> {
    let mut could = agents.could_take(Some(project), Some(role), &[], order).await?;
    could.retain(|one| ours(agents, &one.slot, project));
    let promised = agents.promised();
    let load = |one: &Candidate| one.in_hand + promised.get(&one.slot.name).copied().unwrap_or(0);
    // Stable: among equals, as `order` put them.
    could.sort_by_key(|one| (one.slot.project.as_deref() != Some(project), load(one)));
    Ok(could)
}

/// The first free agent of `role`, as the rule for who work goes to says
/// (`std/dispatch`, or the factory's `dispatch`), else as `picks` orders.
async fn of_role(
    agents: &Agents,
    cx: &ActionCx,
    (project, role, picks): (&str, &str, &str),
    about: &Value,
) -> Result<Option<Slot>, ActionError> {
    let order = Order::named(picks)?;
    let could = freest(agents, project, role, order).await?;
    let mut asked = Fields::new();
    asked.insert("pick".into(), json!(picks));
    asked.insert("about".into(), about.clone());
    Ok(crate::chosen::dispatched(cx, &asked, Some(role), could).await)
}

/// Tells the agent it was given the card, where it has a box: an agent the
/// factory starts has none, and is told by its turn on the card.
async fn tell(agents: &Agents, cx: &ActionCx, slot: &Slot, card: &studio::board::Item, column: &str) {
    if !slot.external() {
        return;
    }
    let asked = studio::telling::Telling {
        to: vec![format!("agent:{}", slot.name)],
        says: format!(
            "{} was given to you by the rule for {}: {}",
            card.id,
            deciding::rules::called(column),
            card.title
        ),
        why: "assigned".into(),
        about: card.id.clone(),
        place: String::new(),
        said_by: format!("{} {} {}", cx.run(), cx.step(), cx.doing()),
        parts: Vec::new(),
        agent: String::new(),
        bell: None,
    };
    if let Err(why) = agents.inner.studio.channels.tell(cx.principal(), asked).await {
        cx.log('e', &format!("{} could not be told it was given {}: {why}", slot.name, card.id));
    }
}
