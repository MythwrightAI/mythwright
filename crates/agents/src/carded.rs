//! An agent talked with on a card, in what is said on it: named in a
//! comment, or following the card's comments since it was
//! (`kernel::talked` says who is asked and who follows). It is given the
//! card as its context (what it says and holds, where it stands, what
//! happened to it, what was said on it, and what its work changed where
//! it has a branch) in words that ship (`std/prompts/card.md`) or a
//! project's own (`prompts/card.md`), and what it answers is said on the
//! card as a comment by it, in the thread of the one that asked it: under
//! that one where it answers nothing, else under what its thread begins
//! with. Who is asked by a reply is read from that thread's conversation
//! (`kernel::talked::heard`), so following, handing on and the rule
//! against agents asking each other in a ring hold for each thread. A
//! person's reply to what an agent said asks it as naming it would (card
//! 1169).
//!
//! A turn on a card is a turn as any message's is (`kind: message`), with
//! no channel: its conversation is the card's (`card:<card>`), and what it
//! answers is the comment it was asked by (`<card>#<the number it was
//! said at>`), which is what tells one asking from the next however often
//! the comment is heard. An agent is asked only where it may read the
//! card, and only by whoever opens every project it opens (decision 0012,
//! `crate::askedby`) and holds what it holds (`external::may_give`): it
//! answers with what it reads itself, naming one gives it work, and nobody
//! gets by an agent what they may not read or do not hold. Whoever asks is
//! whoever the comment's words are looked up as, whether they name it, reply
//! to it or go on in the card's conversation. What it does to the card it
//! does with its own credential, as itself, and each change is said in the
//! card's history as its own.

use behaviour::Labels;
use kernel::talked::{Follows, Placed, Said, Speaker, Talk, says_stop, talk_as};
use kernel::{Event, Principal, PrincipalKind};
use runner::ProcessFilter;
use serde_json::{Map, Value, json};
use studio::models::POLICY;
use studio::records::Saying;

use crate::together::Answer;
use crate::{Agents, Slot, TurnInfo, TurnRequest, prompts};

/// What a card's conversation is called, before the card's id.
pub const THREAD: &str = deciding::spent::ANSWERING;

/// The behaviour whose settings say whether an agent follows a card it
/// was named on (`follows`), and which column a card is finished in
/// (`done`): what the cards of a board can do beyond being moved.
pub const CARDS: &str = "std/cards";

/// What the words an agent is asked on a card in are called among what
/// ships; a project's own are called the same without `std/`
/// (`prompts/card.md`), and are read first.
const SHIPPED: &str = "std/prompts/card.md";

/// How many lines of what happened to a card an agent is shown, and how
/// many of its comments, the newest of them, where its board's `std/cards`
/// says nothing (`history`, `comments`).
const HAPPENED: usize = 30;
const SAID: usize = 40;

/// The card a turn was asked on, and the comment it answers: from what it
/// answers (`<card>#<number>`).
pub(crate) fn card_of(turn: &TurnInfo) -> Option<(String, u64)> {
    if !turn.thread.starts_with(THREAD) || turn.channel.is_some() {
        return None;
    }
    let (card, seq) = turn.reply_to.as_deref()?.rsplit_once('#')?;
    Some((card.to_string(), seq.parse().ok()?))
}

/// Whether an event is something said on a card of a project's board.
fn of_a_card(event: &Event) -> bool {
    let project = event.data.get("project").and_then(Value::as_str).unwrap_or_default();
    !project.is_empty()
        && project != kernel::place::FACTORY
        && event.data.get("collection").and_then(Value::as_str) == Some(studio::board::BOARD)
}

/// One comment of a card, as it is shown and as the rules read it.
#[derive(Clone, Debug)]
pub(crate) struct Comment {
    pub seq: u64,
    /// Who said it, as the journal names them.
    pub by: String,
    /// Who said it, by name.
    pub who: String,
    /// Whoever its words are looked up as: who said it, or, of a behaviour's step, who that runs as.
    writer: String,
    /// The agents its words name that its writer is not shown, which name nobody ([`Agents::names_nobody`]).
    unshown: Vec<String>,
    pub body: String,
    /// Said through a behaviour's step.
    pub through: bool,
    /// What it answers, where it is a reply: the number that was said at.
    pub parent: Option<u64>,
    /// The agents a behaviour's step named, saying it for the agent whose
    /// words it is, to ask them (`record.ask` with `naming`).
    pub naming: Vec<String>,
    /// Whom it asked as it was said, and whether it said to stop, where it
    /// was changed since.
    pub as_said: Option<(Vec<String>, bool)>,
    /// Whether words of it were removed, and whether it was deleted.
    pub removed: bool,
    pub gone: bool,
}

impl Comment {
    fn of(seq: u64, data: &Value, actor: Option<&str>, who: String) -> Comment {
        let text = |key: &str| data.get(key).and_then(Value::as_str).unwrap_or_default().to_string();
        let by =
            Some(text("by")).filter(|by| !by.is_empty()).or(actor.map(str::to_string)).unwrap_or_default();
        let parent = data.get(studio::PARENT).and_then(Value::as_u64);
        let naming = match data.get(studio::records::NAMING) {
            Some(Value::Array(names)) => names.iter().filter_map(Value::as_str).map(str::to_string).collect(),
            _ => Vec::new(),
        };
        let as_said = data.get(kernel::talked::AS_SAID).map(|said| {
            let agents = said["agents"].as_array().into_iter().flatten();
            (agents.filter_map(Value::as_str).map(str::to_string).collect(), said["stop"] == true)
        });
        let (removed, gone) =
            (kernel::talked::removed(data), data.get(kernel::talked::GONE).is_some_and(|gone| gone == true));
        let through = !text("through").is_empty();
        let writer = actor.filter(|_| through).map_or_else(|| by.clone(), str::to_string);
        let (body, unshown) = (text("body"), Vec::new());
        Comment { seq, by, who, writer, unshown, body, through, parent, naming, as_said, removed, gone }
    }

    /// Every name its words say, as they were first said.
    fn names(&self) -> Vec<String> {
        match (self.speaker(), &self.as_said) {
            (Speaker::Asking(_), _) => self.naming.clone(),
            (_, Some((agents, _))) => agents.clone(),
            _ => studio::channels::mentions(&self.body),
        }
    }

    fn person(&self) -> bool {
        Speaker::of(&self.by, self.through) == Speaker::Person
    }

    /// Who said it, as the rules read it: what a behaviour's step said for
    /// an agent, naming whom it asks, is that agent asking them.
    fn speaker(&self) -> Speaker {
        match self.by.strip_prefix("agent:") {
            Some(name) if self.through && !self.naming.is_empty() => Speaker::Asking(name.to_string()),
            _ => Speaker::of(&self.by, self.through),
        }
    }

    /// How the rules read it, `replied` being who said what it replies
    /// to: a person's reply to an agent asks that agent as naming it would
    /// (card 1169), credited to them; an agent's names only whom it names,
    /// so that two agents answering one another's comments go no further.
    fn said(&self, can_be_asked: &[String], replied: Option<&str>) -> Said {
        let mut named = self.names();
        named.retain(|name| can_be_asked.contains(name) && !self.unshown.contains(name));
        let to = replied.and_then(|by| by.strip_prefix("agent:")).filter(|_| self.person());
        if let Some(to) = to.filter(|to| can_be_asked.iter().any(|one| one == to))
            && !named.iter().any(|one| one == to)
        {
            named.push(to.to_string());
        }
        Said {
            by: self.speaker(),
            named,
            stop: self.as_said.as_ref().map_or_else(|| says_stop(&self.body), |(_, stop)| *stop),
        }
    }
}

/// How the rules read the comment `at` of `said` (oldest first), with who
/// said what it replies to.
fn read_at(said: &[Comment], at: usize, can_be_asked: &[String]) -> Said {
    let one = &said[at];
    let replied = one.parent.and_then(|parent| said.iter().find(|other| other.seq == parent));
    one.said(can_be_asked, replied.map(|other| other.by.as_str()))
}

/// Where each of `said` (oldest first) is as threads go.
fn placed(said: &[Comment]) -> Vec<Placed> {
    let answers: Vec<(u64, Option<u64>)> = said.iter().map(|one| (one.seq, one.parent)).collect();
    let tops = kernel::talked::tops(&answers);
    said.iter().zip(tops).map(|(one, top)| Placed { seq: one.seq, top, person: one.person() }).collect()
}

/// What a project's board says of agents talked with on its cards.
#[derive(Clone, Debug)]
pub struct Followed {
    /// Whether an agent named on a card follows its comments after.
    pub follows: bool,
    /// The column a card is finished in.
    pub done: String,
    /// How many lines of what happened to a card, and of its comments, an
    /// agent asked on it is shown.
    pub history: usize,
    pub comments: usize,
}

impl Agents {
    /// Put a worker's earlier answer on its card before the step fails.
    /// Said through the step with nobody named, it neither answers a
    /// question nor asks another agent, even when the words contain @names.
    pub(crate) async fn before_failure(&self, cx: &runner::ActionCx, turn: &TurnInfo) -> kernel::Result<()> {
        use deciding::chosen::{decision, without_decision};
        use deciding::spent::{Does, card_in, does};

        let Some(card) = card_in(&turn.thread) else { return Ok(()) };
        if turn.kind != "task" || turn.kept.is_some() || does(&turn.thread, card) != Some(Does::Works) {
            return Ok(());
        }
        let studio = &self.inner.studio;
        let project = studio.board.get(card).await?.project;
        if cx.project() != Some(project.as_str()) {
            return Ok(());
        }
        let once = format!("failed turn {}", turn.id);
        if studio.records.once_at(card, &once).await?.is_some()
            || studio.left(cx, (&project, None), studio::records::COMMENTED).await?.is_some()
        {
            return Ok(());
        }
        let mut body = "Answered before its turn failed:".to_string();
        let words = without_decision(&turn.reply, &turn.options);
        if !words.is_empty() {
            body.push_str("\n\n");
            body.push_str(&words);
        }
        if let Some(choice) = decision(&turn.reply, &turn.options) {
            body.push_str(&format!("\n\nIt had chosen: {choice}."));
        }
        let through = studio::board::Through {
            behaviour: kernel::worded::bare(cx.behaviour()).to_string(),
            source: cx.source(),
            doing: Some(cx.doing().to_string()),
            decided: Some(format!("agent:{}", turn.slot)),
            ..Default::default()
        };
        let saying = Saying { once: Some(&once), ..Saying::plain(&body) };
        studio.records.say_on(card, saying, cx.principal(), Some(&through)).await?;
        Ok(())
    }

    /// Decides which agents, if any, something said on a card is for, and
    /// queues a turn for each; says on the card why one named is not asked.
    pub(crate) async fn carded(&self, event: &Event) {
        if !of_a_card(event) {
            return;
        }
        let id = event.data.get("id").and_then(Value::as_str).unwrap_or_default().to_string();
        let mut newest = Comment::of(event.seq, &event.data, event.source.actor.as_deref(), String::new());
        // What the factory says asks nobody: worked out before anything is
        // read, since most of what is said on cards is that. So does an
        // agent's, or the conductor's, that names nobody.
        let speaker = newest.speaker();
        let names_somebody = !studio::channels::mentions(&newest.body).is_empty();
        if speaker == Speaker::Factory
            || (matches!(speaker, Speaker::Agent(_) | Speaker::Conductor) && !names_somebody)
        {
            return;
        }
        let Ok(card) = self.inner.studio.board.get(&id).await else { return };
        let Ok(slots) = self.slots().await else { return };
        let up: Vec<&Slot> =
            slots.iter().filter(|slot| slot.active && !slot.leaving && !slot.external()).collect();
        let names: Vec<String> = up.iter().map(|slot| slot.name.clone()).collect();
        let saying = crate::named::Named {
            by: newest.by.clone(),
            from: "card",
            place: format!("record:{}/{}/{id}", card.project, studio::board::BOARD),
            article: None,
            at: format!("{id}#{}", event.seq),
            words: newest.body.clone(),
            said: event.seq,
            said_in: Some(card.project.clone()),
            project: Some(card.project.clone()),
            workspace: None,
            takes: event.source.takes.clone(),
        };
        let said = self.comments(&id, &card.project, event.seq).await;
        let mut all = said.clone();
        all.push(newest.clone());
        self.names_nobody(&id, &mut all, &slots).await;
        // One a person names that is not up to be asked is said so, and why (card 1245).
        if speaker == Speaker::Person {
            let unshown = all.last().map(|newest| newest.unshown.clone()).unwrap_or_default();
            let shown: Vec<Slot> =
                slots.iter().filter(|slot| !unshown.contains(&slot.name)).cloned().collect();
            self.named_not_up(&shown, &saying).await;
        }
        let followed = self.followed(&card.project).await;
        // What the newest is heard with: the card's conversation, or its thread's.
        let placed = placed(&all);
        let under = placed.last().map_or(event.seq, |newest| newest.top);
        let read: Vec<Said> =
            kernel::talked::heard(&placed).into_iter().map(|at| read_at(&all, at, &names)).collect();
        // What the card's Members say of each of its agents, over what its board says.
        let on = kernel::members::read(&card.card.members);
        let follows = Follows { board: followed.follows, own: kernel::members::following(&on) };
        let came = talk_as(&read, &follows, card.status == followed.done);
        // Told to stop by words, one its Members set to follow is set not to, there and then.
        if speaker == Speaker::Person && !came.stopped.is_empty() {
            self.stopped_on(&id, &newest.by, &came.stopped, &on).await;
        }
        if came.asked.is_empty() {
            return;
        }
        let asked = (event.seq, under);
        // A worker asking its card's lead asks it on the leave of whoever
        // the step that says it runs as: the fleet's, which gave it the work.
        // The conductor asks on that leave as far as its blueprint holds it.
        let asker = match speaker {
            Speaker::Conductor => self.conducting(event, &card.project).await,
            Speaker::Asking(_) => self.holder_of(event.source.actor.as_deref().unwrap_or_default()).await,
            _ => self.holder_of(&newest.by).await,
        };
        let Some(asker) = asker else { return };
        if speaker == Speaker::Conductor {
            newest.who = asker.name.clone();
        }
        let reply_to = format!("{id}#{}", event.seq);
        let mut prompt: Option<Map<String, Value>> = None;
        let began = self.inner.journal.now_ms();
        for name in &came.asked {
            // Heard a second time (after a restart), it starts no second turn.
            if self.has_turn_for(name, &reply_to).await {
                continue;
            }
            let Some(slot) = up.iter().find(|slot| slot.name == *name) else { continue };
            // Past what its Members allow it here, it is asked nothing, and that is said once.
            if let Some((_, why)) = self.stops_on(name, &format!("{THREAD}{id}")).await {
                self.say_stopped(&id, &why).await;
                self.say_not_asked(&saying, slot, &why).await;
                continue;
            }
            let agent = self.holding_now(slot).await;
            if let Some(mut why) = self.not_asked(&card.project, (slot, &agent), &asker).await {
                let note = format!("{name} was not asked: {why}");
                // Once on a card for the same asker and the same reason, however often they write there.
                let once = format!("{}: {note}", asker.actor());
                let records = &self.inner.studio.records;
                if !matches!(records.once_at(&id, &once).await, Ok(Some(_))) {
                    let saying = Saying { parent: Some(under), once: Some(&once), ..Saying::plain(&note) };
                    let noted = records.say_on(&id, saying, &Principal::system(), None).await;
                    why = self.why_said(name, began, &why, noted);
                }
                self.say_not_asked(&saying, slot, &why).await;
                continue;
            }
            let mut shown = match &prompt {
                Some(shown) => shown.clone(),
                None => {
                    let shown = self.shown_on(&card, &said, &newest, (&came, &followed)).await;
                    prompt = Some(shown.clone());
                    shown
                }
            };
            if let Some(context) = self.inner.studio.records.log_context(&id, &event.data, &agent).await {
                shown.insert("newest".into(), Value::String(format!("{}\n\n{context}", newest.body)));
            }
            let only = !kernel::members::may_change(kernel::members::of(&on, &agent.actor()), true).0;
            let words = match self.words_for(&card.project, (&agent, only), &asker, &came, shown) {
                Ok(words) => words,
                Err(why) => {
                    let note = format!("{name} was not asked: {why}");
                    let noted = self.say_on_card_once(&id, asked, &Principal::system(), &note, true).await;
                    let why = self.why_said(name, began, &why, noted);
                    self.say_not_asked(&saying, slot, &why).await;
                    continue;
                }
            };
            let request = TurnRequest {
                slot: name.clone(),
                kind: "message".into(),
                thread: format!("{THREAD}{id}"),
                prompt: words,
                channel: None,
                reply_to: Some(reply_to.clone()),
                options: Vec::new(),
                labels: Labels::from([("card".to_string(), id.clone())]),
                cwd: None,
                hidden: Vec::new(),
                again: None,
                most: None,
                until: None,
                asking: None,
                asked_by: None,
                place: Some(card.project.clone()),
                person: crate::projectheld::a_persons(&asker.actor()),
            };
            if let Err(refused) = self.enqueue_named(request, &saying).await {
                let note = format!("{name} was not asked: {}", refused.message);
                let noted = self.say_on_card_once(&id, asked, &Principal::system(), &note, true).await;
                let why = self.why_said(name, began, &refused.message, noted);
                self.say_not_asked(&saying, slot, &why).await;
            }
        }
    }

    /// Says of each of `said`, the comments of `card`, which agents its words name that its writer is not shown, each a
    /// name nobody has to them (`crate::found`).
    async fn names_nobody(&self, card: &str, said: &mut [Comment], slots: &[Slot]) {
        // What a step says in an agent's name is no doing of the agent's (`studio::done::there`).
        let itself = said.iter().filter(|one| !one.through);
        let speakers: Vec<String> = itself.map(|one| one.by.clone()).collect();
        let speakers: Vec<&str> = speakers.iter().map(String::as_str).collect();
        // Read once for them all, where one of them needs it.
        let history = Default::default();
        for one in said {
            let (names, writer) = (one.names(), one.writer.as_str());
            one.unshown = self.unshown_on((card, &history), slots, (&names, writer), &speakers).await;
        }
    }

    /// Why `slot` was not asked, as `agent.named` says it: `why`, and where the note of it could not be `said` on the
    /// card, that too, since nobody reads it there (card 1948). Counted as an answer that could not be said is.
    fn why_said<T>(&self, slot: &str, began: i64, why: &str, said: kernel::Result<T>) -> String {
        let Err(unsaid) = said else { return why.to_string() };
        self.counted(slot, began, false);
        let (why, unsaid) = (why.trim_end_matches('.'), unsaid.message.trim_end_matches('.').to_string());
        format!("{why}. The card does not say so, since that could not be written on it: {unsaid}")
    }

    /// Whoever an actor is now, where it is anybody.
    async fn holder_of(&self, actor: &str) -> Option<Principal> {
        self.inner.studio.identity.holder(actor).await.ok().flatten()
    }

    /// On whose leave the conductor asks the agents named in what a
    /// behaviour's step said on a card of `project` (decision 0024): the
    /// leave the step acts on, of whoever it runs as as they hold it now (a
    /// conductor's own, where one applied it), no further than its blueprint
    /// holds, which is all a step may use (`runs::ran::permit`); so it starts
    /// by naming no agent it could not start otherwise. Credited to the
    /// project's conductor. Nobody, where the step or its blueprint cannot be
    /// read: then it asks nobody.
    async fn conducting(&self, event: &Event, project: &str) -> Option<Principal> {
        let actor = event.source.actor.as_deref().unwrap_or_default();
        let held = match actor.strip_prefix("conductor:") {
            Some(place) => Principal::conductor((place != kernel::place::FACTORY).then_some(place)),
            None => self.holder_of(actor).await?,
        };
        let engine = self.inner.engine.get().and_then(runner::Downgraded::upgrade)?;
        let info = engine.process(event.source.instance.as_deref()?).await.ok()?;
        let listed = match engine.behaviour_checked(&info.source) {
            Some(Ok(shape)) => shape.permissions.unwrap_or_default(),
            _ => Vec::new(),
        };
        let scopes = listed.into_iter().filter(|scope| held.can(scope)).collect();
        Some(Principal { scopes, name: Principal::conductor(Some(project)).name, ..held })
    }

    /// What `slot` holds now, its groups with it: what it acts with.
    async fn holding_now(&self, slot: &Slot) -> Principal {
        let actor = format!("agent:{}", slot.name);
        match self.inner.studio.identity.holder(&actor).await {
            Ok(Some(held)) => Principal { scopes: held.scopes, ..self.principal_of(slot) },
            _ => self.principal_of(slot),
        }
    }

    /// Why `slot`'s agent, holding what `agent` does, is not asked on a card of
    /// `project` by `asker`, if it is not: whoever asked does not open every
    /// project it opens (`may_be_asked`, asked first, since its refusal tells
    /// nothing of the agent), it may not read the card, or they do not hold
    /// what it holds, which is said by name only where they are shown it.
    async fn not_asked(
        &self,
        project: &str,
        (slot, agent): (&Slot, &Principal),
        asker: &Principal,
    ) -> Option<String> {
        if let Err(refused) = self.may_be_asked(slot, &asker.actor()).await {
            return Some(refused.message);
        }
        match self.inner.studio.collections.get(project, studio::board::BOARD).await {
            Ok(board) => {
                if let Err(refused) = board.may_read(agent) {
                    return Some(format!(
                        "it may not read this card ({}), and is asked on a card only where it may",
                        refused.message.trim_end_matches('.')
                    ));
                }
            }
            Err(_) => return Some("this card's board is not there to be read".to_string()),
        }
        let beyond: Vec<&String> = agent.scopes.iter().filter(|scope| !asker.can(scope)).collect();
        if beyond.is_empty() {
            return None;
        }
        let beyond: Vec<String> = beyond.iter().map(|scope| format!("`{scope}`")).collect();
        let shown = crate::found::shown_to(slot, asker);
        let beyond = if shown { beyond.join(", ") } else { "something".to_string() };
        Some(format!(
            "it holds {beyond}, which {} does not, and an agent is asked only by whoever holds what it holds",
            asker.name
        ))
    }

    /// What a project's board says of agents talked with on its cards: the
    /// settings of its `std/cards`, else what that says when nothing is said.
    pub async fn followed(&self, project: &str) -> Followed {
        let mut followed =
            Followed { follows: true, done: "done".to_string(), history: HAPPENED, comments: SAID };
        let Some(engine) = self.inner.engine.get().and_then(runner::Downgraded::upgrade) else {
            return followed;
        };
        let filter = ProcessFilter {
            live_only: true,
            project: Some(project.to_string()),
            behaviour: Some(CARDS.to_string()),
            ..ProcessFilter::default()
        };
        let Some(cards) = engine.processes(filter).await.ok().and_then(|found| found.into_iter().next())
        else {
            return followed;
        };
        if let Some(done) = cards.params.get("done").and_then(Value::as_str).filter(|done| !done.is_empty()) {
            followed.done = done.to_string();
        }
        if let Some(follows) = cards.params.get("follows").and_then(Value::as_str) {
            followed.follows = follows != "off";
        }
        let count = |name: &str| cards.params.get(name).and_then(Value::as_u64).map(|count| count as usize);
        followed.history = count("history").unwrap_or(HAPPENED);
        followed.comments = count("comments").unwrap_or(SAID);
        followed
    }

    /// What was said on `card` before the comment at `before`, oldest
    /// first: what its history keeps, and what was said a moment ago that
    /// the keeper of histories has not come to yet.
    pub(crate) async fn comments(&self, card: &str, project: &str, before: u64) -> Vec<Comment> {
        let lines = self.inner.studio.collections.history(card).await.unwrap_or_default();
        let mut said: Vec<Comment> = lines
            .iter()
            .filter(|line| line.topic == studio::records::COMMENTED && line.seq < before)
            .map(|line| Comment::of(line.seq, &line.data, line.actor.as_deref(), line.who.clone()))
            .collect();
        let kept = lines.iter().map(|line| line.seq).max().unwrap_or(0);
        if kept + 1 < before {
            let lately = journal::EventQuery {
                topics: studio::records::COMMENTED.into(),
                after: kept,
                before,
                limit: 500,
                ..Default::default()
            };
            let journal = self.inner.journal.of(Some(project));
            for event in journal.read(lately).await.unwrap_or_default() {
                if event.data.get("id").and_then(Value::as_str) == Some(card) {
                    let who =
                        self.called(event.data.get("by").and_then(Value::as_str).unwrap_or_default()).await;
                    said.push(Comment::of(event.seq, &event.data, event.source.actor.as_deref(), who));
                }
            }
        }
        said.sort_by_key(|one| one.seq);
        said
    }

    /// What somebody is called, by their actor.
    pub(crate) async fn called(&self, actor: &str) -> String {
        match self.inner.studio.identity.holder(actor).await {
            Ok(Some(held)) => held.name,
            _ => actor.split_once(':').map_or(actor, |(_, name)| name).to_string(),
        }
    }

    /// Who follows `card`'s comments now, of the agents that can be
    /// asked, and whether the board has them follow: for whoever shows the card.
    pub async fn following(&self, card: &studio::Item) -> (Talk, Followed) {
        let slots = self.slots().await.unwrap_or_default();
        let names: Vec<String> = slots
            .iter()
            .filter(|slot| slot.active && !slot.leaving && !slot.external())
            .map(|slot| slot.name.clone())
            .collect();
        let mut said = self.comments(&card.id, &card.project, u64::MAX).await;
        self.names_nobody(&card.id, &mut said, &slots).await;
        let followed = self.followed(&card.project).await;
        // The card's own conversation: a thread a person replied in is that thread's.
        let read: Vec<Said> =
            kernel::talked::card(&placed(&said)).into_iter().map(|at| read_at(&said, at, &names)).collect();
        // Read as one more said by nobody: who follows after the last.
        let mut read = read;
        read.push(Said { by: Speaker::Factory, named: Vec::new(), stop: false });
        // Of those the card's Members say follow, only those that can be asked.
        let mut own = kernel::members::following(&kernel::members::read(&card.card.members));
        own.retain(|(name, _)| names.contains(name));
        let follows = Follows { board: followed.follows, own };
        (talk_as(&read, &follows, false), followed)
    }

    /// Says an agent's answer on the card it was asked on, as the agent,
    /// in the thread of the comment that asked it: the factory says it for the agent
    /// it started, on the leave of whoever asked it there, as in a topic
    /// ([`studio::Records::answer`]). Where it could not answer, gave no
    /// answer, or its answer could not be said there, the factory says so
    /// there instead. With `unless_said`, each only where it is not there.
    pub(crate) async fn say_on_card(&self, turn: &TurnInfo, answer: &Answer, unless_said: bool) {
        let Some((card, asking)) = card_of(turn) else { return };
        let began = self.inner.journal.now_ms();
        let parent = (asking, self.thread_of(&card, asking).await);
        let name = &turn.slot;
        let note = match &answer.error {
            Some(message) => format!("{name} could not answer: {message}"),
            None if answer.reply.text.trim().is_empty() => format!("{name} gave no answer."),
            None => {
                let agent = match self.slot(name).await {
                    Ok(slot) => self.principal_of(&slot),
                    Err(_) => Principal {
                        kind: PrincipalKind::Agent,
                        id: name.clone(),
                        name: name.clone(),
                        scopes: Vec::new(),
                        key: None,
                        held_back: Vec::new(),
                        opens: kernel::Opens::nothing(),
                    },
                };
                // What its program said it was refused as it worked is
                // never left unsaid: whoever asked sees it with the answer.
                let mut words = answer.reply.text.trim().to_string();
                if !answer.reply.refused.is_empty() {
                    words = format!("{words}\n\nRefused as it worked: {}.", answer.reply.refused.join(", "));
                }
                match self.say_on_card_once(&card, parent, &agent, &words, unless_said).await {
                    Ok(()) => return self.counted(name, began, true),
                    Err(why) => format!(
                        "{name} answered, and its answer could not be said here: {}",
                        why.message.trim_end_matches('.')
                    ),
                }
            }
        };
        let said = self.say_on_card_once(&card, parent, &Principal::system(), &note, unless_said).await;
        self.counted(name, began, said.is_ok());
    }

    /// The comment the thread of what was said on `card` at `seq` begins
    /// with: itself, where it answers nothing.
    async fn thread_of(&self, card: &str, seq: u64) -> u64 {
        let Ok(found) = self.inner.studio.board.get(card).await else { return seq };
        let said = self.comments(card, &found.project, u64::MAX).await;
        let placed = placed(&said);
        placed.iter().find(|one| one.seq == seq).map_or(seq, |one| one.top)
    }

    /// Says `words` on `card` in the thread `under` begins, of what was said
    /// at `asking`, as `by`: an agent's answer as the factory says one,
    /// anything else as `by` may say it. With `unless_said`, nothing where
    /// `by` said the same there since `asking` already.
    async fn say_on_card_once(
        &self,
        card: &str,
        (asking, under): (u64, u64),
        by: &Principal,
        words: &str,
        unless_said: bool,
    ) -> kernel::Result<()> {
        let records = &self.inner.studio.records;
        if unless_said {
            let project = self.inner.studio.board.get(card).await?.project;
            let there = self.comments(card, &project, u64::MAX).await.iter().any(|one| {
                one.seq > asking && one.by == by.actor() && (one.removed || one.body.trim() == words.trim())
            });
            if there {
                return Ok(());
            }
        }
        match by.kind {
            PrincipalKind::Agent => records.answer(card, words, under, by).await?,
            _ => records.reply(card, words, Some(under), by, None).await?,
        };
        Ok(())
    }

    /// Counts an answer said on a card, or what was said instead, and
    /// whether that could be said.
    fn counted(&self, slot: &str, began: i64, ok: bool) {
        let took = (self.inner.journal.now_ms() - began) as f64;
        self.inner.journal.measure("agent.card.answer", &[("slot", slot)], took, ok);
    }

    /// The card as an agent asked on it is shown it, as the blanks of the
    /// words it is asked in.
    async fn shown_on(
        &self,
        card: &studio::Item,
        said: &[Comment],
        newest: &Comment,
        (came, followed): (&Talk, &Followed),
    ) -> Map<String, Value> {
        let studio = &self.inner.studio;
        // Each fact in the words of `prompts/card/`, the project's own where it has them.
        let tell = |prompt: &blocks::told::Prompt, with: &[(&str, &str)]| {
            self.told(prompt, Some(card.project.as_str()), with)
        };
        let (cli, id) = (brand::CLI, card.id.as_str());
        let columns = studio.board.columns(&card.project).await.unwrap_or_default().join(", ");
        let mut fields = vec![tell(&prompts::IN_COLUMN, &[("status", &card.status), ("columns", &columns)])];
        match &card.assignee {
            Some(whose) if !whose.is_empty() => fields.push(tell(&prompts::GIVEN, &[("whose", whose)])),
            _ => fields.push(tell(&prompts::UNGIVEN, &[])),
        }
        if !card.labels.is_empty() {
            fields.push(tell(&prompts::LABELS, &[("labels", &card.labels.join(", "))]));
        }
        if let Some(due) = card.due.as_deref().filter(|due| !due.is_empty()) {
            fields.push(tell(&prompts::DUE, &[("due", due)]));
        }
        let data = card.card.data();
        let own: Vec<String> = POLICY
            .iter()
            .filter_map(|name| {
                let value = data.get(*name).filter(|value| !value.is_null() && **value != json!(""))?;
                Some(format!("{name}={}", kernel::text::display(value)))
            })
            .collect();
        fields.push(match own.is_empty() {
            true => tell(&prompts::REVIEW, &[("cli", cli), ("card", id)]),
            false => tell(&prompts::POLICY, &[("policy", &own.join(", ")), ("cli", cli), ("card", id)]),
        });
        for (name, value) in &card.more {
            if !value.is_null() && *value != json!("") {
                fields.push(format!("{name}: {}", kernel::text::display(value)));
            }
        }
        let history = studio.collections.history(&card.id).await.unwrap_or_default();
        let happened: Vec<String> = history
            .iter()
            .filter(|line| line.topic != studio::records::COMMENTED && !line.said.is_empty())
            .map(|line| format!("- {}", line.said))
            .collect();
        let happened = happened[happened.len().saturating_sub(followed.history)..].join("\n");
        let shown = &said[said.len().saturating_sub(followed.comments)..];
        let comments: Vec<String> =
            shown.iter().filter(|one| !one.gone).map(|one| format!("[{}] {}", one.who, one.body)).collect();
        let changed = match studio.projects.dir_of(&card.project) {
            Some(dir) => match places::worked::worked(&dir, &card.id, false).await {
                Ok(Some(worked)) => {
                    let commits: Vec<String> = worked
                        .commits
                        .iter()
                        .map(|one| {
                            format!("- {} {}", one.commit.chars().take(10).collect::<String>(), one.subject)
                        })
                        .collect();
                    let count = match worked.commits.len() {
                        1 => "1 commit".to_string(),
                        many => format!("{many} commits"),
                    };
                    let with = [
                        ("branch", worked.branch.as_str()),
                        ("commits", &count),
                        ("list", &commits.join("\n")),
                        ("stat", &worked.stat),
                        ("cli", cli),
                        ("card", id),
                    ];
                    tell(&prompts::WORKED, &with)
                }
                _ => tell(&prompts::UNWORKED, &[]),
            },
            None => tell(&prompts::UNWORKED, &[]),
        };
        let who = match newest.who.is_empty() {
            true => self.called(&newest.by).await,
            false => newest.who.clone(),
        };
        let text = |value: String| Value::String(value);
        Map::from_iter([
            ("cli".to_string(), text(brand::CLI.to_string())),
            ("card".to_string(), text(card.id.clone())),
            ("project".to_string(), text(card.project.clone())),
            ("title".to_string(), text(card.title.clone())),
            (
                "body".to_string(),
                text(if card.body.trim().is_empty() {
                    tell(&prompts::UNSAID, &[])
                } else {
                    card.body.clone()
                }),
            ),
            ("fields".to_string(), text(fields.join("\n"))),
            ("columns".to_string(), text(columns)),
            (
                "history".to_string(),
                text(if happened.is_empty() { tell(&prompts::UNHAPPENED, &[]) } else { happened }),
            ),
            (
                "comments".to_string(),
                text(if comments.is_empty() {
                    tell(&prompts::UNCOMMENTED, &[])
                } else {
                    comments.join("\n")
                }),
            ),
            ("changed".to_string(), text(changed)),
            ("who".to_string(), text(who)),
            ("newest".to_string(), text(newest.body.clone())),
            ("following".to_string(), json!(came.following)),
        ])
    }

    /// The words `agent` is asked in on a card, offered what it may do
    /// with what it holds: the project's own where it has them, else
    /// those that ship. Nothing where neither is there to be read.
    fn words_for(
        &self,
        project: &str,
        (agent, only): (&Principal, bool),
        asker: &Principal,
        came: &Talk,
        mut shown: Map<String, Value>,
    ) -> Result<String, String> {
        let engine = self.inner.engine.get().and_then(runner::Downgraded::upgrade);
        let engine = engine.ok_or("the factory is stopping")?;
        let file = |name: &str| {
            let own = name.replacen("std/", "", 1);
            match engine.own_words(project, &own) {
                Some(own_words) => Ok((own, own_words)),
                None => engine
                    .shipped_words(name)
                    .map(|shipped| (name.to_string(), shipped))
                    .ok_or(format!("the words `{name}` are not there to be read")),
            }
        };
        // Never more than it holds, and no more than its Members let it here.
        let may = match (agent.can("board:write"), only) {
            (false, _) => "std/prompts/card/reads.md",
            (true, true) => "std/prompts/card/only.md",
            (true, false) => "std/prompts/card/acts.md",
        };
        let follows = match came.following.contains(&agent.name) {
            true => "std/prompts/card/follows.md",
            false => "std/prompts/card/once.md",
        };
        shown.insert("agent".into(), Value::String(agent.name.clone()));
        shown.insert("asker".into(), Value::String(asker.name.clone()));
        // A project's own words that do not read are said, so that whoever
        // asked knows what to put right: nothing is asked with half of them.
        let fill = |name: &str, with: &Map<String, Value>| {
            let (called, text) = file(name)?;
            blocks::parts::filled(&text, Some(with)).map_err(|why| format!("the words `{called}`: {why}"))
        };
        let may = fill(may, &shown)?;
        let follows = fill(follows, &shown)?;
        shown.insert("may".into(), Value::String(may));
        shown.insert("follows".into(), Value::String(follows));
        fill(SHIPPED, &shown)
    }
}
