//! What the behaviours that stand in for a text's steps share: each
//! decides the text's steps one after another, under the steps' names, as
//! the text would have run them, and goes no further than the first that
//! has not ended yet.
//!
//! A step whose `when` does not hold is not decided, and reads as a step
//! that was passed over: neither gone well nor failed, and giving nothing.
//! A step the text lets fail is read as it came out; one it does not is
//! decided as one that `must` not, which fails the run as the text's run
//! fails (`step `x` failed: …`), with what the text does as it fails
//! (its `on_fail`, the meta's).

use behaviour::{DoneStatus, Setting, View};
use serde_json::{Map, Value, json};

/// What a step came to, as a text's later steps read it.
#[derive(Clone, Debug, Default)]
pub struct Did {
    pub ok: bool,
    pub failed: bool,
    /// What it gave: for one that failed, what came with its failure.
    pub out: Value,
    pub error: Option<String>,
}

impl Did {
    /// A step that was not decided, its `when` not holding.
    pub fn skipped() -> Did {
        Did::default()
    }

    /// Whether it ran at all.
    pub fn ran(&self) -> bool {
        self.ok || self.failed
    }

    /// What it gave at `path` (`/more/after`); nothing where it gave
    /// nothing there.
    pub fn at(&self, path: &str) -> &Value {
        self.out.pointer(path).unwrap_or(&Value::Null)
    }

    /// What it gave at `path`, or `or` where that is nothing, as the
    /// language's `??` reads it.
    pub fn or(&self, path: &str, or: Value) -> Value {
        match self.at(path) {
            Value::Null => or,
            given => given.clone(),
        }
    }

    /// The text it gave at `path`, or `or`.
    pub fn text_or(&self, path: &str, or: &str) -> String {
        shown(&self.or(path, json!(or)))
    }

    /// What it gave at `path` as the language takes a value in `when`.
    pub fn holds(&self, path: &str) -> bool {
        truthy(self.at(path))
    }

    /// Why it failed, or `or`.
    pub fn error_or(&self, or: &str) -> String {
        self.error.clone().unwrap_or_else(|| or.to_string())
    }
}

/// The steps of one run, decided one after another.
pub struct Steps<'a> {
    pub view: &'a View,
    decided: Vec<Value>,
    failing: Option<String>,
    /// A step the run fails at, and why, as the text's run fails at it.
    refused: Option<(String, String)>,
}

impl<'a> Steps<'a> {
    pub fn new(view: &'a View) -> Steps<'a> {
        Steps { view, decided: Vec::new(), failing: None, refused: None }
    }

    /// What the run was started with, by name.
    pub fn about(&self, name: &str) -> Value {
        self.view.about.get(name).cloned().unwrap_or(Value::Null)
    }

    pub fn text(&self, name: &str) -> String {
        shown(&self.about(name))
    }

    pub fn flag(&self, name: &str) -> bool {
        truthy(&self.about(name))
    }

    pub fn int(&self, name: &str) -> i64 {
        number(&self.about(name))
    }

    /// Decides `key` (again, where it was), and gives what it came to
    /// where it has ended.
    pub fn step(&mut self, key: &str, does: &str, with: Value) -> Option<Did> {
        self.decide(json!({ "key": key, "do": does, "with": with }))
    }

    /// The same, with what its step's environment holds and what is
    /// watched while it runs.
    pub fn step_with(&mut self, key: &str, does: &str, with: Value, env: Value, watch: Value) -> Option<Did> {
        let mut decision = json!({ "key": key, "do": does, "with": with });
        if env.as_object().is_some_and(|env| !env.is_empty()) {
            decision["env"] = env;
        }
        if watch.as_array().is_some_and(|watch| !watch.is_empty()) {
            decision["watch"] = watch;
        }
        self.decide(decision)
    }

    /// Decides `key` as `does` done for each of `items`, one after another,
    /// with what each says said over `with`: one decision, however many
    /// there are, its items recorded as they go. What it gave is the list
    /// of what each gave; one that failed fails it, with what came before
    /// it done.
    pub fn each(&mut self, key: &str, does: &str, with: Value, items: Vec<Value>) -> Option<Did> {
        self.decide(json!({ "key": key, "do": does, "with": with, "each": items }))
    }

    /// The same, as a step the text does not let fail: one item that fails
    /// fails the run, as [`Steps::must`].
    pub fn must_each(&mut self, key: &str, does: &str, with: Value, items: Vec<Value>) -> Option<Did> {
        let decision = json!({ "key": key, "do": does, "with": with, "each": items, "must": true });
        let did = self.decide(decision)?;
        self.held(key, did)
    }

    fn decide(&mut self, decision: Value) -> Option<Did> {
        let key = decision["key"].as_str().unwrap_or_default().to_string();
        self.decided.push(decision);
        let done = self.view.done(&key)?;
        match done.status {
            DoneStatus::InHand => None,
            DoneStatus::Ended => Some(Did { ok: true, failed: false, out: done.output.clone(), error: None }),
            DoneStatus::Failed => {
                Some(Did { ok: false, failed: true, out: done.output.clone(), error: done.why.clone() })
            }
        }
    }

    /// A step the text does not let fail: one that fails fails the run,
    /// with its name before what it said, as the text's run does, and what
    /// it called is not let fail (`must`).
    pub fn must(&mut self, key: &str, does: &str, with: Value) -> Option<Did> {
        let did = self.decide(json!({ "key": key, "do": does, "with": with, "must": true }))?;
        self.held(key, did)
    }

    /// What the block a text's step `key` asks (`work.turn`) answers for
    /// `args`, called as a function: no step, since it only decides, and
    /// the same for the same. One that refuses what it is handed fails the
    /// run as the text's step would, with the step's name before why.
    pub fn decided(&mut self, key: &str, block: &str, args: Value) -> Option<Did> {
        let did = answered(block, args);
        if did.failed {
            self.fail(key, did.error_or(""));
            return None;
        }
        Some(did)
    }

    /// The run fails at the text's step `key`, with why: as that step of
    /// the text failed, the run saying `step `key` failed: …`.
    pub fn fail(&mut self, key: &str, why: String) {
        self.refused = Some((key.to_string(), why));
    }

    fn held(&mut self, key: &str, did: Did) -> Option<Did> {
        if did.failed {
            self.failing = Some(within(key, &did.error_or("")));
            return None;
        }
        Some(did)
    }

    /// Decides `count` steps one after another, as a text's `for_each`
    /// runs its elements, `one` deciding the `nth`: each begun once the one
    /// before it has ended, so what they come to, and the order it is said
    /// in, is the text's. Gives what each came to, in order, once every
    /// one has ended.
    pub fn in_turn(
        &mut self,
        count: usize,
        mut one: impl FnMut(&mut Steps, usize) -> Option<Did>,
    ) -> Option<Vec<Did>> {
        let (mut came, mut in_hand) = (Vec::with_capacity(count), 0);
        for nth in 0..count {
            if in_hand >= SIDE_BY_SIDE {
                break;
            }
            match one(self, nth) {
                Some(did) => came.push(did),
                None if self.failing.is_some() || self.refused.is_some() => return None,
                None => in_hand += 1,
            }
        }
        (came.len() == count).then_some(came)
    }

    /// Whether the run fails at what was decided so far.
    pub fn failing(&self) -> bool {
        self.failing.is_some() || self.refused.is_some()
    }

    /// What is answered where the run does not end: what was decided so
    /// far, and the failing where the run fails.
    pub fn answer(mut self) -> Value {
        if let Some(why) = self.failing.take() {
            self.decided.push(json!({ "key": "failed", "do": "fail", "with": { "message": why } }));
        } else if let Some((key, why)) = self.refused.take() {
            self.decided.push(json!({ "key": key, "do": "fail", "with": { "message": why } }));
        }
        json!({ "do": self.decided })
    }
}

/// How many of a text's `for_each` a behaviour has in hand at once: one,
/// as the runner runs a text's elements one after another.
pub const SIDE_BY_SIDE: usize = 1;

/// What the block `block` answers for `args`, called as a function, as a
/// step the text lets fail reads it: what it gave, or why it refused.
pub fn answered(block: &str, args: Value) -> Did {
    let args = match args {
        Value::Object(args) => args,
        _ => Map::new(),
    };
    match deciding::answer(block, &args) {
        Some(Ok(out)) => Did { ok: true, failed: false, out, error: None },
        Some(Err(why)) => Did { ok: false, failed: true, out: Value::Null, error: Some(why) },
        None => Did {
            ok: false,
            failed: true,
            out: Value::Null,
            error: Some(format!("`{block}` is no block here")),
        },
    }
}

/// What a run that `step` failed says of itself, as the runner says it.
pub fn within(step: &str, error: &str) -> String {
    format!("step `{step}` failed: {error}")
}

/// Whether a value holds, as the language takes one in `when` and `!`:
/// not nothing, not false, not zero, not empty.
pub fn truthy(value: &Value) -> bool {
    match value {
        Value::Null | Value::Bool(false) => false,
        Value::String(text) => !text.is_empty(),
        Value::Array(all) => !all.is_empty(),
        Value::Object(all) => !all.is_empty(),
        Value::Number(number) => number.as_f64() != Some(0.0),
        Value::Bool(true) => true,
    }
}

/// A value as a hole in a text shows it.
pub fn shown(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

/// A value as a whole number.
pub fn number(value: &Value) -> i64 {
    match value {
        Value::Number(number) => number.as_i64().or_else(|| number.as_f64().map(|n| n as i64)).unwrap_or(0),
        Value::String(text) => text.trim().parse().unwrap_or(0),
        _ => 0,
    }
}

/// `base` with each of `over` set on it.
pub fn beside(base: &Map<String, Value>, over: Value) -> Value {
    let mut all = base.clone();
    if let Value::Object(over) = over {
        all.extend(over);
    }
    Value::Object(all)
}

/// Most names read as words once spaced. Spell out the shorter names
/// people would otherwise have to learn from the description.
fn label(name: &str) -> String {
    match name {
        "of" => "Segments for this round",
        "at" => "Position in the round",
        "against" => "Votes to send back",
        "looked" => "Reviewers",
        "here" => "Current column",
        "pass" => "Column on approval",
        "fail" => "Column on rejection",
        "first" => "Where to post first",
        "then" => "Where to post if unanswered",
        "told_also" => "Who else to notify",
        "back" => "Returned from review",
        "apart" => "Conversation to avoid",
        "leave" => "When the agent leaves",
        "stays" => "Where the card waits",
        "item" => "Card",
        "git" => "Git access",
        "cwd" | "dir" => "Working directory",
        "picks" => "How to choose an agent",
        "posts" => "Who posts the answer",
        "refused_means" => "What a refusal means",
        "on_stop" => "What happens to queued work",
        "outlives" => "Keep running without the daemon",
        "web" => "Web access",
        "holds" => "Permissions",
        "usual" => "Use the usual permissions",
        "steps" => "List steps before starting",
        "works" => "Where the agent works",
        "signins" => "Sign-ins",
        "in" => "Where to run",
        "fails" => "When the command fails",
        "decides" => "When to decide",
        "needed" => "Approvals needed",
        "yes" => "Approval word",
        "no" => "Rejection word",
        "lasts" => "Time limit",
        "not" => "Excluded agents",
        "told" => "Instructions",
        "record_to" => "Results table",
        "again_most" => "Maximum retries",
        _ => {
            let mut words = name.replace('_', " ");
            if let Some(first) = words.get_mut(..1) {
                first.make_ascii_uppercase();
            }
            return words;
        }
    }
    .into()
}

/// One of a behaviour's settings, as its text's param says it.
pub fn setting(name: &str, kind: &str, default: Option<Value>, sentence: &str) -> Setting {
    Setting {
        name: name.into(),
        kind: kind.into(),
        default,
        sentence: sentence.into(),
        label: label(name),
        choices: Vec::new(),
        optional: false,
        offers: None,
        offers_in: Vec::new(),
        words: Default::default(),
    }
}

/// Reads the view `next` is handed.
pub fn view_of(view: &Value) -> Result<View, behaviour::Failed> {
    serde_json::from_value(view.clone())
        .map_err(|err| behaviour::Failed(format!("its `next` failed: the view could not be read: {err}")))
}

/// What a behaviour that stands in for a text says of itself: its name and
/// version, the text's params as its settings, and the actions its steps
/// do. Each ends `on`, having done what the text does; what the text gives
/// is what it says as it ends.
pub fn meta(
    name: &str,
    version: &str,
    description: &str,
    takes: Vec<Setting>,
    does: &[&str],
    holds: &[&str],
) -> behaviour::Meta {
    behaviour::Meta {
        name: name.into(),
        version: version.into(),
        description: description.into(),
        takes,
        does: does.iter().map(|one| one.to_string()).collect(),
        // What its text's `permissions` say: what what it calls may use.
        holds: holds.iter().map(|one| one.to_string()).collect(),
        ends: vec!["on".into()],
        // As its text, it keeps nothing as it goes: an agent's turn cannot
        // be taken up half way, so whatever called it calls it again where
        // the daemon was stopped in the middle of it.
        keeps_nothing: true,
        ..behaviour::Meta::default()
    }
}

/// `settings` with the setting `name` one of `choices` only, as a text's
/// param that says `enum`.
pub fn one_of(mut settings: Vec<Setting>, name: &str, choices: &[&str]) -> Vec<Setting> {
    if let Some(setting) = settings.iter_mut().find(|one| one.name == name) {
        setting.choices = choices.iter().map(|one| json!(one)).collect();
    }
    settings
}

/// `settings` with the setting `name` saying that it names blueprints,
/// begun by what it is handed to (`Setting::offers`).
pub fn naming(mut settings: Vec<Setting>, name: &str) -> Vec<Setting> {
    if let Some(setting) = settings.iter_mut().find(|one| one.name == name) {
        setting.offers = Some(behaviour::BLUEPRINTS.into());
    }
    settings
}

/// `settings` with the setting `name`, which is handed a row or a list of
/// them, saying that the cells `cells` of one name blueprints
/// (`Setting::offers_in`).
pub fn naming_in(mut settings: Vec<Setting>, name: &str, cells: &[&str]) -> Vec<Setting> {
    if let Some(setting) = settings.iter_mut().find(|one| one.name == name) {
        setting.offers_in = cells.iter().map(|cell| cell.to_string()).collect();
    }
    settings
}

/// `settings` with the setting `name` saying that `words` are no
/// blueprint's name in `of`, itself or a cell of a row (`Setting::words`).
pub fn wording(mut settings: Vec<Setting>, name: &str, of: &str, words: &[&str]) -> Vec<Setting> {
    if let Some(setting) = settings.iter_mut().find(|one| one.name == name) {
        setting.words.insert(of.into(), words.iter().map(|word| word.to_string()).collect());
    }
    settings
}

/// What `activates` says for the blueprints that ship for every agent and
/// for none (`agents::reacting::activated`).
pub const ACTIVATES_WORDS: &[&str] = &["usual", "none"];
/// What `does` of a row of `stages` says for what a stage does with its
/// cards (`runs` of `std/arrangement`): any other names a blueprint.
pub const STAGE_WORDS: &[&str] = &["plan", "work", "review"];

/// The cells of a row of `stages`, and of what a stage is handed of one,
/// that name what it begins.
pub const STAGE_CELLS: &[&str] =
    &["does", "begins", "runs", "review", "proposal", "merges", "hands", "routes"];
/// The cells of a row of `segments` that name what it begins.
pub const SEGMENT_CELLS: &[&str] = &["does", "ready"];

/// Settings written as a text's params are: `(name, kind, default,
/// sentence)`, no default where one must be said.
pub fn takes(all: &[(&str, &str, Option<Value>, &str)]) -> Vec<Setting> {
    all.iter().map(|(name, kind, default, sentence)| setting(name, kind, default.clone(), sentence)).collect()
}

/// What `next` answers for a run that ends having done all it was to do.
pub fn ended(said: Value) -> Value {
    json!({ "end": "on", "said": said })
}

/// A behaviour that stands in for a text, by its meta and its `next`.
pub struct Stands {
    pub meta: behaviour::Meta,
    pub next: fn(&View) -> Value,
}

impl behaviour::Behaviour for Stands {
    fn meta(&self) -> &behaviour::Meta {
        &self.meta
    }

    fn next(&self, view: &Value) -> Result<Value, behaviour::Failed> {
        Ok((self.next)(&view_of(view)?))
    }
}
