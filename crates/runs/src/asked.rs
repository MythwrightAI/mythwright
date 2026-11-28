//! The pure half of a run a behaviour decides: what it is shown of the run
//! (its view, from the run's step rows), which of an answer's decisions
//! are new, what step each is done as, and what a behaviour's instance is
//! given in place of a text. And the one count the run's row keeps of it:
//! how many times running it was taken up with an asking due.
//!
//! None of it asks anything: the asking, and the doing of what it
//! decided, is the conductor's (`conductor::asked`).

use behaviour::{Answer, Decision, Done, DoneStatus, Hears, Meta, Setting, Stop, View};
use blueprint::{
    Asked, Attachment, Blueprint, Flow, Hook, Param, Span, Step, StepKind, Timing, Trigger, TriggerScope,
    TriggerSource, ValueType, Watch, WatchCond,
};
use journal::Prepared;
use kernel::{Fields, Result};
use serde_json::{Map, Value};

use crate::{StepInfo, StepStatus, Store};

/// What a run is shown: `about` its settings, `words` the words files it
/// reads, `heard` the event it was begun for, `kept` what its instance
/// keeps, `instance` what it runs as, and of `steps` (the run's rows, in
/// the order they began) each that was one of its decisions.
pub fn view(
    about: &Fields,
    words: Map<String, Value>,
    heard: &Value,
    kept: &Fields,
    steps: &[StepInfo],
    instance: Map<String, Value>,
) -> View {
    let done = steps.iter().filter_map(done).collect();
    View {
        about: about.clone(),
        words,
        heard: heard.clone(),
        kept: kept.clone(),
        done,
        instance,
        by: String::new(),
    }
}

/// A step's row as a decision done, where a behaviour decided it.
fn done(step: &StepInfo) -> Option<Done> {
    let does = step.decided.as_ref()?.get("do")?.as_str()?.to_string();
    let (status, output, why) = match step.status {
        StepStatus::Running => (DoneStatus::InHand, Value::Null, None),
        StepStatus::Ok => (DoneStatus::Ended, step.output.clone(), None),
        // What a failed step said as it failed is shown too: who it was
        // that failed, so that another is asked in their place.
        StepStatus::Failed => (DoneStatus::Failed, step.output.clone(), step.error.clone()),
        StepStatus::Cancelled => (DoneStatus::Failed, Value::Null, Some("it was called off".to_string())),
        StepStatus::Skipped => (DoneStatus::Failed, Value::Null, Some("it was passed over".to_string())),
    };
    Some(Done { key: step.step.clone(), does, status, output, why })
}

/// What a step's row says it was decided as, where a behaviour decided it.
pub fn decided(step: &StepInfo) -> Option<Decision> {
    serde_json::from_value(step.decided.clone()?).ok()
}

/// Of what `answer` decided, what is not yet in `view`: what is to be
/// begun. Nothing, for an answer that ends.
pub fn fresh(answer: &Answer, view: &View) -> Vec<Decision> {
    match answer {
        Answer::Do(decisions) => {
            decisions.iter().filter(|one| view.done(&one.key).is_none()).cloned().collect()
        }
        Answer::End { .. } => Vec::new(),
    }
}

/// The step a decision is done as: its id the decision's key, its action
/// what was decided, its arguments what was decided with, written so that
/// nothing in them is read as a hole to fill (`${`). `start` and `call`
/// start what `with.blueprint` names, as `with.as`, with `with.with`.
/// Every decision may fail: what became of it is in the next view, and
/// the behaviour decides what that comes to; but `fail`, which fails the
/// run with what it says, and one that `must` not, which fails the run as
/// a text's step that does not let it fail. What its step's environment holds is handed to
/// it as decided, and what it watches is said as decided, filled only
/// from the step as it runs (`self`).
pub fn step_of(decision: &Decision) -> Step {
    let mut step = once(decision);
    if decision.each.is_some() {
        // Done for each of what the run is handed beside it (`each`, as
        // [`behaviour::each::items`] makes it): an action with the item
        // as its `with`, or the item's decisions one after another, as a
        // text's step over a list is, its items recorded as they go.
        step.for_each = Some(held(EACH));
        step.with = Value::String("${item}".into());
        if decision.does == "each" {
            step.kind = StepKind::Task;
            step.with = Value::Object(Map::new());
            let mut before: Option<String> = None;
            for part in behaviour::each::parts(decision) {
                let mut inner = once(&part);
                let at = serde_json::to_string(&part.key).unwrap_or_default();
                inner.with = Value::String(format!("${{item[{at}].with}}"));
                inner.when = Some(held(&format!("item[{at}]")));
                inner.needs = before.iter().cloned().collect();
                inner.needs_implicit = true;
                before = Some(part.key.clone());
                step.inner.steps.push(inner);
            }
        }
    }
    step
}

/// What a run's decision over a list finds its items by, beside the run's
/// own (`params`, `steps`, …): `behaviour::each::items` of the decision.
pub const EACH: &str = "each";

/// A condition the runner writes itself, so known to read.
fn held(source: &str) -> blueprint::template::Cond {
    let parse = blueprint::template::Cond::parse;
    parse(source).unwrap_or_else(|_| parse("false").expect("a plain word"))
}

/// The step a decision done once is done as.
fn once(decision: &Decision) -> Step {
    let text = |name: &str| decision.with.get(name).and_then(Value::as_str).map(str::to_string);
    let (kind, with, key) = match decision.does.as_str() {
        "start" | "call" => {
            let named = text("blueprint").unwrap_or_default();
            let kind = if decision.does == "start" { StepKind::Spawn(named) } else { StepKind::Call(named) };
            let given = decision.with.get("with").cloned().unwrap_or(Value::Object(Map::new()));
            (kind, given, text("as"))
        }
        does => (StepKind::Do(does.to_string()), Value::Object(decision.with.clone()), None),
    };
    Step {
        id: decision.key.clone(),
        span: Span::default(),
        kind,
        with: literal(with),
        needs: Vec::new(),
        needs_implicit: false,
        when: None,
        timeout: decision
            .timeout
            .as_ref()
            .map(|took| Timing { source: took.clone(), fixed: blueprint::duration::parse(took).ok() }),
        retry: None,
        allow_failure: decision.does != "fail" && !decision.must,
        again: false,
        watch: decision.watch.iter().filter_map(watched).collect(),
        on_start: Vec::new(),
        on_success: Vec::new(),
        on_fail: Vec::new(),
        on_timeout: Vec::new(),
        on_finish: Vec::new(),
        device: decision.device.as_deref().map(literal_text),
        measure: None,
        labels: decision.labels.iter().map(|(name, said)| (name.clone(), literal(said.clone()))).collect(),
        key: key.map(|key| literal_text(&key)),
        environment: text("environment").map(|named| literal_text(&named)),
        for_each: None,
        description: None,
        env: match literal(Value::Object(decision.env.clone())) {
            Value::Object(env) => env,
            _ => Map::new(),
        },
        asks: None,
        fail_code: None,
        inner: Flow::default(),
    }
}

/// A rule a decision's step is watched by, as `behaviour::read` let it
/// through: after so long, an event said.
fn watched(rule: &Value) -> Option<Watch> {
    let after = rule.get("after")?.as_str()?.to_string();
    let fixed = blueprint::duration::parse(&after).ok();
    let hook =
        Hook { action: "emit".into(), with: rule.get("emit")?.clone(), when: None, span: Span::default() };
    Some(Watch { cond: WatchCond::After(Timing { source: after, fixed }), hook, fail: false })
}

/// `value` with every `${` in its texts written as the language writes
/// one that is no hole (`$${`), so that it is handed on as it was decided.
fn literal(value: Value) -> Value {
    match value {
        Value::String(text) => Value::String(literal_text(&text)),
        Value::Array(items) => Value::Array(items.into_iter().map(literal).collect()),
        Value::Object(fields) => {
            Value::Object(fields.into_iter().map(|(key, value)| (key, literal(value))).collect())
        }
        other => other,
    }
}

fn literal_text(text: &str) -> String {
    text.replace("${", "$${")
}

/// What an instance of the behaviour `meta` says of itself is given in
/// place of a text: its settings as params, a handler for each of what it
/// hears whose flow is asked of it, and a main flow asked of it.
/// `permissions` is what the actions it may decide take, as the runner's
/// registry says.
pub fn blueprint_of(meta: &Meta, permissions: Vec<String>) -> Blueprint {
    let asked = || Flow {
        steps: Vec::new(),
        asked: Some(Asked { name: meta.name.clone(), version: meta.version.clone() }),
    };
    let triggers = meta.hears.iter().enumerate().map(|(at, hears)| trigger(hears, at, asked())).collect();
    Blueprint {
        // Named as a cell names it, with its version: what runs it says
        // which behaviour it is, beside a text of the same name.
        name: meta.named(),
        version: Some(meta.version.clone()),
        description: None,
        params: meta.takes.iter().map(param).collect(),
        state: Map::new(),
        permissions: Some(permissions),
        env: meta.env.clone(),
        uses: meta.uses.iter().map(attached).collect(),
        flow: asked(),
        triggers,
        outputs: Map::new(),
        on_success: Vec::new(),
        on_fail: meta.on_fail.iter().filter_map(hook).collect(),
        on_finish: Vec::new(),
        on_stop: meta.stops.iter().map(stop_hook).collect(),
        on_update: meta.carried.then(Vec::new),
        max_parallel: Some(behaviour::MOST_IN_HAND as u32),
        one_at_a_time: meta.one_at_a_time,
        durable: !meta.keeps_nothing,
        span: Span::default(),
    }
}

/// What is attached to a behaviour's instance, as a text's `uses`.
fn attached(used: &behaviour::Use) -> Attachment {
    Attachment {
        key: used.key.clone(),
        blueprint: used.blueprint.clone(),
        with: Value::Object(used.with.clone()),
        span: Span::default(),
    }
}

/// What a behaviour does as its run fails, as a text's `on_fail` hook.
fn hook(said: &Value) -> Option<Hook> {
    let action = said.get("do")?.as_str()?.to_string();
    let with = said.get("with").cloned().unwrap_or(Value::Object(Map::new()));
    Some(Hook { action, with, when: None, span: Span::default() })
}

/// What is done as the instance stops, as a text's `on_stop` is: what it
/// is done with is filled as the instance stops, from its settings and
/// what it keeps, since nothing is asked then.
fn stop_hook(stop: &Stop) -> Hook {
    Hook {
        action: stop.does.clone(),
        with: Value::Object(stop.with.clone()),
        when: None,
        span: Span::default(),
    }
}

/// What a handler of something a behaviour hears is called where it says
/// no name: by its place among what it hears, from 1.
pub fn heard_as(at: usize) -> String {
    format!("heard-{}", at + 1)
}

fn trigger(hears: &Hears, at: usize, flow: Flow) -> Trigger {
    let scope = match hears.scope.as_deref() {
        Some("own") => TriggerScope::Own,
        Some("fleet") => TriggerScope::Fleet,
        Some("target") => TriggerScope::Target,
        _ => TriggerScope::Project,
    };
    let source = match (&hears.at, &hears.poll) {
        (Some(time), _) => TriggerSource::At(time.clone()),
        (None, Some(poll)) => TriggerSource::Poll {
            every_ms: blueprint::duration::parse(&poll.every).unwrap_or(0).max(blueprint::MIN_POLL_MS),
            action: poll.does.clone(),
            with: Value::Object(poll.with.clone()),
        },
        (None, None) => TriggerSource::Event(hears.on.clone()),
    };
    Trigger {
        name: hears.name.clone().filter(|name| !name.is_empty()).unwrap_or_else(|| heard_as(at)),
        source,
        address: hears.matches.clone(),
        when: None,
        scope,
        debounce_ms: None,
        outside: hears.outside,
        turn: hears.turn.clone(),
        flow,
        span: Span::default(),
    }
}

fn param(setting: &Setting) -> Param {
    let ty = match setting.kind.as_str() {
        "text" => ValueType::String,
        "number" => ValueType::Number,
        "flag" => ValueType::Bool,
        "list" => ValueType::List,
        "table" => ValueType::Object,
        other => ValueType::parse(other).unwrap_or(ValueType::Any),
    };
    Param {
        name: setting.name.clone(),
        ty,
        default: setting.default.clone(),
        required: setting.default.is_none(),
        description: (!setting.sentence.is_empty()).then(|| setting.sentence.clone()),
        choices: setting.choices.clone(),
        span: Span::default(),
    }
}

impl Store {
    /// Counts one more time `run` was taken up at a start with an asking
    /// due, and gives back how many times running that now is.
    pub async fn asked_again(&self, run: &str) -> Result<u32> {
        let run = run.to_string();
        self.db
            .call(move |connection| {
                connection
                    .execute_kept("UPDATE runs SET asked_again = asked_again + 1 WHERE id = ?1", [&run])?;
                connection.query_row_kept("SELECT asked_again FROM runs WHERE id = ?1", [&run], |row| {
                    row.get::<_, u32>(0)
                })
            })
            .await
    }

    /// `run` was asked and answered since it was last taken up: the count
    /// begins again.
    pub async fn asked_whole(&self, run: &str) -> Result<()> {
        let run = run.to_string();
        self.db
            .call(move |connection| {
                connection.execute_kept("UPDATE runs SET asked_again = 0 WHERE id = ?1", [&run]).map(|_| ())
            })
            .await
    }
}
