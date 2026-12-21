//! What an answer is read as, or the sentence that refuses it.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::{MOST_DECIDED, MOST_IN_HAND, Meta, View, around, each};

/// What the runner does of its own that a behaviour may decide beside the
/// actions its meta names: say an event, set, keep and drop what its
/// instance keeps, wait for an event or a time, start or call something
/// by name, stop an instance, and measure, write a line, or fail the run
/// with a sentence; do several decisions one after another for each of a
/// list (`each`, [`crate::each`]); end the run from inside a list (`end`,
/// as `ok` or `failed`); and nothing at all (`noop`).
pub const OWN: &[&str] = &[
    "emit", "set", "keep", "drop", "wait", "start", "call", "stop", "measure", "log", "fail", "each", "end",
    "noop",
];

/// At most so many characters in a decision's key.
const LONGEST_KEY: usize = 80;

/// What an answer is read as.
#[derive(Clone, Debug, PartialEq)]
pub enum Answer {
    /// What is to be done, everything the behaviour wants so far: only
    /// what is not yet in the view is begun. None, to wait for what is in
    /// hand.
    Do(Vec<Decision>),
    /// The run ends with `outcome` (one its meta `ends` with), and `said`
    /// is what it gives.
    End { outcome: String, said: Value },
}

/// One thing a behaviour decided: an action and its arguments, under a key
/// unique in the run.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Decision {
    pub key: String,
    #[serde(rename = "do")]
    pub does: String,
    #[serde(default)]
    pub with: Map<String, Value>,
    /// The device it is done on, by its name (`local`, or one linked to
    /// this factory); nothing for here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device: Option<String>,
    /// What its step's environment holds beside the run's: each name with
    /// a value, or a secret the factory keeps by its name
    /// (`{ "secret": "deploy-key" }`), handed to that step alone.
    #[serde(default, skip_serializing_if = "Map::is_empty")]
    pub env: Map<String, Value>,
    /// What is watched while its step runs: each `{ "after": "20m",
    /// "emit": { … } }`, said once when the step has run that long. What
    /// it says is filled as the step runs, from the step itself
    /// (`${self.duration_ms}`), and from nothing else.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub watch: Vec<Value>,
    /// The run fails if this does, as a text's step that does not let it
    /// fail: with the step's name before what it said, and what it called
    /// is not let fail, so its failure is told once, where it stops. Where
    /// not said, a failed decision is shown in the next view.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub must: bool,
    /// How long its step may take before it is stopped and fails, as a
    /// text's step's `timeout` (`2m`); nothing for the runner's own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout: Option<String>,
    /// What it is done for, one after another, as one step whose items
    /// are recorded as they go ([`crate::each`]): for an action, each the
    /// mapping said over `with` for one doing of it; for `each`, each a
    /// list of decisions done in order. Nothing, for a decision done once.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub each: Option<Vec<Value>>,
    /// What everything measured under its step says beside what it says of
    /// itself (`{ "variant": "a" }`), each a text or a number, as a text's
    /// step's `labels`: so two ways of doing one thing are told apart where
    /// they are measured.
    #[serde(default, skip_serializing_if = "Map::is_empty")]
    pub labels: Map<String, Value>,
    /// What is done as its step starts, goes well, fails, runs out of
    /// time and ends, as a text's step's hooks were: each a list of
    /// `{ "do", "with", "when" }` ([`crate::around`]), whose `with` and
    /// `when` are filled from the step as it is done (`${self.error}`). An
    /// entry as it fails or runs out of time may be `retry`, `continue` or
    /// `fail`: what becomes of the step.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub on_start: Vec<Value>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub on_success: Vec<Value>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub on_fail: Vec<Value>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub on_timeout: Vec<Value>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub on_finish: Vec<Value>,
    /// How its step is tried again where it fails: `{ "max", "backoff",
    /// "factor", "max_backoff" }`, as a text's `retry`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retry: Option<Value>,
    /// How many times at most what is done as its step fails (`on_fail`,
    /// `on_timeout`) may send it back for another go with `retry`: two,
    /// where it says nothing. A behaviour hands it from a setting of its
    /// own where people are to change it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recoveries: Option<u64>,
    /// Done again from its start where a restart came in the middle of
    /// it, as the step's own word that its action is the same done twice
    /// (a text's `again: true`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub again: bool,
    /// Let finish, and not cut half way, where its project's work is
    /// stopped meanwhile: what leaves something outside half done where
    /// it is cut (a push, a deploy, a migration). Waited for as long as
    /// its own `timeout` lets it take.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub finish: bool,
    /// A condition asked as its step begins, as a text's `when`: where it
    /// does not hold, the step is passed over. Written as the runner reads
    /// a condition (`state.n > 2`), of the run's params, what its instance
    /// keeps and what set it off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<String>,
    /// Under which name its step's time and outcome are measured beside
    /// the step's own (a text's `measure`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub measure: Option<String>,
    /// What its step fails with where it fails, beside why: a name
    /// whatever comes after can tell this failure by (a text's `else`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// What it is for, in a sentence, shown with its step.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The state its step is meant to reach (card 904): read where a run
    /// is shown, nothing the runner does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub desired: Option<crate::desired::Desired>,
    /// Its `with`, `as`, `device` and `env` are filled as its step begins,
    /// from the run's params, what its instance keeps and what set it off
    /// (`${state.n + 1}`), as a text's were, and a `set` works out what it
    /// sets again when its turn comes. Where not said, what was decided is
    /// handed on as it is, `${` and all.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub holes: bool,
}

/// Reads what `meta`'s behaviour answered for `view`: what is to be done,
/// or how the run ends; or the sentence that says why it cannot be read.
pub fn read(meta: &Meta, view: &View, answer: &Value) -> Result<Answer, String> {
    read_within(meta, view, answer, MOST_DECIDED)
}

/// The same, for a factory that makes at most `most_decided` decisions in
/// one run where it is not [`MOST_DECIDED`] (`api::Config::most_decided`).
pub fn read_within(meta: &Meta, view: &View, answer: &Value, most_decided: usize) -> Result<Answer, String> {
    let said = || format!("it answered {}", shown(answer));
    let Value::Object(fields) = answer else {
        return Err(format!("{}, and an answer is a mapping: `do`, `wait` or `end`", said()));
    };
    if let Some(other) = fields.keys().find(|key| !["do", "wait", "end", "said"].contains(&key.as_str())) {
        return Err(format!("{}, and an answer says `do`, `wait` or `end`, never `{other}`", said()));
    }
    let ends = fields.contains_key("end");
    if ends && (fields.contains_key("do") || fields.contains_key("wait")) {
        return Err(format!("{}, and an answer either ends or says what to do, not both", said()));
    }
    if fields.contains_key("said") && !ends {
        return Err(format!("{}, and only an answer that ends says `said`", said()));
    }
    if ends {
        return ending(meta, fields, &said);
    }
    let decisions = match (fields.get("do"), fields.get("wait")) {
        (Some(_), Some(_)) => return Err(format!("{}, and an answer says `do` or `wait`, not both", said())),
        (None, Some(Value::Bool(true))) => Vec::new(),
        (None, Some(_)) => return Err(format!("{}, and `wait` is `true` where it says anything", said())),
        (Some(Value::Array(items)), None) => {
            let mut decisions =
                items.iter().map(|item| decision(meta, item, &said)).collect::<Result<Vec<_>, _>>()?;
            // What it passes on from a step's output is put in its place (`passed`).
            for one in &mut decisions {
                crate::passed::filled_with(&mut one.with, view)
                    .map_err(|why| format!("{}, and {why}", said()))?;
            }
            decisions
        }
        (Some(_), None) => return Err(format!("{}, and `do` is a list of decisions", said())),
        (None, None) => return Err(format!("{}, and an answer says `do`, `wait` or `end`", said())),
    };
    let mut keys = BTreeSet::new();
    let mut fresh = 0;
    for one in &decisions {
        if !keys.insert(one.key.as_str()) {
            return Err(format!("{}, and it decided `{}` twice: a key is one decision", said(), one.key));
        }
        match view.done(&one.key) {
            // One a text's step did, carried over to the behaviour that
            // took the text's place, is shown with no action of its own.
            Some(done) if !done.does.is_empty() && done.does != one.does => {
                return Err(format!(
                    "{}, and `{}` was decided as `{}` before and is `{}` now: a key is one decision, and the same \
                     view gives the same answer",
                    said(),
                    one.key,
                    done.does,
                    one.does
                ));
            }
            Some(_) => {}
            None => fresh += 1,
        }
    }
    if fresh == 0 && view.in_hand() == 0 {
        return Err(format!("{}: it waits, and nothing it asked is in hand: it would wait for ever", said()));
    }
    let most = meta.most_in_hand.unwrap_or(MOST_IN_HAND);
    if view.in_hand() + fresh > most {
        return Err(format!(
            "{}, which would have {} decisions in hand at once, and at most {most} are",
            said(),
            view.in_hand() + fresh
        ));
    }
    if view.done.len() + fresh > most_decided {
        return Err(format!(
            "{}, which would make {} decisions in one run, and at most {most_decided} are made",
            said(),
            view.done.len() + fresh
        ));
    }
    Ok(Answer::Do(decisions))
}

fn ending(meta: &Meta, fields: &Map<String, Value>, said: &dyn Fn() -> String) -> Result<Answer, String> {
    let Some(Value::String(outcome)) = fields.get("end") else {
        return Err(format!("{}, and `end` is the outcome it ends with, as a word", said()));
    };
    if !meta.ends.iter().any(|one| one == outcome) {
        let may = match meta.ends.is_empty() {
            true => "it says no outcome it may end with".to_string(),
            false => format!("it may end with: {}", meta.ends.join(", ")),
        };
        return Err(format!("{}, and `{outcome}` is no outcome of `{}`; {may}", said(), meta.name));
    }
    let given = fields.get("said").cloned().unwrap_or(Value::Object(Map::new()));
    if !given.is_object() {
        return Err(format!("{}, and `said` is a mapping of what it gives", said()));
    }
    Ok(Answer::End { outcome: outcome.clone(), said: given })
}

pub(crate) fn decision(meta: &Meta, item: &Value, said: &dyn Fn() -> String) -> Result<Decision, String> {
    let Value::Object(fields) = item else {
        return Err(format!("{}, and each decision is a mapping of `key`, `do` and `with`", said()));
    };
    const SAYS: &[&str] = &[
        "key",
        "do",
        "with",
        "device",
        "env",
        "watch",
        "must",
        "timeout",
        "each",
        "labels",
        "on_start",
        "on_success",
        "on_fail",
        "on_timeout",
        "on_finish",
        "retry",
        "recoveries",
        "again",
        "finish",
        "when",
        "measure",
        "code",
        "description",
        "holes",
        "desired",
    ];
    if let Some(other) = fields.keys().find(|key| !SAYS.contains(&key.as_str())) {
        return Err(format!("{}, and a decision says {}, never `{other}`", said(), SAYS.join(", ")));
    }
    let Some(Value::String(key)) = fields.get("key") else {
        return Err(format!("{}, and each decision has a `key`, a word unique in its run", said()));
    };
    if key.is_empty() || key.chars().count() > LONGEST_KEY {
        return Err(format!("{}, and a key is 1 to {LONGEST_KEY} characters, `{key}` is not", said()));
    }
    // A step's name with a dot in it is a step inside a task, and a
    // decision's key is the name of the step it is done as.
    if key.contains('.') || key.chars().any(char::is_whitespace) {
        return Err(format!("{}, and a key has no dot and no space in it, `{key}` has", said()));
    }
    let Some(Value::String(does)) = fields.get("do") else {
        return Err(format!("{}, and the decision `{key}` says no action to `do`", said()));
    };
    if !OWN.contains(&does.as_str()) && !meta.does.iter().any(|one| one == does) {
        let mut may: Vec<&str> = meta.does.iter().map(String::as_str).collect();
        may.extend(OWN);
        return Err(format!(
            "{}, and `{does}` is no action `{}` may decide; it may decide: {}",
            said(),
            meta.name,
            may.join(", ")
        ));
    }
    let with = match fields.get("with") {
        None | Some(Value::Null) => Map::new(),
        Some(Value::Object(with)) => with.clone(),
        Some(_) => return Err(format!("{}, and the `with` of `{key}` is a mapping", said())),
    };
    let device = match fields.get("device") {
        None | Some(Value::Null) => None,
        Some(Value::String(device)) if !device.is_empty() => Some(device.clone()),
        Some(_) => return Err(format!("{}, and the `device` of `{key}` is a device's name", said())),
    };
    let env = match fields.get("env") {
        None | Some(Value::Null) => Map::new(),
        Some(Value::Object(env)) => env.clone(),
        Some(_) => return Err(format!("{}, and the `env` of `{key}` is a mapping", said())),
    };
    let watch = match fields.get("watch") {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::Array(rules)) => {
            rules.iter().map(|rule| around::rule(meta, key, rule, said)).collect::<Result<_, _>>()?
        }
        Some(_) => return Err(format!("{}, and the `watch` of `{key}` is a list of rules", said())),
    };
    let must = match fields.get("must") {
        None | Some(Value::Null) => false,
        Some(Value::Bool(must)) => *must,
        Some(_) => return Err(format!("{}, and the `must` of `{key}` is `true` or `false`", said())),
    };
    let timeout = match fields.get("timeout") {
        None | Some(Value::Null) => None,
        Some(Value::String(took)) if is_duration(took) => Some(took.clone()),
        Some(_) => {
            return Err(format!("{}, and the `timeout` of `{key}` is how long, as `90s` or `2m`", said()));
        }
    };
    let labels = match fields.get("labels") {
        None | Some(Value::Null) => Map::new(),
        Some(Value::Object(labels)) if labels.values().all(|one| one.is_string() || one.is_number()) => {
            labels.clone()
        }
        Some(_) => {
            return Err(format!(
                "{}, and the `labels` of `{key}` is a mapping of names to texts or numbers",
                said()
            ));
        }
    };
    let hooks = |list: &str| {
        around::entries(
            meta,
            list,
            key,
            fields.get(list),
            list.ends_with("fail") || list == "on_timeout",
            said,
        )
    };
    let mut decided = Decision {
        key: key.clone(),
        does: does.clone(),
        with,
        device,
        env,
        watch,
        must,
        timeout,
        each: None,
        labels,
        on_start: hooks("on_start")?,
        on_success: hooks("on_success")?,
        on_fail: hooks("on_fail")?,
        on_timeout: hooks("on_timeout")?,
        on_finish: hooks("on_finish")?,
        retry: around::retry(key, fields.get("retry"), said)?,
        recoveries: around::count(fields, "recoveries", key, said)?,
        again: around::flag(fields, "again", key, said)?,
        finish: around::flag(fields, "finish", key, said)?,
        when: around::word(fields, "when", key, said)?,
        measure: around::word(fields, "measure", key, said)?,
        code: around::word(fields, "code", key, said)?,
        description: around::word(fields, "description", key, said)?,
        holes: around::flag(fields, "holes", key, said)?,
        desired: crate::desired::read(fields.get("desired"), key)
            .map_err(|wrong| format!("{}, and {wrong}", said()))?,
    };
    decided.each = each::listed(meta, &decided, fields.get("each"), said)?;
    Ok(decided)
}

/// Whether `took` says how long, as a step's `timeout` does: a whole
/// number and its unit (`500ms`, `90s`, `2m`, `1h`).
pub(crate) fn is_duration(took: &str) -> bool {
    let digits = took.chars().take_while(char::is_ascii_digit).count();
    digits > 0 && ["ms", "s", "m", "h"].contains(&&took[digits..])
}

/// An answer as a sentence shows it: whole where it is short.
fn shown(answer: &Value) -> String {
    let text = answer.to_string();
    match text.chars().count() > 200 {
        true => format!("`{}…`", text.chars().take(200).collect::<String>()),
        false => format!("`{text}`"),
    }
}
