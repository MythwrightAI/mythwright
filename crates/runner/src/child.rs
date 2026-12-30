//! A step that starts another behaviour: `call` and `spawn`.
//!
//! Both make a child of the instance the step runs in. A child is found
//! again by its key under that parent: what the step says with `as:`, or
//! the step's own name. So the same step run again finds the child it made
//! and does not make another.
//!
//! In a `for_each` there is a child for each element. A step that says
//! nothing has them named for it, `<step>#<position>`. One that says `as:`
//! has said what each is called, and that is its key, with nothing added:
//! `as: "card-${ item.id }"` is `card-shop-3` wherever in the list that
//! card comes. Two elements given one name would be one child applied over
//! twice, so that is refused.
//!
//! The two differ in what they ask ([`crate::update`]). A `spawn` says the
//! child should be there, and is an apply of it like anyone's: one that is
//! there already takes what is now asked by the one rule. A `call` asks
//! for the child's steps to be run and waits for what they give: they are
//! run, unless the child is already running that very text with those very
//! params.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use runs::{Shape, Step, StepKind};

use journal::EventQuery;
use kernel::{Error, Fields, Result};
use runs::holes;
use runs::{InstanceStatus, ProcessInfo, RunStatus};
use serde_json::{Value, json};

use crate::action::{ActionError, Element};
use crate::comparing::Start;
use crate::engine::{Apply, Engine, Live};
use crate::labels;
use crate::run::RunCx;
use crate::step::{Done, Each};
use crate::update::Asker;
use runs::sink::Sink;

/// What is said where a comparison leaves a name as it is written.
const CALL_KEPT: &str = "instance.call_kept";

/// Children of one instance that an earlier fault misnamed, by the name
/// each should have had: `(its id, the behaviour it is of)`.
///
/// A `for_each` step with `as:` used to have the element's position added
/// to the name all the same (`card-shop-3#0`). The child a handler started
/// for the same thing was called what `as:` says, so the two never met and
/// there were two instances for one card. Looked up once for a step that
/// names its children, so that each such child can be put right as its
/// element comes round ([`start`]): it takes its rightful name when
/// nothing has it, and is stopped when something does.
pub(crate) type Misnamed = HashMap<String, Vec<(String, String)>>;

/// What the step's children are to be looked through for before its
/// elements are gone over: nothing, unless it names them.
pub(crate) async fn misnamed(cx: &RunCx, step: &Step) -> Misnamed {
    let names = step.key.is_some() && matches!(step.kind, StepKind::Call(_) | StepKind::Spawn(_));
    if !names {
        return Misnamed::new();
    }
    cx.engine.inner.store.misnamed_children(&cx.live.id).await.unwrap_or_default()
}

/// Puts right the children an earlier fault called `<key>#<position>`.
async fn put_right(cx: &RunCx, behaviour: &str, key: &str, each: &Each<'_>, sink: &Sink) {
    let Some(found) = each.misnamed.get(key) else { return };
    let store = &cx.engine.inner.store;
    let project = cx.live.meta().project;
    let mut taken =
        matches!(store.live_process_by_key(Some(&cx.live.id), key, project.as_deref()).await, Ok(Some(_)));
    for (id, of) in found {
        if of != behaviour {
            continue;
        }
        if !taken {
            let now = cx.engine.own().now_ms();
            if store.rename_process(id, key, now).await.is_ok() {
                if let Some(live) = cx.engine.live(id) {
                    live.meta.lock().expect("live lock").key = key.to_string();
                }
                sink.line(
                    'o',
                    &format!("`{key}` was running under a name with its position added; it is `{key}` again"),
                );
                taken = true;
            }
            continue;
        }
        if cx.engine.stop(id).await.is_ok() {
            sink.line(
                'o',
                &format!(
                    "a second instance for `{key}`, started under a name with its position added, was stopped"
                ),
            );
        }
    }
}

/// What the child of a `call` or `spawn` step that says `as:` is called
/// for the element in `scope`; nothing for any other step, or where `as:`
/// cannot be worked out.
pub(crate) fn named(step: &Step, scope: &Fields) -> Option<String> {
    let key = step.key.as_ref().filter(|_| matches!(step.kind, StepKind::Call(_) | StepKind::Spawn(_)))?;
    let rendered = holes::render(&Value::String(key.clone()), scope).ok()?;
    rendered.as_str().map(str::to_string)
}

/// What a step asks to be started, and what it is told as it is.
pub(crate) struct Asked<'a> {
    /// The behaviour, as the step names it.
    pub name: &'a str,
    /// What `with` came to: the child's params.
    pub args: Fields,
    pub each: Option<Each<'a>>,
    pub sink: &'a Sink,
    /// Where the child is put while a `call` waits for it, so that a call
    /// that is given up on can stop it.
    pub child: &'a Mutex<Option<String>>,
    /// What the step had saved when the conductor stopped, if it was under
    /// way then: for a `call`, where the instances stood before it asked.
    pub saved: Option<Value>,
    /// The step was under way when the conductor stopped, and is being
    /// done again.
    pub again: bool,
}

/// What a call gives of a run of its child that has ended.
fn given(run: runs::RunInfo, process: &str) -> std::result::Result<Done, ActionError> {
    match run.status {
        RunStatus::Ok => {
            let mut output = run.outputs.as_object().cloned().unwrap_or_default();
            output.insert("instance".into(), process.into());
            Ok(Done::Out(Value::Object(output)))
        }
        _ => Err(ActionError::new(run.error.unwrap_or_else(|| "the called blueprint did not finish".into()))),
    }
}

/// What the child this call made gives, where the call was under way when
/// the conductor stopped.
///
/// A call that is picked up again is not asking anew: it asked before the
/// conductor stopped, and its child is the one that was made then. Asking
/// again by name would find the child only while it is running, and one
/// that had ended, or that ends in the moment between looking and asking,
/// would be made a second time and its steps run again. So before a call
/// asks, it writes down how many instances there had ever been (`after`);
/// the child it then makes comes after that, under its name, whatever else
/// had or had not been written down, and is found here by that, running or
/// not. Its run is waited for and the call is given what it gives, or
/// fails as it fails. Nothing where the call had made no child yet, or
/// where the child was stopped before its steps ended: then it asks, as a
/// call does.
async fn had(
    cx: &RunCx,
    key: &str,
    after: i64,
    waiting_on: &Mutex<Option<String>>,
    asking: &kernel::asking::Asking,
) -> std::result::Result<Option<Done>, ActionError> {
    let store = &cx.engine.inner.store;
    let Some(child) = store.child_since(&cx.live.id, key, after).await? else { return Ok(None) };
    let mut run = match store.last_main_run(&child.id).await? {
        Some(run) => run,
        // Its steps never ran: it is begun now, or had failed.
        None => match never_ran(cx, &child).await? {
            Some(run) => match store.run(&run).await? {
                Some(run) => run,
                None => return Ok(None),
            },
            None => return Ok(None),
        },
    };
    // Begun by the conductor's start, which asked nothing: kept as asked for here.
    store.asked_for(&run.id, &child.id, asking.clone()).await?;
    if run.status == RunStatus::Running {
        *waiting_on.lock().expect("step lock") = Some(child.id.clone());
        run = cx.engine.wait_run(&run.id).await?;
        waiting_on.lock().expect("step lock").take();
    }
    match run.status {
        RunStatus::Ok | RunStatus::Failed => given(run, &child.id).map(Some),
        _ => Ok(None),
    }
}

/// What becomes of the child a step made before the conductor stopped,
/// where its steps never ran: the run of them, now under way; or nothing,
/// where it was stopped before it was begun, and is asked for as anything
/// is.
///
/// A conductor stopped between a child being written down and its first
/// run leaves one that is owed its beginning. It is begun here, in its
/// own turn, by the one way that is done ([`Engine::begin_owed`]), unless
/// the conductor's start came to it first: then the run that began is
/// found, or the child had failed. One that could not be begun has failed
/// and said so, before the conductor stopped or as it started, and the
/// step fails as it did then, with what it was answered. Asked for again
/// by name, it would no longer be found, and another would be made, fail,
/// and say so a second time.
async fn never_ran(cx: &RunCx, child: &ProcessInfo) -> std::result::Result<Option<String>, ActionError> {
    let failed = |child: &ProcessInfo| {
        ActionError::new(crate::unbegun::why(child.error.as_deref().unwrap_or_default()))
    };
    match child.status {
        InstanceStatus::Failed => Err(failed(child)),
        InstanceStatus::Starting => {
            if let Some(live) = cx.engine.live(&child.id) {
                let begun = {
                    let _turn = live.apply_lock.lock().await;
                    cx.engine.begin_owed(&live, "step").await?
                };
                if begun.is_some() {
                    return Ok(begun);
                }
            }
            // No longer starting, or no longer in hand: what the start
            // made of it since it was read. Where it began its steps and
            // they have ended by now, that run is what the step was
            // owed; asked for again by name, they were run a second time.
            let store = &cx.engine.inner.store;
            match store.process(&child.id).await? {
                Some(now) if now.status == InstanceStatus::Failed => Err(failed(&now)),
                _ => Ok(store.last_main_run(&child.id).await?.map(|run| run.id)),
            }
        }
        _ => Ok(None),
    }
}

/// What the child a call made before the conductor stopped ran, where it
/// is asked for again and its name finds another now, that or the other
/// being somebody's own (`Engine::held_to`): work in hand goes on with
/// the version it began with, whatever was loaded since.
async fn began_with(cx: &RunCx, name: &str, key: &str, after: i64) -> Option<String> {
    let store = &cx.engine.inner.store;
    let made = store.child_since(&cx.live.id, key, after).await.ok()??;
    held_to(cx, name, &made).await
}

/// What the child is begun on where `made` is what was begun before:
/// `made`'s source, where what `name` finds now is another version of the
/// same behaviour and either is somebody's own; else what it finds now,
/// read once here, so that a load in the moment between looking and
/// applying is not what it is begun on either.
async fn held_to(cx: &RunCx, name: &str, made: &ProcessInfo) -> Option<String> {
    if behaviour::split(name).is_some() {
        return None;
    }
    let project = cx.live.meta().project;
    let found = cx.engine.source_named(name, project.as_deref()).await?;
    let (had, now) = (behaviour::of_source(&made.source)?.0, behaviour::of_source(&found)?.0);
    let moved = had == now && made.source != found;
    match moved && (cx.engine.loaded_source(&made.source) || cx.engine.loaded_source(&found)) {
        true => Some(made.source.clone()),
        false => (had == now).then_some(found),
    }
}

/// The child a `spawn` step made before the conductor stopped, where the
/// step is being done again.
///
/// A `spawn` is over as soon as its child is there, so a step found under
/// way had not yet been answered: its child was not written down, or was
/// and had not been begun, or could not be begun; or was begun since by
/// the conductor's start, whose steps may have ended by now, so that
/// nothing of it is alive under the name. It is this step's where it was
/// said to have started after the step began; where the journal no longer
/// says when that was, nothing is known and the step asks, as it always
/// did. Asked for by name where the child had ended, another was made.
async fn made_here(cx: &RunCx, step: &Step, key: &str, element: Option<&Element>) -> Option<ProcessInfo> {
    let store = &cx.engine.inner.store;
    let last = store.last_process_by_key(&cx.live.id, key).await.ok()??;
    let began = match element {
        Some(element) => store.element_began(&cx.run_id, &step.id, element.at).await.ok()??,
        None => crate::intrinsic::began(cx, &step.id).await?,
    };
    // Said after the step began, or it is not this step's: looked for
    // from there.
    let started = EventQuery {
        process: Some(last.id.clone()),
        topics: "instance.started".into(),
        after: began,
        limit: 1,
        ..Default::default()
    };
    let said = cx.engine.own().read(started).await.ok()?.into_iter().next()?;
    (said.seq > began).then_some(last)
}

/// Starts the behaviour a `call` or `spawn` step names, as a child of the
/// instance the step runs in, or applies over the child that is there.
pub(crate) async fn start(
    cx: &RunCx,
    step: &Step,
    scope: &Fields,
    asked: Asked<'_>,
) -> std::result::Result<Done, ActionError> {
    let Asked { name, args, each, sink, child, saved, again } = asked;
    // Where what this step saves is written, when it is one of a loop.
    let element = each.as_ref().map(|each| Element { items: each.items.clone(), at: each.index });
    let name = holes::render(&Value::String(name.to_string()), scope)
        .map_err(|err| format!("blueprint name: {err}"))?
        .as_str()
        .unwrap_or_default()
        .to_string();
    if name.trim().is_empty() {
        let does = if step.kind.verb() == "spawn" { "start" } else { "call" };
        return Err(ActionError::new(format!(
            "`{}` names no blueprint to {does}: a decision `{does}` says which in its `blueprint`, such as \
             `{{ \"key\": \"{}\", \"do\": \"{does}\", \"with\": {{ \"blueprint\": \"std/turn\" }} }}`",
            step.id, step.id
        )));
    }
    let key = match (&step.key, &each) {
        (Some(key), each) => {
            let key = holes::render(&Value::String(key.clone()), scope)
                .map_err(|err| format!("`as`: {err}"))?
                .as_str()
                .unwrap_or_default()
                .to_string();
            if let Some(each) = each {
                let mut named = each.named.lock().expect("step lock");
                if named.contains(&key) {
                    return Err(ActionError::new(format!(
                        "`as` came to `{key}` for two elements of `for_each`, which would be one child applied \
                         over twice. Put what tells the elements apart in it (`${{ item }}`, `${{ index }}`), \
                         or leave `as` out and each is named `{}#<position>`",
                        step.id
                    )));
                }
                named.push(key.clone());
            }
            key
        }
        (None, Some(each)) => format!("{}#{}", step.id, each.index),
        (None, None) => step.id.clone(),
    };
    let environment = step.environment.as_ref().map(|named| holes::render(&json!(named), scope));
    let environment = environment.transpose().map_err(|err| format!("`environment`: {err}"))?;
    let environment =
        environment.as_ref().and_then(Value::as_str).filter(|named| !named.is_empty()).map(str::to_string);
    runs::ran::permit_applying(&cx.shape, &cx.principal, &name).map_err(ActionError::new)?;
    // A text that calls itself, or texts that call each other, are held to
    // how deep a tree may go: the step fails, saying so, before anything
    // is started.
    let chain = cx.engine.chain_above(&cx.live.id).await;
    if let Some(why) = crate::deepest::too_deep(&name, step.kind.verb(), &chain) {
        return Err(ActionError::new(why));
    }
    // Where a comparison says how this name is started, it is started one
    // of its ways, and what is under it is measured with which.
    let mut labels = labels::under(cx, step, scope)?;
    let project = cx.live.meta().project;
    // A child is its parent's to start: it acts for whoever applied the text
    // this step is written in, with what they open now.
    let holder = cx.engine.recorded_now(&cx.principal);
    let start = Start {
        project: project.as_deref(),
        name: &name,
        args: &args,
        parent: &cx.live.id,
        key: &key,
        whom: &holder,
    };
    // Done again after a stop, what it said of a name left as it is
    // written it said already, since the step began.
    let said = async {
        let began = match again {
            true => crate::intrinsic::began(cx, &step.id).await,
            false => None,
        };
        match began {
            Some(began) => crate::intrinsic::said_since(cx, &step.id, CALL_KEPT, began).await.is_some(),
            None => false,
        }
    };
    let (name, source, args, changed) =
        match cx.engine.way_for(&start, &cx.source(Some(&step.id)), &mut labels, said).await {
            Some(way) => (way.behaviour, way.source, way.args.clone(), way.args != args),
            None => (name, None, args, false),
        };
    // Whether what it is told is the word of what starts it, for what it then says itself.
    cx.engine.mark_told((&cx.shape, &name), project.as_deref(), changed, &mut labels);
    sink.handed(Some((&name, &key)), &args);
    if step.key.is_some()
        && let Some(each) = &each
    {
        put_right(cx, &name, &key, each, sink).await;
    }
    let spawned = matches!(step.kind, StepKind::Spawn(_));
    // Known to be waited on before it is asked for: one that fails at once
    // says its failure is this step's too. A step with something to do
    // when it fails may be told there to go on, so it too may let it be;
    // said of one that then does not, a failure is told of twice, which
    // is the side to be wrong on.
    let lets = step.allow_failure || !step.on_fail.is_empty() || !step.on_timeout.is_empty();
    let _waiting = (!spawned).then(|| cx.engine.inner.calls.waiting(&cx.live.id, &key, lets));
    // The run a call begins keeps which step asked for it, and by what
    // the event that set this run off named the asking (`kernel::asking`).
    let by = crate::carry::asked_by(&cx.run_id, &step.id);
    let asked = kernel::asking::Asking::named(&cx.event);
    let asking = kernel::asking::Asking { parent: cx.live.id.clone(), key: key.clone(), by, asked };
    let mut source = source;
    if !spawned {
        match saved.as_ref().and_then(|saved| saved.get("after")).and_then(Value::as_i64) {
            // Under way when the conductor stopped: the child it made then
            // is waited for, and not asked for again.
            Some(after) => {
                let had = had(cx, &key, after, child, &asking);
                if let Some(gave) = kernel::asking::within(asking.clone(), had).await? {
                    return Ok(gave);
                }
                // Asked for again, as one that kept nothing is once the
                // conductor has stopped under it: it is begun on what it
                // began with, and not on what its name finds since.
                if source.is_none() {
                    source = began_with(cx, &name, &key, after).await;
                }
            }
            // Asking for the first time: where the instances stood is
            // written down first, so that whatever it makes can be told.
            // A run begun again under a kept step a stop cut short asks
            // as the run before it did, which began its child on what it
            // began it on.
            None if !cx.kept() => {
                if source.is_none()
                    && let Some(anew) = &cx.anew
                    && let Some(made) = anew.made_before(&cx.engine, &key).await
                {
                    source = held_to(cx, &name, &made).await;
                }
            }
            None => {
                let after = json!({ "after": cx.engine.inner.store.newest_process().await? });
                let noted = match &element {
                    Some(element) => Element::around(&element.items, Some((element.at, after))),
                    None => after,
                };
                cx.engine.save_checkpoint(&cx.run_id, &step.id, noted).await?;
            }
        }
    }
    // The child it made: begun here where its steps never ran, or begun
    // by the conductor's start, whose run is there whether or not it has
    // ended.
    if spawned
        && again
        && let Some(made) = made_here(cx, step, &key, element.as_ref()).await
        && (never_ran(cx, &made).await?.is_some()
            || cx.engine.inner.store.last_main_run(&made.id).await?.is_some())
    {
        return Ok(Done::Out(json!({ "instance": made.id })));
    }
    // A text this step asked its child to be carried over to, answered
    // before the conductor stopped: the run that was to carry it over
    // says so, once the text was taken, however that ended. Asked again,
    // one that failed as it was taken was carried over and failed a
    // second time. One that still waits is asked for again, and answers
    // itself.
    let by = crate::carry::asked_by(&cx.run_id, &step.id);
    if spawned
        && again
        && let Some(made) = cx.engine.inner.store.carried_for(&cx.live.id, &key, &by).await?
    {
        return Ok(Done::Out(json!({ "instance": made })));
    }
    let asker = if spawned {
        // What its run is handling, if it is an event's: a child that takes
        // a text because of this hears that event in what the text adds.
        Asker::Spawn { during: cx.event.get("seq").and_then(Value::as_u64).filter(|seq| *seq > 0) }
    } else {
        Asker::Call
    };
    let anew = crate::anew::of_call(cx, &step.id, &key, again, spawned).await;
    let applied = cx.engine.apply_from(
        Apply {
            supervisor: None,
            behaviour: name,
            source,
            params: args,
            key: Some(key),
            parent: Some(cx.live.id.clone()),
            target: None,
            project,
            principal: holder,
            force: false,
            labels,
            // Under its parent's, or the one the step names where its
            // parent is under none (`environments::held::chosen`).
            environment,
        },
        Some((cx.source(Some(&step.id)), asker)),
        None,
        None,
    );
    // Asked again where the step was cut, what it asks for that keeps
    // nothing finds what it said before by being the same asking.
    let applied = match spawned {
        true => crate::anew::within(anew, applied).await?,
        false => crate::anew::within(anew, kernel::asking::within(asking, applied)).await?,
    };
    if spawned {
        return Ok(Done::Out(json!({ "instance": applied.instance })));
    }
    // What a call that is cut short takes down with it is the child it
    // made. One that was there before the call is not the call's: it is
    // left as it is, and the steps the call asked for go on, as they do
    // when whoever applied something goes away. Stopped with the call,
    // everything such a child had under it went too: a fleet applied
    // over while a changed row was being taken, by a handler in its call
    // of what arranges the fleet, lost every stage, pool and role it had.
    if applied.created {
        *child.lock().expect("step lock") = Some(applied.instance.clone());
    }
    let run = match &applied.run {
        Some(run) => cx.engine.wait_run(run).await?,
        // Nothing changed, so nothing ran: report what it last produced.
        None => match cx.engine.inner.store.last_main_run(&applied.instance).await? {
            Some(run) => run,
            None => return Ok(Done::Out(json!({ "instance": applied.instance }))),
        },
    };
    child.lock().expect("step lock").take();
    given(run, &applied.instance)
}

impl Engine {
    /// The run a call of a step of `parent`'s began, where the run that
    /// asked was set off by an event that says `asked` (`runs.asked_by`).
    pub async fn begun_for(&self, parent: &str, asked: &str) -> Result<Option<String>> {
        self.keeper(parent).await.inner.store.begun_for(parent, asked).await
    }

    /// Brings up the behaviours attached with `uses`, as children that watch
    /// this instance.
    pub(crate) async fn start_attachments(&self, live: &Arc<Live>, shape: &Shape) -> Result<()> {
        self.attach(live, shape, false).await
    }

    /// The same as the conductor starts, for an instance it stopped before
    /// the first run of: what it attaches may not have been brought up, so
    /// what is not there is. One that is there is taken up in its own
    /// right, and asked for again would have its steps run twice.
    pub(crate) async fn start_missing_attachments(&self, live: &Arc<Live>) -> Result<()> {
        self.attach(live, &live.shape(), true).await
    }

    async fn attach(&self, live: &Arc<Live>, shape: &Shape, missing: bool) -> Result<()> {
        let meta = live.meta();
        let holder = self.recorded_now(&meta.principal);
        for attachment in &shape.uses {
            let store = &self.inner.store;
            if missing && store.live_process_by_key(Some(&live.id), &attachment.key, None).await?.is_some() {
                continue;
            }
            let scope = self.base_scope(live);
            let with = holes::render(&attachment.with, &scope).map_err(Error::invalid)?;
            let params = with.as_object().cloned().unwrap_or_default();
            // Where a comparison says how this name is started, what is
            // attached is attached one of its ways, as what a step starts is.
            let mut labels = meta.labels.clone();
            let start = Start {
                project: meta.project.as_deref(),
                name: &attachment.behaviour,
                args: &params,
                parent: &live.id,
                key: &attachment.key,
                whom: &holder,
            };
            let by = kernel::Source::process(&live.id);
            let (behaviour, source, params, changed) =
                match self.way_for(&start, &by, &mut labels, async { false }).await {
                    Some(way) => (way.behaviour, way.source, way.args.clone(), way.args != params),
                    None => (attachment.behaviour.clone(), None, params, false),
                };
            self.mark_told((shape, &behaviour), meta.project.as_deref(), changed, &mut labels);
            // Asked by nobody: the text attached is one this instance may run.
            let attached = Apply {
                supervisor: None,
                behaviour,
                source,
                params,
                key: Some(attachment.key.clone()),
                parent: Some(live.id.clone()),
                target: Some(live.id.clone()),
                project: meta.project.clone(),
                principal: holder.clone(),
                force: false,
                labels,
                environment: None,
            };
            self.apply_within(attached, &live.id)
                .await
                .map_err(|err| err.context(format!("attaching `{}`", attachment.key)))?;
        }
        Ok(())
    }
}
