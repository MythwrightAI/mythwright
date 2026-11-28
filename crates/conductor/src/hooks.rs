//! What is done around a run and an instance, and what watches a step.
//!
//! A behaviour says what is done as a run of it fails, however it fails
//! (`Meta.on_fail`), and as its instance is stopped (`Meta.stops`): each a
//! list of actions done one after another, an entry that fails said and
//! the rest done. How far each list has come is written as each entry is
//! done ([`Around`]), in the run's record or, for a stop, which has no run,
//! in the instance's own row, so that taken up after a restart none is
//! done twice. And what a decision says is watched while it runs: what a
//! rule does once the step has run so long ([`watch`]).

use std::sync::Arc;
use std::time::Duration;

use runs::{Hook, Step};

use kernel::{Cancel, Fields};
use runs::holes;
use runs::{Say, StepStatus, to_say};
use serde_json::{Value, json};

use crate::run::RunCx;
use crate::step::{Call, dispatch, view, with_self};
use runs::sink::{Sink, log_id};

/// What is said of a hook that could not be done.
fn could_not(cx: &RunCx, step: &str, hook: &Hook, error: String) -> Say {
    let source = cx.about((!step.is_empty()).then_some(step));
    to_say("hook.failed", source, json!({ "action": hook.action, "error": error }))
}

/// Why an entry could not be done.
enum Unentered {
    /// As it is written: its `with` could not be read.
    Written(String),
    /// Its action failed.
    Failed(String),
}

/// Does one entry of a list, whichever list it is, as a run ends or one
/// that is done by itself; or what a rule that watches a step does as it
/// fires (`rule`). `since` says it may have been under way when the
/// conductor stopped, and is the journal's last number before it began,
/// where that is known: an event it said after that is not said again,
/// and an action is told it is being done again.
#[allow(clippy::too_many_arguments)]
async fn enter(
    cx: &RunCx,
    step: &str,
    hook: &Hook,
    scope: &Fields,
    cancel: Option<Cancel>,
    since: Option<Option<u64>>,
    entry: Option<usize>,
    list: Option<(&'static str, usize)>,
    attempt: u32,
    rule: Option<(usize, usize)>,
) -> Result<(), Unentered> {
    let args = match holes::render(&hook.with, scope) {
        Ok(Value::Object(args)) => args,
        Ok(Value::Null) => Fields::new(),
        Ok(other) => {
            return Err(Unentered::Written(format!("`with` must produce a mapping, got {other}")));
        }
        Err(err) => return Err(Unentered::Written(format!("`with`: {err}"))),
    };
    if let (Some(after), "emit") = (since, hook.action.as_str())
        && crate::intrinsic::entry_said(cx, step, &args, after, list).await
    {
        return Ok(());
    }
    if let (Some(rule), "emit") = (rule, hook.action.as_str())
        && crate::intrinsic::rule_said(cx, step, &args, rule).await
    {
        return Ok(());
    }
    let journal = cx.engine.own().clone();
    let source = cx.about((!step.is_empty()).then_some(step));
    let sink = Sink::new(journal, cx.engine.logs().clone(), log_id(&cx.run_id, step), source);
    let call = Call {
        cx,
        step,
        attempt,
        scope,
        sink: Arc::new(sink),
        cancel: cancel.unwrap_or_else(|| cx.live.cancel.child()),
        env: &Fields::new(),
        with: &hook.with,
        saved: None,
        element: None,
        device: None,
        again: since.is_some(),
        entry,
        list,
        rule,
        around: true,
        limit: None,
    };
    match dispatch(call, &hook.action, args).await {
        Ok(_) => Ok(()),
        Err(error) => Err(Unentered::Failed(error.message)),
    }
}

/// How far what is done as a run fails, or as an instance stops, has
/// come: which entries were done.
///
/// It is kept in the run's own record (the instance's, for a stop),
/// written as each entry is done, so that one taken up among them after a
/// restart goes on from the next entry and does none twice; the one it was
/// in the middle of is done again, looking first for an event it had said.
/// Nothing is written for a run with nothing done as it ends, nor for one
/// that keeps nothing as it goes; and nothing is read but when one is
/// taken up.
#[derive(Clone, Debug, Default)]
pub(crate) struct Around {
    /// Entries done, in the order they are done.
    end: usize,
    /// The journal's last number when this was last kept.
    at: Option<u64>,
    /// The entry it has come to may have been under way at the stop.
    taken_up: bool,
    /// Why its instance is being stopped, for what is done as it stops:
    /// kept with the first of what is kept, for whoever finishes it.
    why: Option<String>,
    /// Why a list that ends at the first entry that cannot be done has
    /// ended, where it has: taken up after that, it has failed, and the
    /// entry is not done again to find that out.
    failed: Option<String>,
    /// Where another journal had got to as the entry it has come to was
    /// about to say something there ([`keep_elsewhere`]).
    elsewhere: Option<Value>,
}

/// Entries are numbered after any there could be as a step started, which
/// a step's records from before kept below this.
const AT_THE_END: usize = 1 << 16;

/// The record that says entry `entry` of what is done around `step` (the
/// run, with no step; the instance, with no run) is done: what something
/// it sets is written with.
pub(crate) fn done_entry(cx: &RunCx, step: String, entry: usize) -> runs::Done {
    let (start, done) = (entry < AT_THE_END, entry % AT_THE_END + 1);
    // What is done as an instance stops is done in no run: how far it
    // has come is in the instance's own row.
    if cx.run_id.is_empty() {
        return runs::Done::Stopping { instance: cx.live.id.clone(), done };
    }
    runs::Done::Entry { run: cx.run_id.clone(), step: (!step.is_empty()).then_some(step), start, done }
}

/// What is kept of what is done around `step` (of the run, with no
/// step; of the instance as it stops, with no run), as it is written.
async fn kept_around(cx: &RunCx, step: &str) -> kernel::Result<Value> {
    let store = &cx.engine.inner.store;
    match cx.run_id.is_empty() {
        // What is done as an instance stops is done in no run.
        true => store.kept_stop(&cx.live.id).await,
        false => store.kept_hooks(&cx.run_id, (!step.is_empty()).then_some(step)).await,
    }
}

/// What `step`'s action gave, where its record says it acted: a `set`,
/// `keep` or `drop` writes that with what it sets, in one write, so that
/// taken up after a stop it is not done again (`runs::Done::Step`).
pub(crate) async fn acted(cx: &RunCx, step: &str) -> Option<Value> {
    let kept = kept_around(cx, step).await.ok()?;
    let acted = kept.get("acted").filter(|acted| acted["ok"] == true)?;
    Some(acted["output"].clone())
}

/// Keeps `place` with how far what is done around `step` has come:
/// where another journal had got to as an entry is about to say
/// something there, and which entry. Kept until that entry is done.
pub(crate) async fn keep_elsewhere(cx: &RunCx, step: &str, place: Value) -> kernel::Result<()> {
    let mut kept = kept_around(cx, step).await?;
    if !kept.is_object() {
        kept = json!({});
    }
    kept["elsewhere"] = place;
    let store = &cx.engine.inner.store;
    match cx.run_id.is_empty() {
        true => store.save_stop(&cx.live.id, kept).await,
        false => store.save_hooks(&cx.run_id, (!step.is_empty()).then_some(step), kept).await,
    }
}

/// Keeps where a journal had got to as the `nth` firing of rule `index`
/// that watches `step` is about to say something there. Kept for the
/// try of the step, which is all that is kept of a rule, and taken away
/// with the rest when another try begins: done again after a stop, the
/// step's rules fire again from its new beginning, and the same firing
/// finds what it had said ([`crate::intrinsic::rule_said`]). Kept by
/// itself, since the step's own action may keep something beside it in
/// the same moment.
pub(crate) async fn keep_watched(
    cx: &RunCx,
    step: &str,
    (index, nth): (usize, usize),
    place: Value,
) -> kernel::Result<()> {
    let path = format!("$.watched.\"{index}/{nth}\"");
    cx.engine.inner.store.keep_at(&cx.run_id, step, path, place).await
}

/// What [`keep_watched`] kept of that firing, where anything was.
pub(crate) async fn kept_watched(cx: &RunCx, step: &str, (index, nth): (usize, usize)) -> Option<Value> {
    let kept = kept_around(cx, step).await.ok()?;
    kept["watched"].get(format!("{index}/{nth}")).filter(|place| !place.is_null()).cloned()
}

/// What [`keep_elsewhere`] kept, where it is still there.
pub(crate) async fn kept_elsewhere(cx: &RunCx, step: &str) -> Option<Value> {
    kept_around(cx, step).await.ok()?.get("elsewhere").filter(|place| !place.is_null()).cloned()
}

impl Around {
    /// What was kept of a step that is being taken up; of the run, with
    /// no step.
    pub(crate) async fn kept(cx: &RunCx) -> Around {
        let kept = kept_around(cx, "").await.unwrap_or(Value::Null);
        // A run with nothing kept had not come to its ending when the
        // conductor stopped, however long ago it was taken up: nothing of
        // what is done there had begun, and none of it is done again.
        // And so with a stop of which only its having begun is kept.
        if kept.is_null() || kept.get("end").is_none() {
            return Around::default();
        }
        Around {
            end: kept["end"].as_u64().unwrap_or(0) as usize,
            at: Some(kept["at"].as_u64().unwrap_or(0)),
            taken_up: true,
            why: None,
            failed: kept["failed"].as_str().map(str::to_string),
            elsewhere: kept.get("elsewhere").filter(|place| !place.is_null()).cloned(),
        }
    }

    async fn write(&self, cx: &RunCx, step: &str, says: Vec<Say>) {
        let mut kept = json!({ "end": self.end, "at": self.at });
        if let Some(why) = &self.why {
            kept["why"] = json!(why);
        }
        if let Some(failed) = &self.failed {
            kept["failed"] = json!(failed);
        }
        if let Some(place) = &self.elsewhere {
            kept["elsewhere"] = place.clone();
        }
        let store = &cx.engine.inner.store;
        let of = (!step.is_empty()).then_some(step);
        let _ = match (cx.run_id.is_empty(), says.is_empty()) {
            (true, true) => store.save_stop(&cx.live.id, kept).await,
            (true, false) => store.save_stop_saying(&cx.live.id, kept, says).await,
            (false, true) => store.save_hooks(&cx.run_id, of, kept).await,
            (false, false) => store.save_hooks_saying(&cx.run_id, of, kept, says).await,
        };
    }

    async fn keep(&mut self, cx: &RunCx, step: &str) {
        self.keep_saying(cx, step, None).await;
    }

    /// Keeps how far it has come, and says with it, in the same write,
    /// that the entry just done could not be: kept and then said, or said
    /// and then kept, a conductor stopped between the two did the entry
    /// again and it was said twice. Where nothing is kept it is said by
    /// itself.
    async fn keep_saying(&mut self, cx: &RunCx, step: &str, unsaid: Option<Say>) {
        // Whatever entry kept where another journal had got to is done.
        self.elsewhere = None;
        match cx.kept() {
            true => {
                self.at = Some(cx.engine.own().last_seq());
                self.write(cx, step, unsaid.into_iter().collect()).await;
            }
            false => {
                if let Some(could_not) = unsaid {
                    could_not.tell(cx.engine.own()).await;
                }
            }
        }
    }

    /// Keeps that what a run does as it ends has begun, before the first
    /// of it is: a run taken up after that goes on from the entry it had
    /// come to, which may have been under way; one taken up before it has
    /// nothing kept, and does all of it for the first time.
    pub(crate) async fn begin(&mut self, cx: &RunCx) {
        if !self.taken_up {
            self.keep(cx, "").await;
        }
    }

    /// What is done as a run ends: `hooks` are the whole of the list
    /// called `list`, each done from the entry it had come to. The last is
    /// kept only where it could not be done: otherwise the record of the
    /// ending says as much as keeping it would.
    pub(crate) async fn ending(&mut self, cx: &RunCx, list: &'static str, hooks: &[Hook], scope: &Fields) {
        for (index, hook) in hooks.iter().enumerate().skip(self.end) {
            let since = std::mem::take(&mut self.taken_up).then_some(self.at);
            let (counted, of) = (Some(AT_THE_END + index), Some((list, index)));
            let unsaid = enter(cx, "", hook, scope, None, since, counted, of, 0, None)
                .await
                .err()
                .map(|(Unentered::Written(error) | Unentered::Failed(error))| could_not(cx, "", hook, error));
            self.end = index + 1;
            // The last is kept too where it could not be done: that is
            // said with it, and the record of the ending says nothing of it.
            if unsaid.is_some() || index + 1 < hooks.len() {
                self.keep_saying(cx, "", unsaid).await;
            }
        }
    }
}

impl Around {
    /// Says that this is what an instance does as it stops, and why it
    /// is being stopped: kept with the note that its stop has begun,
    /// where this is the beginning of it.
    pub(crate) fn stopping(&mut self, why: &str) {
        if !self.taken_up {
            self.why = Some(why.to_string());
        }
    }

    /// Does a list that is done by itself and in no run: what is done as an
    /// instance stops (`on_stop`). From the entry it had come to, each kept
    /// as it is done: taken up after a restart, none is done twice, and
    /// the one it was in the middle of is done again looking first for an
    /// event it had said. That it has begun is kept before the first of
    /// it that is done, as a run keeps that its ending has
    /// ([`Around::begin`]); a list none of which is done keeps nothing.
    ///
    /// `scope` is read afresh for each entry, so that one sees what the
    /// one before set: taken up among them it could see nothing else.
    /// Where `strict`, the first entry that cannot be done ends it, and
    /// that is why; otherwise one that cannot be done is said and the
    /// rest are done.
    pub(crate) async fn alone(
        &mut self,
        cx: &RunCx,
        list: &'static str,
        hooks: &[Hook],
        scope: impl Fn() -> Fields,
        cancel: Cancel,
        strict: bool,
    ) -> Result<(), String> {
        // Taken up after it had ended at an entry that could not be done:
        // it has failed, as it said then.
        if let Some(why) = self.failed.take() {
            return Err(why);
        }
        let mut begun = self.taken_up;
        for (index, hook) in hooks.iter().enumerate().skip(self.end) {
            let scope = scope();
            if !begun {
                self.keep(cx, "").await;
                begun = true;
            }
            let since = std::mem::take(&mut self.taken_up).then_some(self.at);
            let (counted, of) = (Some(AT_THE_END + index), Some((list, index)));
            let entered =
                enter(cx, "", hook, &scope, Some(cancel.clone()), since, counted, of, 0, None).await;
            let wrong = |what: &str| format!("`{list}` entry {}, `{}`: {what}", index + 1, hook.action);
            match entered {
                Ok(_) => {}
                // As it is written, it never began: that is the list's
                // failing where it is strict, and nothing was done.
                Err(Unentered::Written(error)) if strict => return Err(wrong(&error)),
                Err(Unentered::Failed(error)) if strict => {
                    // That it could not be done is said in the write that
                    // keeps why the list ended here.
                    let why = wrong(&error);
                    (self.end, self.failed) = (index + 1, Some(why.clone()));
                    self.keep_saying(cx, "", Some(could_not(cx, "", hook, error))).await;
                    return Err(why);
                }
                Err(Unentered::Written(error) | Unentered::Failed(error)) => {
                    self.end = index + 1;
                    self.keep_saying(cx, "", Some(could_not(cx, "", hook, error))).await;
                    continue;
                }
            }
            self.end = index + 1;
            self.keep(cx, "").await;
        }
        self.taken_up = false;
        Ok(())
    }
}

pub(crate) use runs::ran::timed;

/// Watches a running step, timed as [`timed`] says from when it began
/// (`started`, on the conductor's clock): what each rule does is done once
/// its time has come, once. It never ends of itself; it is dropped as the
/// step ends.
pub(crate) async fn watch(
    cx: &RunCx,
    step: &Step,
    (timed, started): (&[Option<u64>], i64),
    scope: &Fields,
    cancel: Cancel,
) -> std::convert::Infallible {
    let clock = cx.engine.own().clock().clone();
    // When each rule is due, in milliseconds since the step started, until
    // it has fired.
    let mut due: Vec<Option<u64>> = timed.to_vec();
    loop {
        let elapsed = (clock.now_ms() - started).max(0) as u64;
        let next = due.iter().enumerate().filter_map(|(index, at)| at.map(|at| (at, index))).min();
        let firing = match next {
            Some((at, index)) if at <= elapsed => {
                due[index] = None;
                index
            }
            Some((at, _)) => {
                clock.sleep(Duration::from_millis(at - elapsed)).await;
                continue;
            }
            None => return std::future::pending().await,
        };
        let rule = &step.watch[firing];
        let running = view(StepStatus::Running, &Value::Null, None, 0, clock.now_ms() - started);
        let hook_scope = with_self(scope, &step.id, running);
        let rule_of = Some((firing, 1));
        let entered =
            enter(cx, &step.id, &rule.hook, &hook_scope, Some(cancel.clone()), None, None, None, 0, rule_of);
        // Nothing is kept of a rule that this could be said with.
        if let Err(Unentered::Written(error) | Unentered::Failed(error)) = entered.await {
            could_not(cx, &step.id, &rule.hook, error).tell(cx.engine.own()).await;
        }
    }
}
