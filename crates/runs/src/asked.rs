//! The pure half of a run a behaviour decides: what it is shown of the run
//! (its view, from the run's step rows), which of an answer's decisions
//! are new, what step each is done as, and what a behaviour's instance is
//! given in place of a text. And the one count the run's row keeps of it:
//! how many times running it was taken up with an asking due.
//!
//! None of it asks anything: the asking, and the doing of what it
//! decided, is the conductor's (`runner::asked`).

use behaviour::ValueType;
use behaviour::{Answer, Decision, Done, DoneStatus, Hears, Meta, Setting, Stop, View};

use crate::holes::Cond;
use crate::model::{
    Asked, Attachment, Flow, Hook, Param, Retry, Shape, Step, StepKind, Timing, Trigger, TriggerScope,
    TriggerSource, Watch, WatchCond,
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
    process: Map<String, Value>,
) -> View {
    let done = steps.iter().filter_map(done).collect();
    View {
        about: about.clone(),
        words,
        heard: heard.clone(),
        kept: kept.clone(),
        done,
        instance: process,
        by: String::new(),
        profile: Value::Null,
        environment: Value::Null,
        run: Map::new(),
        was: Value::Null,
    }
}

/// Where what a decision was decided as keeps which asking decided it
/// (never shown to its behaviour): how many of the run's decisions had
/// ended when it was asked (`ended`), and how many it began (`began`).
pub const ASKED: &str = "asked";

/// What each decision an asking begins keeps of that asking, `rows` being
/// the run's rows it was asked with and `began` how many it begins.
pub fn asking(rows: &[StepInfo], began: usize) -> Value {
    serde_json::json!({ "ended": ended(rows), "began": began })
}

/// How many of the run's decisions have ended, however they ended.
fn ended(rows: &[StepInfo]) -> usize {
    rows.iter().filter(|row| row.decided.is_some() && row.status.is_settled()).count()
}

/// Whether a run taken up after a stop, with `rows` as it was left, has
/// its last asking's answer in hand: an asking made once everything that
/// has ended had ended, every decision it began a row still in hand. Then
/// it is not asked again as it is taken up. The view it would be shown is
/// that asking's with what it decided in hand, which a run never stopped
/// is never shown: it is asked next when one of them ends. A behaviour
/// that reads a decision in its view as done, in hand or not, would do
/// what follows it at once (card 889: a reminder told as the daemon came
/// back, not when its wait was over). Where an asking began more than is
/// in hand (one whose record was held when the daemon stopped), or a
/// decision says nothing of its asking (decided by a program from before
/// this was kept), the run is asked again, as it always was.
pub fn answered(rows: &[StepInfo]) -> bool {
    let ended = ended(rows) as u64;
    let asked: Vec<&Value> = rows
        .iter()
        .filter(|row| !row.status.is_settled())
        .filter_map(|row| row.decided.as_ref()?.get(ASKED))
        .filter(|asked| asked["ended"].as_u64().is_some_and(|then| then >= ended))
        .collect();
    asked.iter().any(|one| {
        let began = asked.iter().filter(|other| other["ended"] == one["ended"]).count() as u64;
        one["began"].as_u64().is_some_and(|all| all <= began)
    })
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
    let duration_ms = step.finished.map(|finished| finished - step.started);
    Some(Done { key: step.step.clone(), does, status, output, why, attempts: step.attempt, duration_ms })
}

/// What is kept and shown of what a step was decided as once it has
/// ended, and all that is handed of it while it is in hand to whoever its
/// run is kept from (`handed`): its key and action. Its `with` is made of
/// what the run heard (a record of a table kept private, a prompt), and is
/// what it is taken up as while it is in hand, and nothing after.
pub fn key_and_action(decided: &Value) -> Value {
    serde_json::json!({ "key": decided["key"], "do": decided["do"] })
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
/// start what `with.behaviour` names, as `with.as`, with `with.with`.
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
        // as its `with`, a child started or called for each, or the item's
        // decisions one after another, as a text's step over a list is,
        // its items recorded as they go.
        step.for_each = Some(held(EACH));
        step.with = Value::String("${item}".into());
        if matches!(step.kind, StepKind::Call(_) | StepKind::Spawn(_)) {
            listed(&mut step, decision, "item");
        }
        if decision.does == "each" {
            step.kind = StepKind::Task;
            step.with = Value::Object(Map::new());
            let mut before: Option<String> = None;
            for part in behaviour::each::parts(decision) {
                let mut inner = once(&part);
                let at = serde_json::to_string(&part.key).unwrap_or_default();
                let item = format!("item[{at}]");
                inner.with = Value::String(format!("${{{item}.with}}"));
                if matches!(inner.kind, StepKind::Call(_) | StepKind::Spawn(_)) {
                    listed(&mut inner, &part, &format!("{item}.with"));
                }
                // Left out of an item, it is passed over for that item; and
                // where it says a condition of its own, that too is asked.
                let guard = match &part.when {
                    Some(when) => {
                        format!("{item} && ({})", when.trim().trim_start_matches("${").trim_end_matches('}'))
                    }
                    None => item.clone(),
                };
                inner.when = Some(held(&guard));
                inner.needs = before.iter().cloned().collect();
                inner.needs_implicit = true;
                before = Some(part.key.clone());
                step.inner.steps.push(inner);
            }
        }
    }
    step
}

/// A child started or called for each of a list: what each item (`at`,
/// said over the decision's `with`) names, is handed and is called
/// (`as`), or `<key>#<position>` where nothing says what it is called.
fn listed(step: &mut Step, decision: &Decision, at: &str) {
    let named = format!("${{{at}.blueprint}}");
    step.kind = match step.kind {
        StepKind::Call(_) => StepKind::Call(named),
        _ => StepKind::Spawn(named),
    };
    step.with = Value::String(format!("${{{at}.with}}"));
    let says_as = decision.with.contains_key("as")
        || decision
            .each
            .iter()
            .flatten()
            .any(|item| item.get("as").is_some() || item.pointer("/with/as").is_some());
    step.key = says_as.then(|| format!("${{{at}.as}}"));
}

/// A condition a decision says, as the runner reads one: nothing where it
/// says none, and why where it cannot be read ([`unreadable`]).
fn condition(when: Option<&String>) -> Option<Cond> {
    when.and_then(|when| Cond::parse(when).ok())
}

/// Why a condition `decision` says cannot be read, where one cannot: its
/// own, or one of what is done around it or of a rule that watches it.
/// Asked of each decision as it is read, so that one the runner cannot
/// read fails its run saying so, and is never passed over by it.
pub fn unreadable(decision: &Decision) -> Option<String> {
    let entries = [
        &decision.on_start,
        &decision.on_success,
        &decision.on_fail,
        &decision.on_timeout,
        &decision.on_finish,
    ];
    let conditions = std::iter::once(decision.when.clone())
        .chain(
            entries
                .into_iter()
                .flatten()
                .map(|entry| entry.get("when").and_then(Value::as_str).map(str::to_string)),
        )
        .chain(
            decision.watch.iter().map(|rule| rule.get("when").and_then(Value::as_str).map(str::to_string)),
        );
    for when in conditions.flatten() {
        if let Err(unread) = Cond::parse(&when) {
            return Some(format!(
                "the condition `{when}` of `{}` cannot be read: {}",
                decision.key, unread.message
            ));
        }
    }
    let pattern = decision.watch.iter().filter_map(|rule| rule.get("log").and_then(Value::as_str));
    for log in pattern {
        if regex_lite::Regex::new(log).is_err() {
            return Some(format!(
                "the rule `log: {log}` that `{}` is watched by is no pattern",
                decision.key
            ));
        }
    }
    None
}

/// What a decision's lists of entries are done as: each an action, what
/// it is done with, filled as it is done, and when.
pub fn hooks(entries: &[Value]) -> Vec<Hook> {
    entries.iter().filter_map(hook).collect()
}

/// What is done as a step's or a run's entry, as a text's hook: an action
/// of its behaviour's, or one of the runner's own, or a word that says
/// what becomes of a step that failed.
fn hook(said: &Value) -> Option<Hook> {
    let action = said.get("do")?.as_str()?.to_string();
    let with = said.get("with").cloned().unwrap_or(Value::Object(Map::new()));
    let when = said.get("when").and_then(Value::as_str).and_then(|when| Cond::parse(when).ok());
    Some(Hook { action, with, when })
}

/// How a step is tried again, as a decision's `retry` says it: as a
/// text's, once a second apart and twice as long each time, never more
/// than five minutes, where it says none of that.
fn retried(said: &Value) -> Option<Retry> {
    let millis = |name: &str, unless: u64| {
        said.get(name)
            .and_then(Value::as_str)
            .and_then(|took| kernel::duration::parse(took).ok())
            .unwrap_or(unless)
    };
    Some(Retry {
        max: said.get("max")?.as_u64()? as u32,
        backoff_ms: millis("backoff", 1_000),
        factor: said.get("factor").and_then(Value::as_f64).unwrap_or(2.0),
        max_backoff_ms: millis("max_backoff", 300_000),
    })
}

/// What a run's decision over a list finds its items by, beside the run's
/// own (`params`, `steps`, …): `behaviour::each::items` of the decision.
pub const EACH: &str = "each";

/// A condition the runner writes itself, so known to read.
fn held(source: &str) -> Cond {
    let parse = Cond::parse;
    parse(source).unwrap_or_else(|_| parse("false").expect("a plain word"))
}

/// The step a decision done once is done as.
fn once(decision: &Decision) -> Step {
    let text = |name: &str| decision.with.get(name).and_then(Value::as_str).map(str::to_string);
    // What it is handed is as it was decided, `${` and all, unless it says
    // its holes are to be filled (`holes`).
    let kept = |value: Value| if decision.holes { value } else { literal(value) };
    let kept_text = |text: &str| if decision.holes { text.to_string() } else { literal_text(text) };
    let (kind, with, key) = match decision.does.as_str() {
        "start" | "call" => {
            // A blueprint loaded before its decisions said `blueprint` names
            // the one it calls as `behaviour`, and is read alike.
            let named = text("blueprint").or_else(|| text("behaviour")).unwrap_or_default();
            let kind = if decision.does == "start" { StepKind::Spawn(named) } else { StepKind::Call(named) };
            let given = decision.with.get("with").cloned().unwrap_or(Value::Object(Map::new()));
            (kind, given, text("as"))
        }
        does => (StepKind::Do(does.to_string()), Value::Object(decision.with.clone()), None),
    };
    Step {
        id: decision.key.clone(),
        kind,
        with: kept(with),
        needs: Vec::new(),
        needs_implicit: false,
        when: condition(decision.when.as_ref()),
        timeout: decision
            .timeout
            .as_ref()
            .map(|took| Timing { source: took.clone(), fixed: kernel::duration::parse(took).ok() }),
        retry: decision.retry.as_ref().and_then(retried),
        recoveries: decision.recoveries.map(|most| most.min(u64::from(u32::MAX)) as u32),
        allow_failure: decision.does != "fail" && !decision.must,
        again: decision.again,
        finish: decision.finish,
        watch: decision.watch.iter().filter_map(watched).collect(),
        on_start: hooks(&decision.on_start),
        on_success: hooks(&decision.on_success),
        on_fail: hooks(&decision.on_fail),
        on_timeout: hooks(&decision.on_timeout),
        on_finish: hooks(&decision.on_finish),
        device: decision.device.as_deref().map(kept_text),
        measure: decision.measure.clone(),
        labels: decision.labels.iter().map(|(name, said)| (name.clone(), kept(said.clone()))).collect(),
        key: key.map(|key| kept_text(&key)),
        environment: text("environment").map(|named| kept_text(&named)),
        for_each: None,
        description: decision.description.clone(),
        env: match kept(Value::Object(decision.env.clone())) {
            Value::Object(env) => env,
            _ => Map::new(),
        },
        asks: None,
        fail_code: decision.code.clone(),
        inner: Flow::default(),
    }
}

/// A rule a decision's step is watched by, as `behaviour::read` let it
/// through: once after so long, every so often, or on a line the step
/// prints; saying an event or doing an action; and failing the step
/// where it says so.
fn watched(rule: &Value) -> Option<Watch> {
    let timing =
        |source: &str| Timing { source: source.to_string(), fixed: kernel::duration::parse(source).ok() };
    let text = |name: &str| rule.get(name).and_then(Value::as_str);
    let cond = match (text("after"), text("every"), text("log")) {
        (Some(after), _, _) => WatchCond::After(timing(after)),
        (_, Some(every), _) => WatchCond::Every(timing(every)),
        (_, _, Some(log)) => WatchCond::Log(log.to_string()),
        _ => return None,
    };
    let when = text("when").and_then(|when| Cond::parse(when).ok());
    let hook = match (rule.get("emit"), text("do")) {
        (Some(emit), _) => Hook { action: "emit".into(), with: emit.clone(), when },
        (None, Some(does)) => Hook {
            action: does.to_string(),
            with: rule.get("with").cloned().unwrap_or(Value::Object(Map::new())),
            when,
        },
        _ => return None,
    };
    let fail = rule.get("fail").and_then(Value::as_bool).unwrap_or(false);
    Some(Watch { cond, hook, fail })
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
pub fn shape_of(meta: &Meta, permissions: Vec<String>) -> Shape {
    let asked = || Flow {
        steps: Vec::new(),
        asked: Some(Asked { name: meta.name.clone(), version: meta.version.clone() }),
    };
    let triggers = meta.hears.iter().enumerate().map(|(at, hears)| trigger(hears, at, asked())).collect();
    Shape {
        // Named as a cell names it, with its version: what runs it says
        // which behaviour it is, beside a text of the same name.
        name: meta.named(),
        version: Some(meta.version.clone()),
        description: None,
        params: meta.takes.iter().map(param).collect(),
        state: meta.keeps.clone(),
        permissions: Some(permissions),
        requires: meta.requires.clone(),
        env: meta.env.clone(),
        uses: meta.uses.iter().map(attached).collect(),
        flow: asked(),
        triggers,
        outputs: Map::new(),
        on_success: hooks(&meta.on_success),
        on_fail: hooks(&meta.on_fail),
        on_finish: hooks(&meta.on_finish),
        on_stop: meta.stops.iter().map(stop_hook).collect(),
        on_held: meta.held.iter().map(stop_hook).collect(),
        on_goes_on: meta.goes_on.iter().map(stop_hook).collect(),
        on_update: (meta.carried || !meta.on_update.is_empty()).then(|| hooks(&meta.on_update)),
        in_place: meta.in_place,
        asked_on_update: meta.asked_as_carried,
        max_parallel: Some(meta.most_in_hand.unwrap_or(behaviour::MOST_IN_HAND) as u32),
        one_at_a_time: meta.one_at_a_time,
        durable: !meta.keeps_nothing,
    }
}

/// What is attached to a behaviour's instance, as a text's `uses`.
fn attached(used: &behaviour::Use) -> Attachment {
    Attachment {
        key: used.key.clone(),
        behaviour: used.behaviour.clone(),
        with: Value::Object(used.with.clone()),
    }
}

/// What is done as the instance stops, as a text's `on_stop` is: what it
/// is done with is filled as the instance stops, from its settings and
/// what it keeps, since nothing is asked then.
fn stop_hook(stop: &Stop) -> Hook {
    let when = stop.when.as_deref().and_then(|when| Cond::parse(when).ok());
    Hook { action: stop.does.clone(), with: Value::Object(stop.with.clone()), when }
}

/// How often at most something outside is looked at (`Hears.poll`).
pub const MIN_POLL_MS: u64 = 5_000;

/// How often at most a handler on a timer is begun (`Hears.every`).
pub const MIN_EVERY_MS: u64 = 1_000;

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
        Some("tree") => TriggerScope::Tree,
        _ => TriggerScope::Project,
    };
    let millis = |took: &String| kernel::duration::parse(took).ok();
    let source = match (&hears.at, &hears.poll) {
        (Some(time), _) => TriggerSource::At(time.clone()),
        (None, None) if hears.every.as_ref().and_then(millis).is_some() => {
            TriggerSource::Every(hears.every.as_ref().and_then(millis).unwrap_or(0).max(MIN_EVERY_MS))
        }
        (None, Some(poll)) => TriggerSource::Poll {
            every_ms: kernel::duration::parse(&poll.every).unwrap_or(0).max(MIN_POLL_MS),
            action: poll.does.clone(),
            with: Value::Object(poll.with.clone()),
        },
        (None, None) => TriggerSource::Event(hears.on.clone()),
    };
    Trigger {
        name: hears.name.clone().filter(|name| !name.is_empty()).unwrap_or_else(|| heard_as(at)),
        source,
        address: hears.matches.clone(),
        when: hears.when.as_deref().and_then(|when| Cond::parse(when).ok()),
        scope,
        debounce_ms: hears.debounce.as_ref().and_then(millis),
        outside: hears.outside,
        turn: hears.turn.clone(),
        paused: hears.paused.clone().filter(|paused| !paused.trim().is_empty()),
        flow,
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
        required: setting.default.is_none() && !setting.optional,
        description: (!setting.sentence.is_empty()).then(|| setting.sentence.clone()),
        choices: setting.choices.clone(),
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
