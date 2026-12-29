//! What the three stages share (`std/working`, `std/reviewing`,
//! `std/planning`): what each is handed, what it hears and is called, and
//! what the small texts they called did, folded into the stage's own runs.
//!
//! Each stage stands for as long as its row does, and is asked once for
//! each thing it hears, under the name the text's handler had (`came`,
//! `go`, …), so its runs, its places and what takes turns with what are
//! the text's. Within a run it decides the text's steps one after another
//! under their names ([`crate::stepped`]); what only decides is asked of
//! `deciding` as a function, and what reads what the stage keeps is a step,
//! so that a run asked again after another card's run has changed it goes
//! on as it began.
//!
//! What the texts called are steps of the stage's own here: the look at a
//! column (`std/due`), the check of the row (`std/looked`), what was owed
//! at a start (`std/owed`), the cards left in hand (`std/resumed`), a
//! card's place tidied (`std/cleared`). And the row changed where it is
//! (the text's `on_update`) is what the stage kept of its row held against
//! what it is handed now, taken in before anything else it hears.

use behaviour::{Hears, Meta, Setting};
use serde_json::{Map, Value, json};

use crate::stepped::{Did, SEGMENT_CELLS, STAGE_CELLS, Steps, naming_in, shown, takes, truthy};

/// One of what a stage hears: the text's handler, by its name.
pub struct Handler {
    pub name: &'static str,
    pub on: &'static str,
    /// Fields of the event and what each must be (`${params.row.column}`).
    pub matches: Value,
    pub turn: Option<&'static str>,
    pub scope: Option<&'static str>,
    pub outside: bool,
}

/// A handler of `on`, matched by `matches`, called `name`.
pub fn handler(name: &'static str, on: &'static str, matches: Value) -> Handler {
    Handler { name, on, matches, turn: None, scope: None, outside: false }
}

impl Handler {
    /// Taking its turn by what `turn` says of the event.
    pub fn by(mut self, turn: &'static str) -> Handler {
        self.turn = Some(turn);
        self
    }

    /// Hearing its own and its children's (`own`).
    pub fn own(mut self) -> Handler {
        self.scope = Some("own");
        self
    }

    /// Hearing only what its own tree says (`tree`): whatever was started
    /// under the same root as it was, and nobody else who may say the
    /// topic. For a word one part of a fleet gives another, as a pool
    /// gives a place: held to who said it, since anybody let say the
    /// topic could otherwise say it in the pool's place (card 1645).
    pub fn tree(mut self) -> Handler {
        self.scope = Some("tree");
        self
    }

    /// Hearing only what is said from outside (`outside: true`).
    pub fn outside(mut self) -> Handler {
        self.outside = true;
        self
    }

    /// Hearing what the instance it is attached to says (`target`).
    pub fn target(mut self) -> Handler {
        self.scope = Some("target");
        self
    }

    /// What it is as a behaviour's meta says it.
    pub fn hears(&self) -> Hears {
        Hears {
            outside: self.outside,
            on: self.on.into(),
            matches: self.matches.as_object().cloned().unwrap_or_default(),
            turn: self.turn.map(str::to_string),
            scope: self.scope.map(str::to_string),
            name: Some(self.name.to_string()),
            ..Hears::default()
        }
    }
}

/// A wait for a place of a pool (`pool.granted`, given to this instance),
/// asked for with `asked` as the wait begins to listen, so that the place
/// cannot be given before it is waited for.
///
/// Whose word that a place was given is taken (card 1645): something
/// started under something else, as a stage starts a round or a review,
/// takes it only from its own tree, where its stage's pool is, and from
/// nobody else who may say the topic. Something applied on its own names
/// a pool only by what it is called, which may be another tree's and which
/// nothing the runner keeps says the instance of: it hears as it did.
pub fn place_waited(instance: &Map<String, Value>, asked: Value) -> Value {
    let mut waited =
        json!({ "event": "pool.granted", "where": "event.data.to == instance.id", "say": asked });
    if instance.get("parent").is_some_and(|parent| !parent.is_null()) {
        waited["scope"] = json!("tree");
    }
    waited
}

/// The same of a pool this run started as an instance of its own (`started`: what `instance.start` gave), which
/// is of no tree but its own: the place is taken only from that very instance, which nothing a sender writes can
/// say it is (`event.source.instance`). Where what it started says no instance, as before.
pub fn place_waited_of(started: &Value, asked: Value) -> Value {
    // An id is letters, digits and `_`: anything else is not written into a condition.
    let plain =
        |id: &&str| !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    let held = match started.get("instance").and_then(Value::as_str).filter(plain) {
        Some(pool) => format!("event.data.to == instance.id && event.source.instance == '{pool}'"),
        None => "event.data.to == instance.id".to_string(),
    };
    json!({ "event": "pool.granted", "where": held, "say": asked })
}

/// What a stage is handed, as each text's params say it.
pub fn settings(row: &str) -> Vec<Setting> {
    let list = || Some(json!([]));
    let settings = takes(&[
        ("project", "text", None, "The project it works in."),
        ("channel", "text", Some(json!("")), "Where it reports; nowhere if empty."),
        ("pool", "text", Some(json!("")), "The pool its cards take turns in (`std/pool`)."),
        ("segments", "list", list(), "The rows of the project's `segments`."),
        ("merged_by_hand", "list", list(), "Columns whose stage merges by hand."),
        ("row", "table", None, row),
    ]);
    naming_in(naming_in(settings, "segments", SEGMENT_CELLS), "row", STAGE_CELLS)
}

/// What a stage says of itself: it stands, hears what `heard` says,
/// takes one thing at a time but for what takes its turn by a card, and
/// takes its row changed where it is.
pub fn meta(
    name: &str,
    version: &str,
    description: &str,
    row: &str,
    heard: &[Handler],
    does: &[&str],
) -> Meta {
    Meta {
        name: name.into(),
        version: version.into(),
        description: description.into(),
        takes: settings(row),
        hears: heard.iter().map(Handler::hears).collect(),
        does: does.iter().map(|one| one.to_string()).collect(),
        ends: vec!["on".into()],
        // What its text's `permissions` say: what what it calls may use.
        holds: ["fleet", "channels", "board", "agents", "blueprints", "shell", "records", "projects"]
            .iter()
            .map(|one| one.to_string())
            .collect(),
        one_at_a_time: true,
        carried: true,
        ..Meta::default()
    }
}

/// The actions every stage may decide, beside its own.
pub const DOES: &[&str] =
    &["board.get", "board.list", "board.hold", "board.update", "board.move", "channel.post", "item.passes"];

/// What the event a run was begun for says at `path` (`/data/card`).
pub fn heard<'a>(steps: &'a Steps, path: &str) -> &'a Value {
    steps.view.heard.pointer(path).unwrap_or(&Value::Null)
}

/// The same as a text, as a hole in a text shows it.
pub fn heard_text(steps: &Steps, path: &str) -> String {
    shown(heard(steps, path))
}

/// The same, or `or` where it says nothing (`??`).
pub fn heard_or(steps: &Steps, path: &str, or: Value) -> Value {
    match heard(steps, path) {
        Value::Null => or,
        said => said.clone(),
    }
}

/// Where in the journal the event was said (`event.seq`).
pub fn seq(steps: &Steps) -> String {
    shown(heard(steps, "/seq"))
}

/// What the stage's row says of `cell`.
pub fn row(steps: &Steps, cell: &str) -> Value {
    steps.about("row").get(cell).cloned().unwrap_or(Value::Null)
}

/// The same as a text.
pub fn row_text(steps: &Steps, cell: &str) -> String {
    shown(&row(steps, cell))
}

/// The same, or `or` where it says nothing (`??`).
pub fn row_or(steps: &Steps, cell: &str, or: Value) -> Value {
    match row(steps, cell) {
        Value::Null => or,
        said => said,
    }
}

/// Whether a value is the number `n`, as `==` takes one.
pub fn is(value: &Value, n: i64) -> bool {
    value.as_f64() == Some(n as f64)
}

/// Whether a value is more than `n`, as `>` takes one: nothing is not.
pub fn over(value: &Value, n: i64) -> bool {
    value.as_f64().is_some_and(|value| value > n as f64)
}

/// What the stage keeps under `key`.
pub fn kept(steps: &Steps, key: &str) -> Value {
    steps.view.kept.get(key).cloned().unwrap_or(Value::Null)
}

/// Whether the event was said by this stage itself (`event.source.instance
/// == instance.id`).
pub fn its_own(steps: &Steps) -> bool {
    let me = steps.view.instance.get("id").cloned().unwrap_or(Value::Null);
    *heard(steps, "/source/instance") == me && !me.is_null()
}

/// What changed of the row, as the text's `on_update` held it against
/// what it was: the row as it was, and as it is now.
pub struct Changed {
    pub was: Map<String, Value>,
    pub now: Map<String, Value>,
}

impl Changed {
    pub fn cell(&self, cell: &str) -> (Value, Value) {
        let of = |row: &Map<String, Value>| row.get(cell).cloned().unwrap_or(Value::Null);
        (of(&self.was), of(&self.now))
    }

    /// Whether `cell` says something else now.
    pub fn moved(&self, cell: &str) -> bool {
        let (was, now) = self.cell(cell);
        was != now
    }

    /// Whether the role has somebody now.
    pub fn staffed(&self) -> bool {
        over(&self.cell("agents").1, 0)
    }

    /// Whether the role had nobody, and has somebody now.
    pub fn came_to_have(&self) -> bool {
        self.staffed() && is(&self.cell("agents").0, 0)
    }
}

/// The row as the stage last took it, held against what it is handed now:
/// what changed, where something did; nothing where it is as it was, or
/// where nothing was kept of it (a stage the text was, taken over). Taken
/// in by `take` before anything else is done with what was heard, and
/// once: then it is what it is handed now.
pub fn changed(steps: &Steps) -> Option<Changed> {
    let now = steps.about("row").as_object().cloned().unwrap_or_default();
    match kept(steps, "row") {
        Value::Object(was) if was != now => Some(Changed { was, now }),
        _ => None,
    }
}

/// Takes in the row as it now is, where it changed or nothing was kept of
/// it: what the text's `on_update` did, each step under `row-…`, with the
/// row kept last, so that asked again it is taken in once. `more` is what
/// the stage does as its row changes, before that: its sets of what it
/// keeps (`catch_up`), each in `set` beside the row. Gives whether the row
/// changed in this run.
pub fn take(
    steps: &mut Steps,
    more: impl FnOnce(&mut Steps, &Changed) -> Option<Map<String, Value>>,
) -> Option<bool> {
    // Taken in once the row is kept: not while that is still in hand, as
    // after a stop, when a run that went on to its end would call it off
    // and the row was never kept.
    if steps.view.done("row").is_some_and(|row| row.status != behaviour::DoneStatus::InHand) {
        return Some(true);
    }
    let Some(changed) = changed(steps) else {
        if kept(steps, "row").is_null() {
            steps.must("row-kept", "set", json!({ "row": steps.about("row") }))?;
        }
        return Some(false);
    };
    let mut set = more(steps, &changed)?;
    set.insert("row".into(), Value::Object(changed.now.clone()));
    steps.must("row", "set", Value::Object(set))?;
    Some(true)
}

/// What a stage keeps as `catch_up` where its column is owed a look for what
/// was missed alone, its row being as it was. Where the row changed so that
/// whatever waits there may be begun now, it keeps `true` ([`owes`]).
pub const MISSED: &str = "missed";

/// What a stage does as it is given its row anew, before it listens again
/// (`on_update`): with somebody in its role, or where which cards it is for
/// changed, it notes that its column is owed a look for what was missed
/// ([`MISSED`]), which the first of its runs that hears of it makes, once.
///
/// The row as the stage last took it says nothing of what it was in
/// between. A role that emptied and was filled again before the stage took
/// in the 0 left it as it was, and a card due meanwhile, asked about beside
/// the stage's line or ahead of what takes the row in, found nobody and was
/// lost. Whoever read the 0 read it before the 1 was given, and this is
/// asked after that: so the look it owes comes after every such card, and
/// finds it. What is owed already stays owed.
///
/// A stage is given its row anew for much that is none of its row's: a row
/// of the project's `segments` changed, say. So that look says of itself
/// which it is, and what is not begun by a look alone is left as it stands
/// (`std/reviewing`'s `due`, [`crate::passing`]).
pub fn carried(steps: &mut Steps) -> Option<()> {
    let is_for = changed(steps).is_some_and(|row| row.moved("only") || row.moved("skip"));
    let owed = over(&row(steps, "agents"), 0) || is_for;
    if owed && !truthy(&kept(steps, "catch_up")) {
        steps.must("owes", "set", json!({ "catch_up": MISSED }))?;
    }
    Some(())
}

/// What is set beside the row as it is taken in: whether the column is owed
/// a look. Where what changed says that what waits there may be begun now
/// (`looks`) it is, whatever it was owed; elsewhere it is owed what it was.
pub fn owes(steps: &Steps, looks: bool) -> Map<String, Value> {
    let owed = match kept(steps, "catch_up") {
        _ if looks => json!(true),
        Value::Null => json!(false),
        owed => owed,
    };
    Map::from_iter([("catch_up".to_string(), owed)])
}

/// Makes the look the column is owed, where it is owed one, and once: that
/// it is owed is taken off before. Gives whether it was owed one. Which look
/// it is stands in the name of the step that takes it off, since a run asked
/// again after that step finds nothing more in what is kept.
pub fn catch_up(steps: &mut Steps, reviews: bool) -> Option<bool> {
    let missed = match kept(steps, "catch_up") {
        _ if steps.view.done("taken-missed").is_some() => true,
        _ if steps.view.done("taken").is_some() => false,
        owed if owed == MISSED => true,
        owed if truthy(&owed) => false,
        _ => return Some(false),
    };
    steps.must(if missed { "taken-missed" } else { "taken" }, "set", json!({ "catch_up": false }))?;
    look(steps, "look", reviews, missed)?;
    Some(true)
}

/// Whether what was heard is a look's that is only for what was missed.
pub fn missed(steps: &Steps) -> bool {
    truthy(heard(steps, "/data/missed"))
}

/// Whether the row the stage is handed is still to be taken in (`updated`):
/// a look owed waits for that, since what is taken in with the row is what
/// lets a card that was left be owed something again.
pub fn row_waits(steps: &Steps) -> bool {
    changed(steps).is_some()
}

/// The stage's look at its column (`std/due`): each card in it is said to
/// be due what the stage does, one after another, as one decision over the
/// column (`<at>-each`), as the text's step over the list was, so that a
/// column of thousands is looked at whole. Whether it could look or not,
/// and where one could not be said (which ends the look there), the run
/// goes on. A look only for what was `missed` says so of each card, for the
/// card's own turn to go by.
pub fn look(steps: &mut Steps, at: &str, reviews: bool, missed: bool) -> Option<()> {
    let (project, column) = (steps.text("project"), row_text(steps, "column"));
    let waiting = steps.step(
        &format!("{at}-waiting"),
        "board.list",
        json!({ "project": project, "status": column }),
    )?;
    if !waiting.ok {
        return Some(());
    }
    let topic = if reviews { "review.due" } else { "stage.due" };
    let ids = waiting.or("/ids", json!([])).as_array().cloned().unwrap_or_default();
    if ids.is_empty() {
        return Some(());
    }
    let mut said = json!({ "topic": topic, "project": project, "stage": column, "note": "" });
    if missed {
        said["missed"] = json!(true);
    }
    let cards = ids.into_iter().map(|id| json!({ "card": id })).collect();
    steps.each(&format!("{at}-each"), "emit", said, cards)?;
    Some(())
}

/// The check of the stage's row (`std/looked`): what in it would leave a
/// card stuck is said where the fleet reports, a line each, for as long as
/// it is so. `of` says what the stage does (`reviews`, `works`), `usual`
/// what is usually done there.
pub fn looked(steps: &mut Steps, of: Value, usual: Value) -> Option<()> {
    let (project, channel) = (steps.text("project"), steps.text("channel"));
    let board = steps.step("board", "board.list", json!({ "project": project, "ids": [] }))?;
    let mut asked = json!({
        "column": row(steps, "column"),
        "row": steps.about("row"),
        "found": board.ok,
        "columns": board.or("/columns", json!([])),
        "reviews": false,
        "works": false,
        "rows": steps.about("segments"),
        "of": { "stage": row_text(steps, "title") },
        "usual": usual,
    });
    if let (Some(asked), Value::Object(of)) = (asked.as_object_mut(), of) {
        asked.extend(of);
    }
    let wrong = crate::stepped::answered("column.wrong", asked);
    let said = wrong.or("/said", json!([])).as_array().cloned().unwrap_or_default();
    for (nth, line) in said.iter().enumerate() {
        let posted = steps.step(
            &format!("said-{nth}"),
            "channel.post",
            json!({ "channel": channel, "body": line }),
        )?;
        if posted.failed {
            return Some(());
        }
    }
    Some(())
}

/// What a step the text let fail said of why (`steps.x.reason`): what the
/// innermost step said, without the steps it came up through.
pub fn reason(did: &Did) -> String {
    did.error.as_deref().map(kernel::why::reason).unwrap_or_default().to_string()
}
