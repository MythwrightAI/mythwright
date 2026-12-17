//! The built-in `wait`: for a while, until what this instance started has
//! ended, or until an event; and an event that answers an operation the
//! step handed to another side (`replies_to`), looked up where it was said
//! before anybody waited, then followed.

use journal::EventQuery;
use kernel::{Fields, duration};
use runs::again::Patience;
use runs::holes::Cond;
use runs::{Step, StepKind};
use serde_json::{Value, json};

use crate::action::ActionError;
use crate::intrinsic::{announce, say};
use crate::run::RunCx;
use crate::step::{Call, Done};

/// Whether `step` is a wait that keeps where it is in its own record: one
/// over a list keeps where its list is there ([`crate::action::Left`]).
pub(crate) fn is_wait(step: &Step) -> bool {
    matches!(&step.kind, StepKind::Do(name) if name == "wait") && step.for_each.is_none()
}

/// What a wait that begins is written down with, in the write that says
/// it began: when that was, which how long it waits is counted from, and
/// where in the journals it listens from. Taken up after a stop it goes by
/// both, so it hears what was said meanwhile and ends when it was going to.
///
/// Under names of their own, and not as the `cursor` a wait that says
/// something keeps once it listens: that is how it knows, taken up, that
/// it may have said it.
///
/// A wait that answers to its own operation (`replies_to: own`) is given
/// one as it first begins, and keeps it (`operation`) over every try and
/// every start after: what it says names it, and an answer to any try is
/// an answer to it.
pub(crate) fn begins(cx: &RunCx, step: &Step, operation: Option<&Value>) -> Value {
    let mut begins = json!({ "from": cx.engine.own().now_ms() });
    if step.with.get("replies_to").and_then(Value::as_str) == Some(OWN) {
        begins["operation"] = operation.cloned().unwrap_or_else(|| json!(kernel::id::operation()));
    }
    if step.with.get("for").is_none() {
        // Where it was placed as it was begun, beside what was decided
        // with it (`crate::asked`), or here.
        let placed = cx.decided.placed(&step.id);
        begins["placed"] = placed.unwrap_or_else(|| cx.engine.inner.factory.now().kept());
    }
    begins
}

/// What `replies_to` says to answer to the operation the wait's own `say` names.
const OWN: &str = "own";

pub(crate) async fn wait(call: Call<'_>, args: Fields) -> Result<Done, ActionError> {
    let cx = call.cx;
    let journal = cx.engine.own();
    let clock = journal.clock().clone();
    let millis = |key: &str| -> Result<Option<u64>, ActionError> {
        match args.get(key).and_then(Value::as_str) {
            Some(text) => {
                duration::parse(text).map(Some).map_err(|err| ActionError::new(format!("`{key}`: {err}")))
            }
            None => Ok(None),
        }
    };
    let (pause, timeout) = (millis("for")?, millis("timeout")?);
    let pattern = args.get("event").and_then(Value::as_str);
    let everywhere = match args.get("scope").and_then(Value::as_str) {
        None | Some("project") => false,
        Some("fleet") => true,
        Some(other) => {
            return Err(ActionError::new(format!(
                "`scope` says whose events a wait hears: `project`, its own project's and the factory's own, \
                 which is the usual; or `fleet`, every project's. `{other}` is neither"
            )));
        }
    };
    let saved = call.saved.clone().unwrap_or(Value::Null);
    // The operation it answers to, kept in every place it writes down where it is.
    let operation = saved.get("operation").filter(|kept| kept.is_string()).cloned();
    let replies_to = match args.get("replies_to") {
        None | Some(Value::Null) => None,
        Some(Value::String(own)) if own == OWN => match operation.as_ref().and_then(Value::as_str) {
            Some(kept) => Some(kept.to_string()),
            None => {
                return Err(ActionError::new(
                    "`replies_to: own` answers to the operation a step's own wait makes as it begins, and this \
                     wait is done around a step or by a rule: name the operation instead, as `operation.begin` gave it",
                ));
            }
        },
        Some(Value::String(named)) if !named.is_empty() => Some(named.clone()),
        Some(_) => {
            return Err(ActionError::new(
                "`replies_to` names an operation: `own`, the one this wait's `say` names, or an id another step \
                 was given (`operation.begin`, or what the event that set the run off carries)",
            ));
        }
    };
    if replies_to.is_some() && args.get("event").and_then(Value::as_str).is_none() {
        return Err(ActionError::new(
            "`replies_to` is waited for beside `event`: the topic says who may answer (whoever may say it), and \
             the operation says which call is answered",
        ));
    }
    // Only a step's own action has a place to keep in the step's record:
    // what is found there when the step is taken up is taken for the
    // action's. A wait done around a step, or by a rule that watches it,
    // keeps nothing, and begins again if it is cut short. Told by what
    // the call is, never by which try it is at: what is done around a
    // step is at the step's own try.
    let own = !call.step.is_empty() && !call.around && call.list.is_none();
    // What it goes on from is in its record from its beginning
    // ([`begins`]). It is written again only for one that says something,
    // before it does, and for one a program from before began.
    let again = args.get("say").is_some_and(|say| !say.is_null()) || saved.get("from").is_none();
    let cut = &call.cancel;
    let kept_operation = operation.clone();
    let checkpoint = |mut value: Value| async move {
        if let Some(operation) = kept_operation {
            value["operation"] = operation;
        }
        if !(own && again && cx.kept()) {
            return Ok(());
        }
        let save = || cx.engine.save_checkpoint(&cx.run_id, call.step, value.clone());
        crate::refused::kept(&cx.engine, Patience::Intent, Some(cut), save).await.map_err(|why| {
            ActionError::new(format!(
                "where it listens from could not be written down, so it asked nothing: {why}"
            ))
        })
    };
    // When it began, where that is kept.
    let now = saved["from"].as_i64().unwrap_or_else(|| clock.now_ms());

    if let Some(keys) = args.get("ended") {
        if pause.is_some() || pattern.is_some() {
            return Err(ActionError::new("`ended` is waited for alone, with neither `for` nor `event`"));
        }
        let Value::Array(keys) = keys else {
            return Err(ActionError::new(
                "`ended` is a list of what this instance started, each by the name it was started under (`as`)",
            ));
        };
        let keys: Vec<String> = keys.iter().map(kernel::text::display).collect();
        let every = &cx.engine.inner.factory;
        let cursor = journal::Places::from_kept(&saved["cursor"])
            .or_else(|| journal::Places::from_kept(&saved["placed"]))
            .unwrap_or_else(|| every.now());
        let deadline = saved["deadline"].as_i64().or(timeout.map(|timeout| now + timeout as i64));
        checkpoint(json!({ "cursor": cursor.kept(), "deadline": deadline })).await?;
        announce(&call, json!({ "ended": keys, "until": deadline })).await;
        // Its place among the journals is taken before anything is looked
        // at, so that what ends between the look and the listening is heard.
        let mut follow = every.follow_every(cursor, "instance.finished");
        let store = &cx.engine.inner.store;
        loop {
            let (mut came, mut gave) = (serde_json::Map::new(), Vec::new());
            let mut alive = false;
            for key in &keys {
                if store.live_process_by_key(Some(&cx.live.id), key, None).await?.is_some() {
                    alive = true;
                    break;
                }
                // Nothing alive under the name has ended: how the last of it
                // ended, or nothing where none was ever started.
                let last = store.last_process_by_key(&cx.live.id, key).await?;
                // And what its steps gave out, where they ran: what it
                // came to, which nothing else hands back of a spawn.
                let run = match &last {
                    Some(one) => store.last_main_run(&one.id).await?,
                    None => None,
                };
                gave.push(run.map_or(Value::Null, |run| run.outputs));
                came.insert(key.clone(), last.map_or(Value::Null, |one| json!(one.status)));
            }
            if !alive {
                return Ok(Done::Out(json!({ "timed_out": false, "ended": came, "gave": gave })));
            }
            // Until the time it kept, and not so long from when the clock
            // was read: the clock may move before the sleep begins.
            let clock = clock.clone();
            let expired = async move {
                match deadline {
                    Some(deadline) => clock.sleep_until(deadline).await,
                    None => std::future::pending().await,
                }
            };
            tokio::select! {
                event = follow.next() => { event?; }
                () = expired => return Ok(Done::Out(json!({ "timed_out": true, "ended": null }))),
                () = call.cancel.cancelled() => return Err(ActionError::cancelled()),
            }
            // Called off and handed an event together: called off, it takes in nothing more.
            if call.cancel.is_cancelled() {
                return Err(ActionError::cancelled());
            }
        }
    }

    match (pause, pattern) {
        (Some(_), Some(_)) => Err(ActionError::new("use either `for` or `event`, not both")),
        (None, None) => Err(ActionError::new(
            "`wait` needs `for: <duration>`, `event: <topic>` or `ended: [<name>, ...]`",
        )),
        (Some(pause), None) => {
            let wake_at = saved["wake_at"].as_i64().unwrap_or(now + pause as i64);
            checkpoint(json!({ "wake_at": wake_at })).await?;
            announce(&call, json!({ "until": wake_at })).await;
            // Until the time it kept, and not so long from when the clock
            // was read: the clock may have moved while it said so.
            tokio::select! {
                () = clock.sleep_until(wake_at) => Ok(Done::Out(json!({ "timed_out": false, "waited_ms": pause }))),
                () = call.cancel.cancelled() => Err(ActionError::cancelled()),
            }
        }
        (None, Some(pattern)) => {
            // Events that arrive while the conductor is down still count:
            // the wait resumes from the position it started at, which is
            // a place in each journal. A number alone is what a program
            // from before kept.
            // A place in each journal, and what is said in any of them,
            // are asked of the factory's own, which keeps the others.
            let every = &cx.engine.inner.factory;
            // Begun just after an event an earlier wait of the run heard in
            // the journal its project keeps (`after`, that event's number),
            // it misses nothing said there between the two, however late
            // the first was handed it (taken up after a stop, it is handed
            // what was said while the daemon was down, and what came after
            // that was said already). Every other journal is from now.
            // Or just after an event of any journal, as an earlier wait
            // gave it back (`{ "in": <journal>, "seq": <number> }`): an
            // event of nobody's is kept in the factory's journal, whatever
            // project the run is of, and its number is a number there.
            let begun = || {
                // From where it was placed as it was begun: in its record, or for one over a list, which keeps
                // no place there, in hand (`crate::asked`).
                let placed = saved.get("placed").cloned().or_else(|| cx.decided.placed(call.step));
                let placed = placed.and_then(|kept| journal::Places::from_kept(&kept));
                let mut now = placed.unwrap_or_else(|| every.now());
                let after = match args.get("after") {
                    Some(Value::Object(place)) => place
                        .get("seq")
                        .and_then(Value::as_u64)
                        .map(|seq| (place.get("in").and_then(Value::as_str).map(str::to_string), seq)),
                    Some(seq) => seq.as_u64().map(|seq| (None, seq)),
                    None => None,
                };
                if let Some((named, after)) = after {
                    let name = named.unwrap_or_else(|| {
                        let project = json!({ "project": cx.live.meta().project });
                        cx.engine.kept_in(&project).name().to_string()
                    });
                    now.put(&name, after.min(now.of(&name)));
                }
                now
            };
            let cursor = journal::Places::from_kept(&saved["cursor"]).unwrap_or_else(begun);
            let deadline = saved["deadline"].as_i64().or(timeout.map(|timeout| now + timeout as i64));
            // What it is to say once it is listening: something asked, whose
            // answer is what is waited for. Said after the wait has its
            // place in the journal, so the answer cannot come too soon to
            // be heard.
            let asks = match args.get("say") {
                None | Some(Value::Null) => None,
                // Naming its operation, and which try of it this is, where it answers to its own.
                Some(Value::Object(asks)) => Some(match (&args.get("replies_to"), &replies_to) {
                    (Some(Value::String(named)), Some(operation)) if named == OWN => {
                        let mut asks = asks.clone();
                        asks.insert("operation".into(), json!(operation));
                        asks.insert("attempt".into(), json!(call.attempt));
                        asks
                    }
                    _ => asks.clone(),
                }),
                Some(_) => {
                    return Err(ActionError::new(
                        "`say` is an event, said as `emit` says one: a `topic`, and what it carries",
                    ));
                }
            };
            // A wait taken up again may have said it already, or been
            // stopped just before. The journal is what knows: whether this
            // step of this run said that topic after the wait took its
            // place. So it is asked once, however the wait was interrupted.
            let taken_up = !saved["cursor"].is_null();
            checkpoint(json!({ "cursor": cursor.kept(), "deadline": deadline })).await?;
            announce(&call, json!({ "event": pattern, "until": deadline })).await;
            if let Some(asks) = asks {
                let topic = asks.get("topic").and_then(Value::as_str).unwrap_or_default().to_string();
                let said = taken_up && {
                    let own = journal::EventQuery {
                        topics: topic,
                        run: Some(cx.run_id.clone()),
                        limit: 10_000,
                        ..Default::default()
                    };
                    let by_this = |event: &kernel::Event| event.source.step.as_deref() == Some(call.step);
                    // In whichever journal keeps what it said.
                    every.read_within(&cursor, &every.now(), own).await?.iter().any(by_this)
                };
                if !said {
                    say(&call, asks).await?;
                }
            }
            let filter = match args.get("where").and_then(Value::as_str) {
                Some(text) => Some(
                    Cond::parse(text).map_err(|err| ActionError::new(format!("`where`: {}", err.message)))?,
                ),
                None => None,
            };
            // What every journal says, as a handler that hears the whole
            // factory would be handed it: what is not within its reach
            // is passed over below.
            // One that names its operation looks first for an answer said before: up to where every journal
            // stands now, and then follows from there, so that one said meanwhile is heard once.
            let cursor = match &replies_to {
                Some(operation) => {
                    let bound = every.now();
                    let sought = Sought { operation, pattern, everywhere, filter: filter.as_ref() };
                    if let Some(found) = looked_up(&call, &bound, &sought).await? {
                        return Ok(Done::Out(found));
                    }
                    bound
                }
                None => cursor,
            };
            let mut follow = every.follow_every(cursor, pattern);
            loop {
                // Until the time it kept, and not so long from when the
                // clock was read: the clock may move before the sleep begins.
                let clock = clock.clone();
                let expired = async move {
                    match deadline {
                        Some(deadline) => clock.sleep_until(deadline).await,
                        None => std::future::pending().await,
                    }
                };
                let event = tokio::select! {
                    event = follow.next() => event?,
                    () = expired => return Ok(Done::Out(json!({ "timed_out": true, "event": null }))),
                    () = call.cancel.cancelled() => return Err(ActionError::cancelled()),
                };
                // Called off and handed an event together, which of the
                // two is seen first is chance: called off, it takes in
                // nothing more ([`crate::meets`]).
                if call.cancel.is_cancelled() {
                    return Err(ActionError::cancelled());
                }
                if replies_to.as_deref().is_some_and(|operation| !answers(&event, operation)) {
                    continue;
                }
                if !event.is_durable() || !cx.engine.hears(&cx.principal, &cx.live.id, &event).await {
                    continue;
                }
                // As a handler that says no scope: its own project's and
                // what is nobody's, unless it says the whole factory.
                let heard_in = follow.heard_in().unwrap_or(journal::FACTORY).to_string();
                if !everywhere && !cx.engine.within_reach(&cx.live, &heard_in, &event).await {
                    continue;
                }
                let event = serde_json::to_value(&*event).unwrap_or(Value::Null);
                if let Some(filter) = &filter {
                    let mut scope = call.scope.clone();
                    scope.insert("event".into(), event.clone());
                    if !filter.test(&scope).map_err(|err| ActionError::new(format!("`where`: {err}")))? {
                        continue;
                    }
                }
                // Where it was heard, for a wait begun just after it.
                let place = json!({ "in": heard_in, "seq": event["seq"] });
                let mut out = json!({ "timed_out": false, "event": event, "place": place });
                if let Some(operation) = &replies_to {
                    out["operation"] = json!(operation);
                    out["attempt"] = event["data"]["attempt"].clone();
                }
                return Ok(Done::Out(out));
            }
        }
    }
}

/// Whether `event` answers `operation`: its data names it in `replies_to`.
fn answers(event: &kernel::Event, operation: &str) -> bool {
    event.data.get("replies_to").and_then(Value::as_str) == Some(operation)
}

/// An answer found: when it was said, in which journal, its number there, and the event.
type Found = (i64, String, u64, kernel::Event);

/// What an answer is looked up for.
struct Sought<'a> {
    operation: &'a str,
    pattern: &'a str,
    everywhere: bool,
    filter: Option<&'a Cond>,
}

/// The answer to an operation said before the wait listened, in each
/// journal up to `bound`: of those its step may hear, on its topic, and
/// that hold to its `where`, the first said (by when, then journal, then
/// number), which is the one the step keeps. Two journals' clocks may
/// say the same moment, so this is the one it settles on, not the
/// earliest there was. An answer let go of for its age says it expired;
/// one whose row is there and whose event is not is the journal at odds
/// with itself, and said so rather than waited out.
async fn looked_up(
    call: &Call<'_>,
    bound: &journal::Places,
    sought: &Sought<'_>,
) -> Result<Option<Value>, ActionError> {
    let cx = call.cx;
    let (mut found, mut expired): (Vec<Found>, Vec<(i64, String, u64)>) = (Vec::new(), Vec::new());
    for journal in cx.engine.inner.factory.every() {
        let name = journal.name().to_string();
        for reply in journal.replies(sought.operation, bound.of(&name)).await? {
            if reply.gone.is_some() {
                expired.push((reply.ts, name.clone(), reply.seq));
                continue;
            }
            let read =
                EventQuery { after: reply.seq - 1, before: reply.seq + 1, limit: 1, ..Default::default() };
            let Some(event) = journal.read(read).await?.into_iter().next() else {
                return Err(ActionError::new(format!(
                    "the answer to `{}` is listed as event {} of the journal `{name}`, and that event is not there: \
                     the journal is at odds with itself. Copy the factory aside and say so where its program is made",
                    sought.operation, reply.seq
                )));
            };
            if !kernel::event::topic_matches_any(sought.pattern, &event.topic)
                || !cx.engine.hears(&cx.principal, &cx.live.id, &event).await
                || (!sought.everywhere && !cx.engine.within_reach(&cx.live, &name, &event).await)
            {
                continue;
            }
            if let Some(filter) = sought.filter {
                let mut scope = call.scope.clone();
                scope.insert("event".into(), serde_json::to_value(&event).unwrap_or(Value::Null));
                if !filter.test(&scope).map_err(|err| ActionError::new(format!("`where`: {err}")))? {
                    continue;
                }
            }
            found.push((event.ts, name.clone(), event.seq, event));
        }
    }
    let first = found.into_iter().min_by(|a, b| (a.0, &a.1, a.2).cmp(&(b.0, &b.1, b.2)));
    if let Some((_, heard_in, seq, event)) = first {
        let attempt = event.data["attempt"].clone();
        let event = serde_json::to_value(&event).unwrap_or(Value::Null);
        let place = json!({ "in": heard_in, "seq": seq });
        return Ok(Some(json!({
            "timed_out": false, "event": event, "place": place, "operation": sought.operation, "attempt": attempt,
        })));
    }
    // Only where nothing there answers: a row said gone may be of any topic, which nothing is left to tell.
    Ok(expired.into_iter().min().map(|(_, heard_in, seq)| {
        json!({
            "timed_out": false, "expired": true, "event": null, "place": { "in": heard_in, "seq": seq },
            "operation": sought.operation,
        })
    }))
}
