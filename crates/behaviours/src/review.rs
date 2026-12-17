//! `std/review`: one review of one card, as the shipped blueprint of the
//! same name does it (`blueprints/std/review.bp`, version 11), decided in
//! Rust. So many agents look at what was done, side by side and each for
//! itself (one `agent.task` with `seats`), and what it came to is said
//! (`review.passed`, `review.failed`, `review.undecided`) for the stage
//! that began it, which ends it once it has taken that in.
//!
//! It takes the text's params and says its events with the same data,
//! asks the same words (`text.put` of the same files) and gives its
//! agents' turns the same asking word, so a stage still a text cannot
//! tell it from the text. Each decision's key is the text's step's name.
//!
//! The text's handlers are what it hears, in the same order: its session
//! once it listens, how cards are now reviewed (finished as it began, or
//! begun again), a pool that does not have it, and its card moved away or
//! taken off the board. Where a text's handler would not run (its `when`
//! does not hold) the run ends at once, having done nothing.

use behaviour::{Behaviour, Done, Failed, Hears, Meta, Setting, View};
use serde_json::{Value, json};

/// What it is named, and the version that follows the text's last.
pub const NAME: &str = "std/review";
/// What it is for, in a sentence: shown where blueprints are listed.
pub const DESCRIPTION: &str =
    "One review of one card: so many agents look at what was done, and what they come to is said.";
pub const VERSION: &str = "14";

pub struct Review {
    meta: Meta,
}

impl Default for Review {
    fn default() -> Review {
        Review { meta: meta() }
    }
}

impl Review {
    /// The same under the versions before it took a card's own policy
    /// (12), and before an external agent might sit in a seat (13): a
    /// review begun under either goes on under what it is now.
    pub fn was() -> [Review; 2] {
        ["12", "13"].map(|version| {
            let mut meta = meta();
            meta.version = version.into();
            Review { meta }
        })
    }
}

impl Behaviour for Review {
    fn meta(&self) -> &Meta {
        &self.meta
    }

    fn next(&self, view: &Value) -> Result<Value, Failed> {
        let view: View = serde_json::from_value(view.clone())
            .map_err(|err| Failed(format!("its `next` failed: the view could not be read: {err}")))?;
        Ok(next(&view))
    }
}

fn setting(name: &str, kind: &str, default: Option<Value>, sentence: &str) -> Setting {
    Setting {
        name: name.into(),
        kind: kind.into(),
        default,
        sentence: sentence.into(),
        label: String::new(),
        choices: Vec::new(),
        optional: false,
    }
}

/// What the text's handler `name` heard: named as it was, so that a
/// review the text had in session goes on with this (`conductor`'s carry).
fn hears(name: &str, on: &str, matches: Value, scope: Option<&str>) -> Hears {
    Hears {
        name: Some(name.into()),
        on: on.into(),
        matches: matches.as_object().cloned().unwrap_or_default(),
        turn: None,
        scope: scope.map(str::to_string),
        ..Hears::default()
    }
}

fn meta() -> Meta {
    let text = |name, default: &str, sentence| setting(name, "text", Some(json!(default)), sentence);
    let int = |name, default: i64, sentence| setting(name, "int", Some(json!(default)), sentence);
    Meta {
        name: NAME.into(),
        version: VERSION.into(),
        description: DESCRIPTION.into(),
        takes: vec![
            setting("project", "text", None, "The project it works in."),
            setting("item", "text", None, "The card's id."),
            text(
                "stage",
                "review",
                "The column whose stage asked for this, and where the card is while it is reviewed.",
            ),
            text("role", "reviewer", "The role those who look are of."),
            int("seats", 1, "How many agents look at it, each for itself."),
            text("agent", "", "One agent, by its name, who looks at it alone in place of those of the role."),
            text(
                "after_restart",
                "again",
                "What becomes of what an agent had in hand here at a restart: `again` or `leave`.",
            ),
            int(
                "restarts",
                3,
                "How many times at most the daemon may be started again in the middle of the same piece of work.",
            ),
            text("picks", "first", "Where there are more of the role than seats: which of them sit."),
            int(
                "needed",
                0,
                "How many of them have to approve for it to pass; more than half of them, if 0.",
            ),
            text(
                "pool",
                "",
                "The pool a review takes a place in before its session begins; none to begin at once.",
            ),
            text("arranged", "", "What its stage calls the arrangement this review was begun under."),
            text(
                "decides",
                "enough",
                "`enough`: decided as soon as enough approve, or enough no longer can; `all`: once every seat has chosen.",
            ),
            setting(
                "another_program",
                "flag",
                Some(json!(false)),
                "Whether a seat is never given to an agent on the program that worked the card, nor to that agent.",
            ),
            text(
                "seat_waits",
                "",
                "How long an external agent's seat is waited for, as `4h`; a day where nothing is said.",
            ),
        ],
        hears: vec![
            hears("begin", "instance.active", json!({}), Some("own")),
            hears(
                "arranged",
                "review.arranged",
                json!({ "project": "${params.project}", "in_flight": "finish" }),
                None,
            ),
            hears(
                "restarted",
                "review.arranged",
                json!({ "project": "${params.project}", "in_flight": "restart" }),
                None,
            ),
            hears("unheard", "pool.listening", json!({ "pool": "${params.pool}" }), None),
            hears(
                "moved",
                "board.item.moved",
                json!({ "id": "${params.item}", "from": "${params.stage}" }),
                None,
            ),
            hears("removed", "board.item.removed", json!({ "id": "${params.item}" }), None),
        ],
        does: ["board.get", "place.changed", "text.put", "agent.task"].map(str::to_string).to_vec(),
        ends: ["on", "passed", "failed", "undecided"].map(str::to_string).to_vec(),
        ..Meta::default()
    }
}

/// What is next for `view`.
pub fn next(view: &View) -> Value {
    let mut said = Said::new(view);
    let came = match view.heard.get("topic").and_then(Value::as_str) {
        // The main run: the card as it is when its review is asked for.
        None => said.main(),
        Some("instance.active") => said.session(),
        Some("review.arranged") => said.arranged(),
        Some("pool.listening") => said.unheard(),
        Some("board.item.moved" | "board.item.removed") => said.close("close"),
        Some(_) => Some("on"),
    };
    match came {
        Some(outcome) => json!({ "end": outcome }),
        None => said.answer(),
    }
}

/// What has been decided so far in the run, in order, and what each came
/// to: a step at a time, each decided only once the one before it has
/// ended, as a text's steps go one after another.
struct Said<'a> {
    view: &'a View,
    decided: Vec<Value>,
    /// The sentence the run fails with, where a decision it cannot go on
    /// without failed.
    failing: Option<String>,
}

/// Where a decision has got to: settled (ended or failed), or not yet.
type Got<'a> = Option<&'a Done>;

impl<'a> Said<'a> {
    fn new(view: &'a View) -> Said<'a> {
        Said { view, decided: Vec::new(), failing: None }
    }

    fn about(&self, name: &str) -> &Value {
        self.view.about.get(name).unwrap_or(&Value::Null)
    }

    fn text(&self, name: &str) -> &str {
        self.about(name).as_str().unwrap_or_default()
    }

    /// Decides `key` (again, where it was), and says what it came to where
    /// it has settled.
    fn decide(&mut self, key: &str, does: &str, with: Value) -> Got<'a> {
        self.decided.push(json!({ "key": key, "do": does, "with": with }));
        self.view.done(key).filter(|done| done.status != behaviour::DoneStatus::InHand)
    }

    /// The same, for a decision the run cannot go on without: one that
    /// failed fails the run with what it said.
    fn needed(&mut self, key: &str, does: &str, with: Value) -> Option<&'a Value> {
        let done = self.decide(key, does, with)?;
        match done.ended() {
            Some(output) => Some(output),
            None => {
                let why = done.why.clone().unwrap_or_default();
                self.failing = Some(format!("step `{key}` failed: {why}"));
                None
            }
        }
    }

    /// What it answers when it does not end: what it decided so far, with
    /// the run failed where something it needed failed.
    fn answer(mut self) -> Value {
        if let Some(why) = self.failing.take() {
            self.decided.push(json!({ "key": "failed-for", "do": "fail", "with": { "message": why } }));
        }
        json!({ "do": self.decided })
    }

    fn main(&mut self) -> Option<&'static str> {
        let item = self.about("item").clone();
        self.needed("card", "board.get", json!({ "id": item }))?;
        Some("on")
    }

    /// The session, begun once it is listening.
    fn session(&mut self) -> Option<&'static str> {
        let (item, project) = (self.about("item").clone(), self.about("project").clone());
        let pool = self.text("pool").to_string();
        if !pool.is_empty() {
            // The card as it is when its turn is asked for, for the
            // priority it asks with; whatever it came to.
            let ranked = self.decide("ranked", "board.get", json!({ "id": item }))?;
            let priority = ranked.ended().and_then(|card| card.pointer("/ranked/priority")).cloned();
            let place = self.needed(
                "place",
                "wait",
                json!({
                    "event": "pool.granted",
                    "where": "event.data.to == instance.id",
                    "say": {
                        "topic": "pool.asked", "pool": pool, "about": item,
                        "priority": priority.unwrap_or(json!(0)),
                    },
                }),
            )?;
            if place.pointer("/event/data/waited").and_then(Value::as_bool) == Some(true) {
                let taken = json!({ "topic": "card.taken", "card": item, "project": project });
                self.needed("taken", "emit", taken)?;
            }
        }
        let card = self.needed("card", "board.get", json!({ "id": item }))?.clone();
        // A card taken out of its stage while it waited its turn is not reviewed.
        if card.get("status").and_then(Value::as_str) != Some(self.text("stage")) {
            return self.close("left");
        }
        // Where the card was worked, and what was changed there; whatever it came to.
        let shown = self.decide("shown", "place.changed", json!({ "item": item }))?;
        let shown = shown.ended().cloned().unwrap_or(Value::Null);
        self.needed("session", "set", json!({ "seated": true }))?;
        let asks = self.needed("asks", "text.put", asks_parts(&card))?.clone();
        let seats = self.about("seats").clone();
        let asked = asked_parts(&item, &card, &asks, &shown, &seats);
        let asked = self.needed("asked", "text.put", asked)?.clone();
        let dir = shown.get("dir").cloned();
        let looked = json!({
            "role": self.about("role"),
            "seats": seats,
            "needed": self.about("needed"),
            "decides": self.about("decides"),
            "looker": self.about("agent"),
            "thread": format!("review:{}", item.as_str().unwrap_or_default()),
            "pick": self.about("picks"),
            "after_restart": self.about("after_restart"),
            "restarts": self.about("restarts"),
            "asking": self.view.instance.get("id").cloned().unwrap_or(Value::Null),
            "about": { "card": item, "title": card.get("title").cloned().unwrap_or(Value::Null) },
            "cwd": dir.unwrap_or(json!("")),
            "prompt": asked.get("text").cloned().unwrap_or(Value::Null),
        });
        let looked = seat_of(looked, &card, self.about("another_program"), self.about("seat_waits"));
        let looked = self.needed("looked", "agent.task", looked)?.clone();
        // Said of the card for each who was looking where the daemon was stopped.
        let went_on = looked.get("went_on").and_then(Value::as_array).cloned().unwrap_or_default();
        let mut all_said = true;
        for (at, one) in went_on.iter().enumerate() {
            let said = json!({
                "topic": "card.went_on", "card": item, "project": project,
                "agent": one.get("agent").cloned().unwrap_or(Value::Null),
                "times": one.get("times").cloned().unwrap_or(Value::Null),
            });
            all_said &= self.needed(&format!("went_on-{}", at + 1), "emit", said).is_some();
        }
        if !all_said {
            return None;
        }
        let came = looked.get("came").and_then(Value::as_str).unwrap_or_default().to_string();
        let review = self.view.instance.get("key").cloned().unwrap_or(Value::Null);
        let field = |name: &str| looked.get(name).cloned().unwrap_or(Value::Null);
        let verdict = match came.as_str() {
            "passed" | "failed" => json!({
                "topic": format!("review.{came}"), "card": item, "review": review, "project": project,
                "by": field("by"), "words": field("words"), "approved": field("approved"),
                "against": field("against"), "seats": seats,
            }),
            "undecided" => json!({
                "topic": "review.undecided", "card": item, "review": review, "project": project,
                "words": field("words"), "approved": field("approved"), "seats": seats,
            }),
            _ => return Some("on"),
        };
        self.needed(&came, "emit", verdict)?;
        Some(match came.as_str() {
            "passed" => "passed",
            "failed" => "failed",
            _ => "undecided",
        })
    }

    /// Cards are reviewed another way from now: one not in session (or any,
    /// where it was said to begin again) has its card asked for again and
    /// ends.
    fn arranged(&mut self) -> Option<&'static str> {
        let data = &self.view.heard["data"];
        let stage = data.get("stage").and_then(Value::as_str).unwrap_or(self.text("stage"));
        // Said of one card, it is that card's policy changed, and no other's.
        let card = data.get("card").and_then(Value::as_str);
        if card.is_some_and(|card| Some(card) != self.about("item").as_str()) {
            return Some("on");
        }
        // Weighed as a whole: what a row says now, with what this card says
        // of its own beside it where it was said of the row alone.
        let now = data.get("arranged").and_then(Value::as_str).unwrap_or_default();
        let other = !deciding::policy::same(self.text("arranged"), now);
        let finish = data.get("in_flight").and_then(Value::as_str) == Some("finish");
        if stage != self.text("stage") || !other || (finish && self.seated()) {
            return Some("on");
        }
        self.again()
    }

    /// The pool it asks for its turn is listening and has not got this
    /// review: one not in session ends and has its card asked for again.
    fn unheard(&mut self) -> Option<&'static str> {
        let data = &self.view.heard["data"];
        let id = self.view.instance.get("id").cloned().unwrap_or(Value::Null);
        let has = |list: &str| data.get(list).and_then(Value::as_array).is_some_and(|ids| ids.contains(&id));
        if self.seated() || has("held") || has("waiting") {
            return Some("on");
        }
        self.again()
    }

    fn seated(&self) -> bool {
        self.view.kept.get("seated").and_then(Value::as_bool).unwrap_or(false)
    }

    /// Its card asked for again, as the review says of itself, and the
    /// review ended.
    fn again(&mut self) -> Option<&'static str> {
        let due = json!({
            "topic": "review.due", "card": self.about("item"), "project": self.about("project"),
            "stage": self.about("stage"), "again": true,
            "review": self.view.instance.get("key").cloned().unwrap_or(Value::Null),
        });
        self.needed("again", "emit", due)?;
        self.close("close")
    }

    /// The review ends itself.
    fn close(&mut self, key: &str) -> Option<&'static str> {
        self.needed(key, "stop", json!({}))?;
        Some("on")
    }
}

/// What a seat is asked with beside what the review says of it (version 14): an external agent may sit (card 1336);
/// with `another_program`, nobody on the program of whoever the card is given to, the one that worked it (card 1337);
/// and how long an external agent's seat is waited for, where the row says.
pub(crate) fn seat_of(mut looked: Value, card: &Value, another: &Value, waits: &Value) -> Value {
    looked["external"] = json!(true);
    if truthy(Some(another)) && another.as_str() != Some("false") {
        looked["program_apart"] = card.get("assignee").cloned().unwrap_or(json!(""));
    }
    if truthy(Some(waits)) {
        looked["waits"] = waits.clone();
    }
    looked
}

/// Whether a value is something, as the language takes one in `!`: not
/// nothing, not false, not empty.
fn truthy(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) | Some(Value::Bool(false)) => false,
        Some(Value::String(text)) => !text.is_empty(),
        Some(_) => true,
    }
}

/// What a seat is told the card asks: its body, and its plan where it has one.
pub(crate) fn asks_parts(card: &Value) -> Value {
    let plan = card.pointer("/more/plan").cloned().unwrap_or(Value::Null);
    json!({ "parts": [
        {
            "from": "review/asks.md",
            "with": {
                "body": card.get("body").cloned().unwrap_or(Value::Null),
                "planned": [{ "if": plan, "from": "review/planned.md" }],
                "plan": if plan.is_null() { json!("") } else { plan.clone() },
            },
        },
        "\n",
    ] })
}

/// What a seat is asked: the card, what it asks (`asks`, as `text.put` put
/// it), what was changed and where (`shown`, of `place.changed`), and how
/// many look beside it.
pub(crate) fn asked_parts(item: &Value, card: &Value, asks: &Value, shown: &Value, seats: &Value) -> Value {
    let (changed, dir) = (shown.get("changed").cloned(), shown.get("dir").cloned());
    json!({ "parts": [
        {
            "from": "review-seat.md",
            "with": {
                "item": item,
                "title": card.get("title").cloned().unwrap_or(Value::Null),
                "body": asks.get("text").cloned().unwrap_or(Value::Null),
                "changed": [{
                    "if": changed.clone().unwrap_or(json!("")),
                    "from": "review-seat/changed.md",
                    "with": { "changed": changed.unwrap_or(Value::Null) },
                }],
                "where": [
                    { "if": dir.clone().unwrap_or(json!("")), "from": "review-seat/in-worktree.md", "with": { "item": item } },
                    { "if": !truthy(dir.as_ref()), "from": "review-seat/in-project.md" },
                ],
                "among": [{
                    "if": seats.as_i64().unwrap_or(1) > 1,
                    "say": [" ", { "from": "review-seat/among.md", "with": { "among": seats } }],
                }],
            },
        },
        "\n",
    ] })
}
