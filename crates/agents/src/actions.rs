//! What behaviours can do with agents: bring one in, give it work, ask it
//! to decide.

use behaviour::ActionSpec;

use behaviour::ValueType as T;
use kernel::{BoxFut, Fields};
use runner::{ActionCx, ActionError, ActionResult, Registry};
use serde_json::{Value, json};

use crate::chosen::{named_in, pick};
use crate::{Agents, Slot, SlotSpec, TurnInfo, TurnRequest, dispatch};

pub(crate) fn add<F, Fut>(registry: &mut Registry, agents: &Agents, spec: ActionSpec, run: F)
where
    F: Fn(Agents, ActionCx, Fields) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = ActionResult> + Send + 'static,
{
    let agents = agents.clone();
    registry.add_fn(spec, move |cx, args| -> BoxFut<'static, ActionResult> {
        Box::pin(run(agents.clone(), cx, args))
    });
}

/// Whether `folder` is a folder within a project, written from its top.
fn within(folder: &str) -> bool {
    let parts = std::path::Path::new(folder).components();
    !folder.is_empty() && parts.into_iter().all(|part| matches!(part, std::path::Component::Normal(_)))
}

pub(crate) fn text(args: &Fields, key: &str) -> Option<String> {
    args.get(key).and_then(Value::as_str).map(str::to_string).filter(|text| !text.is_empty())
}

/// A list that was said, each of its items as text; nothing, for one that
/// was not said at all.
pub(crate) fn listed(args: &Fields, key: &str) -> Option<Vec<String>> {
    args.get(key).and_then(Value::as_array).map(|items| items.iter().map(kernel::text::display).collect())
}

/// Stops a turn if the step waiting on it goes away first: cancelled, timed
/// out, or dropped. An agent is never left working on something nobody is
/// waiting for. When the conductor itself is shutting down the turn is left
/// as it is, to be run again by the next one.
pub(crate) struct StopOnDrop {
    agents: Agents,
    engine: runner::Engine,
    turn: Option<String>,
    /// A turn left in hand that the step claimed: not yet begun here, it
    /// is let go of, which calls it off as it is begun (`turns::run`).
    claimed: bool,
}

impl StopOnDrop {
    /// Held over turns a step taken up after a restart has just claimed,
    /// before it waits on them: cut in between (its instance stopped as it
    /// was read), a claimed turn was let go of by nobody and its agent
    /// worked for nothing (card 428). Each is stopped where the step goes.
    pub(crate) fn over(agents: &Agents, cx: &ActionCx, turns: &[String]) -> Vec<StopOnDrop> {
        let (agents, engine) = (agents.clone(), cx.engine().clone());
        turns
            .iter()
            .map(|turn| StopOnDrop {
                agents: agents.clone(),
                engine: engine.clone(),
                turn: Some(turn.clone()),
                claimed: true,
            })
            .collect()
    }

    /// The step is done with it: nothing is stopped.
    pub(crate) fn disarm(mut self) {
        self.turn = None;
    }
}

impl Drop for StopOnDrop {
    fn drop(&mut self) {
        if let Some(turn) = self.turn.take()
            && !self.engine.is_halting()
        {
            let agents = self.agents.clone();
            if self.claimed {
                agents.let_go_claimed(&turn);
            }
            tokio::spawn(async move { agents.cancel(&turn).await });
        }
    }
}

/// Waits for a turn that is in an agent's queue.
pub(crate) async fn turn(agents: &Agents, cx: &ActionCx, id: String) -> Result<TurnInfo, ActionError> {
    let mut guard = StopOnDrop {
        agents: agents.clone(),
        engine: cx.engine().clone(),
        turn: Some(id.clone()),
        claimed: false,
    };
    let finished = agents.wait(&id).await?;
    guard.turn = None;
    Ok(finished)
}

/// What the argument `thread` is for.
const THREAD: &str = "continue this conversation (default: one per instance). One held in a channel (`channel:<its id>`, or `thread:<the message it hangs from>`) is that channel's: whoever applied this reads the channel (`channels:read`), or there is no such conversation";

/// What the argument `about` is for, said once for both actions that take it.
const ABOUT: &str = "what the work is, for the rule that says who it goes to where nobody is named (`std/dispatch`): whatever that rule reads, such as `{ card: shop-4, title: ..., labels: [...] }`";

const PICK: &str = "with no `slot`, and no conversation held: which it is of those with as little in hand as each \
                    other. `first`, the one brought up first (default); `turn`, each in turn; `least`, the one \
                    given the least so far; `rank`, the one ranked highest";

const APART: &str = "with a `role` and a `thread`: not an agent that another conversation is held with whose name \
                     begins with this, while there is anyone else; so that several asked about one thing (threads \
                     `review:7:1`, `review:7:2`, apart `review:7:`) are each a different agent";

fn report(turn: &TurnInfo) -> Value {
    json!({
        "available": true,
        "slot": turn.slot,
        "reply": turn.reply,
        "decision": turn.decision,
        "cost_usd": turn.cost_usd,
        "refused": turn.refused,
        "helpers": turn.helpers,
        "duration_ms": turn.finished.unwrap_or(turn.created) - turn.started.unwrap_or(turn.created),
        "again": turn.restarts,
    })
}

/// What the argument `after_restart` is for, and `restarts` with it.
const AFTER_RESTART: &str = "what becomes of the work when the daemon is stopped in the middle of it and started \
                             again: `again`, it goes on (the agent's program is taken up where it is, where it \
                             outlives the daemon, and is otherwise asked again), which is the default; `leave`, \
                             it is not begun again, and this fails saying so, for a person to look";
const RESTARTS: &str = "how many such stops in the middle of this work it goes on after at most (default 3): past \
                        that it is left for a person whatever `after_restart` says";

/// What the argument `external` is for.
const EXTERNAL: &str = "a seat of a review or a council: an external agent may take it as any agent may, by role, by \
                        name or among those named. Nothing is started for it: its turn waits in its box, told by a \
                        line there, until it answers through the command line (`agent answer`), its time runs out \
                        (`waits`) or it is called off";

/// What the argument `program_apart` is for.
const PROGRAM_APART: &str = "the agent whose work this looks at, by name or as a card names who it is given to \
                             (`agent:<name>`): it is given to nobody on the program that agent runs on, nor to that \
                             agent. An external agent's program is not known, so where it did the work only it is \
                             kept out, and where it would look it is on no program kept out";

/// What the argument `asking` is for.
const ASKING: &str = "which asking this is, in a word of the step's own that it would say again for this asking and \
                      for no other (the event that set it off, say: `\"${ string(event.seq) }\"`). Where a restart takes away \
                      a step that keeps nothing while it waits, or after its agent has answered, what is applied by \
                      the same principal under the same key and asks the same again in the same word is given the \
                      turn it asked for then, as it is by now, and the agent is not asked twice. With no word, only \
                      a turn that was still in hand is found";

/// What the argument `seats` is for.
const SEATS: &str = "ask so many agents at once, each for itself, and count what they choose: a council. Each seat is \
                     a conversation of its own (`<thread>:<seat>`), an agent apart from the other seats' while there \
                     are enough, and an asking of its own (`<asking>:<seat>`). It is decided as soon as it can be, \
                     those still looking are then called off, and what it came to is `came`. A seat that could not \
                     be asked, or whose agent could not do it, has chosen neither. With 0, or not said, one agent \
                     is asked, as where there is no council";

/// `agent.task`: an action of its own and not a function, because a step
/// that was waiting for an agent when the conductor stopped has something
/// to go on from, the turn it was waiting for.
struct Task {
    spec: ActionSpec,
    agents: Agents,
}

impl runner::Action for Task {
    fn spec(&self) -> &ActionSpec {
        &self.spec
    }

    fn run(&self, cx: ActionCx, args: Fields) -> BoxFut<'static, ActionResult> {
        Box::pin(task(self.agents.clone(), cx, args))
    }

    /// The conductor was started again while this waited: the turn it
    /// waited for is in the agent's queue still, taken up where it is or
    /// asked again there, and is waited for as before.
    fn resume(&self, cx: ActionCx, args: Fields, saved: Value) -> BoxFut<'static, ActionResult> {
        let agents = self.agents.clone();
        Box::pin(async move {
            // A council waited for several, and goes on waiting for those.
            if saved["seats"].is_array() {
                return crate::council::resume(agents, cx, args, saved).await;
            }
            let Some(id) = saved["turn"].as_str().map(str::to_string) else {
                return task(agents, cx, args).await;
            };
            // It is this step's, and nobody else's to be given.
            agents.claimed(&id);
            let guards = StopOnDrop::over(&agents, &cx, std::slice::from_ref(&id));
            cx.log('s', "went on waiting for the agent after a restart");
            let waited = held(&agents, &cx, &args, id).await;
            guards.into_iter().for_each(StopOnDrop::disarm);
            waited
        })
    }
}

/// What a step that asked for work is given of the turn it came to.
///
/// Work the built-in assistant was given and could not do is said with
/// the one command that gives that agent a program which can: here the
/// runner can be asked whose the agent is, a fleet's row or nobody's,
/// which the assistant itself could not say.
pub(crate) async fn answered(agents: &Agents, cx: &ActionCx, finished: TurnInfo) -> ActionResult {
    let Some(error) = &finished.error else {
        let mut said = report(&finished);
        said["unhidden"] = json!(agents.unhidden(&finished).await);
        // How freely its program was started, which is what its slot says
        // (`Agents::would_be` keeps that to what brings it up).
        // And what it ran on, as its slot says: what a council's ballot keeps of who answered (card 1076).
        if let Ok(Some(slot)) = agents.find(&finished.slot).await {
            said["permission"] = json!(slot.permission_mode);
            (said["program"], said["model"]) = (json!(slot.adapter), json!(slot.model.unwrap_or_default()));
        }
        return Ok(said);
    };
    if !finished.reply.is_empty()
        && let Err(err) = agents.before_failure(cx, &finished).await
    {
        cx.log('s', &format!("Could not put the earlier answer on the card: {}", err.message));
    }
    let why = match agents.find(&finished.slot).await {
        Ok(Some(slot)) if error.starts_with(extensions::builtin::CANNOT) => {
            extensions::builtin::cannot(&slot.name, &agents.whose(&slot, cx.engine()).await)
        }
        _ => error.clone(),
    };
    Err(ActionError::new(format!("{} could not do it: {why}", finished.slot)).with_data(report(&finished)))
}

/// What is said of the step whoever the work comes to: whether work cut
/// off by a stop is begun again, and after how many such stops at most.
pub(crate) fn restarting(cx: &ActionCx, args: &Fields) -> Result<(bool, Option<u32>), ActionError> {
    let again = match text(args, "after_restart").as_deref() {
        None | Some("again") => true,
        Some("leave") => false,
        Some(other) => {
            return Err(ActionError::new(format!(
                "`after_restart` is `again` or `leave`, and not `{other}`"
            )));
        }
    };
    let most = args.get("restarts").and_then(Value::as_u64).map(|most| most as u32);
    // Done again from its start: the daemon stopped before this step had
    // kept which turn it waited for. With a word for which asking it is,
    // the turn it asked for then is found below, if it had got as far as
    // asking. With none it cannot tell whether it had, and fails as a
    // step that cannot be done twice rather than ask a second time.
    if cx.again() && text(args, "asking").is_none_or(|word| word.trim().is_empty()) {
        return Err(ActionError::new(
            "was interrupted by a restart, and this action is not safe to repeat automatically",
        ));
    }
    Ok((again, most))
}

/// What came of asking for one turn: the turn, or that there was nobody
/// to ask and the step said that would do.
pub(crate) enum Asked {
    Turn(String),
    /// Nobody, with those passed over as the asker may not ask them.
    Nobody(Vec<Value>),
}

/// Chooses who the work goes to and puts it in their queue, or finds the
/// turn this asking had before a restart. Asked by whoever holds
/// `choosing`: two choices made together would both find the same agent
/// with nothing in hand.
pub(crate) async fn ask(
    agents: &Agents,
    cx: &ActionCx,
    args: &Fields,
    (again, most): (bool, Option<u32>),
) -> Result<Asked, ActionError> {
    let picked = pick(agents, cx, args).await?;
    let Some(slot) = picked.slot else { return Ok(Asked::Nobody(picked.passed)) };
    // Said now, of the step, and not later as the agent's failure; of one outside, whose program works wherever it
    // is, nothing.
    let cwd = text(args, "cwd");
    let outside = slot.external();
    if !outside {
        agents
            .workdir(&agents.placed(slot.clone(), cx.project()), cwd.as_deref(), None)
            .map_err(ActionError::new)?;
    }
    let hidden = listed(args, "hidden").unwrap_or_default();
    if let Some(wrong) = hidden.iter().find(|folder| !within(folder)) {
        return Err(ActionError::new(format!(
            "`hidden` is folders within the project, written from its top, such as `.lanes/shop-1--a`; `{wrong}` \
             is not one"
        )));
    }
    // Where the agent says what it did, in its own name. Whoever
    // asks must be allowed to post there: an agent is not a way to
    // say something in a channel the asker may not speak in.
    let channel = text(args, "channel").filter(|channel| !channel.trim().is_empty());
    if channel.is_some() && !cx.principal().can("channels:write") {
        return Err(ActionError::new(format!(
            "{} may not use `channels:write`, so an agent cannot be asked to say its reply in a channel",
            cx.principal().name
        )));
    }
    let thread = text(args, "thread").unwrap_or_else(|| format!("instance:{}", cx.process()));
    let reply_to = text(args, "answers").filter(|_| channel.is_some());
    // Said now, of the step, and not when the work is done and there is nowhere to say it.
    let into = match &channel {
        Some(channel) => Some(agents.inner.studio.channels.writable(channel, cx.principal()).await?),
        None => None,
    };
    // Kept by its id, whatever the step called it: once it has gone, another may be made under its name, and that one's
    // readers are not who this was asked before, nor is its answer theirs.
    let channel = into.as_ref().map(|(_, found)| found.id.clone());
    let (name, slot_up) = (slot.name.clone(), slot.active && !slot.leaving);
    let request = TurnRequest {
        slot: slot.name.clone(),
        kind: "task".into(),
        thread,
        prompt: text(args, "prompt").unwrap_or_default(),
        reply_to,
        labels: cx.labels().clone(),
        cwd,
        hidden,
        channel,
        options: listed(args, "options").unwrap_or_default(),
        again: Some(again),
        most,
        // Held to the time the step is given, or the turn (`within`), by
        // whoever finds it at work when no step is there to hold it.
        // And one outside to the time it is waited for, since no program of its ends.
        until: [cx.limit().map(|limit| limit.as_millis() as i64), within_of(args)?, waits_of(args, outside)?]
            .into_iter()
            .flatten()
            .min()
            .map(|limit| cx.clock().now_ms() + limit),
        place: cx.project().map(str::to_string),
        person: false,
        ..TurnRequest::default()
    };
    // Which asking this is, where the step says, and whose: whoever
    // applied this, under the name its instance is known by where it was
    // started. An instance that keeps nothing is another one when it is
    // begun again, and is known by the same name; and so is whatever
    // such an instance had started. So what started it is named by which
    // instance it is only where that one is kept, and by its own name
    // under what started it where it is not, as far up as that goes.
    // Nobody else's word finds its turn.
    let asking = text(args, "asking").filter(|word| !word.trim().is_empty());
    let asked_by = match &asking {
        Some(_) => {
            let own = cx.engine().process(cx.process()).await?;
            let mut names = vec![own.key];
            let mut above = own.parent;
            let mut under = String::new();
            while let Some(id) = above.take() {
                let one = cx.engine().process(&id).await?;
                if keeps_nothing(cx.engine(), &one.source) {
                    names.push(one.key);
                    above = one.parent;
                } else {
                    under = id;
                }
            }
            names.reverse();
            Some(format!("{}/{under}/{}", cx.principal().id, names.join("/")))
        }
        None => None,
    };
    let request = TurnRequest { asking, asked_by, ..request };
    // An agent says something only in a channel it is in: asked to say what it did in an open one,
    // it is brought in by whoever asks, before it works, so that what it says itself is its own there.
    if let Some((reader, found)) = &into {
        let (actor, open) = (format!("agent:{name}"), !found.kept && found.archived.is_none());
        if slot_up && open && !found.members.iter().any(|member| member.actor == actor) {
            let _ = agents.inner.studio.channels.bring_asked(reader, &found.id, &name).await;
        }
    }
    // Asked exactly this before, by something a restart took away, the
    // agent is not asked again: that turn is this step's now, as it is
    // by now.
    let (options, until) = (request.options.clone(), request.until);
    let asked = match agents.claim(&request).await {
        Some(id) => {
            cx.log('s', "this was asked of the agent before a restart, and that asking is gone on with");
            id
        }
        None if outside => agents.enqueue_seat(request).await?,
        None => agents.enqueue_chosen(request).await?,
    };
    // One outside is told in its box, once whichever asking it is (`crate::seated`).
    if outside {
        let card = args.get("about").and_then(|about| about.get("card")).and_then(Value::as_str);
        let place = card.map(str::to_string).or_else(|| into.map(|(_, found)| found.id)).unwrap_or_default();
        let work = text(args, "work");
        let told = crate::seated::Told {
            place,
            by: cx.principal(),
            options: &options,
            until,
            work: work.as_deref(),
        };
        agents.tell_seat(&slot, &asked, told).await;
    }
    Ok(Asked::Turn(asked))
}

async fn task(agents: Agents, cx: ActionCx, args: Fields) -> ActionResult {
    // Said of the step, whoever the work comes to.
    let restarts = restarting(&cx, &args)?;
    // Asked of several agents at once, it is a council; a text that hands
    // its count on whatever it is says none with 0.
    if crate::council::count(&args, "seats").is_some_and(|seats| seats != 0) {
        return crate::council::council(agents, cx, args, restarts).await;
    }
    // A conversation that is a channel's is read by having an agent go
    // on with it: whoever applied this reads that channel, or it is not
    // there.
    if let Some(thread) = text(&args, "thread") {
        agents.may_go_on(&thread, cx.principal()).await?;
    }
    // Who it goes to is chosen and the work put in their queue as
    // one thing: two choices made together would both find the
    // same agent with nothing in hand.
    let chosen = agents.inner.choosing.lock().await;
    let id = match ask(&agents, &cx, &args, restarts).await? {
        Asked::Turn(id) => id,
        Asked::Nobody(passed) => {
            // Who was named and could not take it, for whoever says so.
            let named = named_in(&args).unwrap_or_default();
            // And whether that one is an agent this factory does not start:
            // the work is then its own to take up, and nobody was asked.
            let external = agents.find(&named).await?.is_some_and(|slot| slot.external());
            let mut none = json!({ "available": false, "reply": "", "decision": null, "named": named, "external": external });
            crate::chosen::Picked { slot: None, passed }.said(&mut none);
            return Ok(none);
        }
    };
    drop(chosen);
    // From here a conductor that is started again goes on waiting for the
    // turn, whatever was said of work in hand then. A turn that was to be
    // left is failed by whoever finds it in hand, which says so; one that
    // had ended has its answer, which is not thrown away to ask a person
    // for what was already given.
    cx.checkpoint(json!({ "turn": id })).await?;
    held(&agents, &cx, &args, id).await
}

/// How long an external agent's seat is waited for (`waits`, [`crate::seated::WAITS`] unsaid): of one outside alone.
fn waits_of(args: &Fields, outside: bool) -> Result<Option<i64>, ActionError> {
    if !outside {
        return Ok(None);
    }
    let said = text(args, "waits").filter(|said| !said.trim().is_empty());
    let said = said.unwrap_or_else(|| crate::seated::WAITS.to_string());
    let millis = kernel::duration::parse(said.trim()).map_err(|_| {
        ActionError::new(format!(
            "`waits` is how long an external agent's seat is waited for, as `4h`; `{said}` is no time"
        ))
    })?;
    Ok(Some(millis as i64))
}

/// How long a turn may take (`within`), where it is said.
fn within_of(args: &Fields) -> Result<Option<i64>, ActionError> {
    let Some(said) = text(args, "within").filter(|said| !said.trim().is_empty()) else { return Ok(None) };
    let millis = kernel::duration::parse(said.trim()).map_err(|_| {
        ActionError::new(format!("`within` is how long the turn may take, as `45m`; `{said}` is no time"))
    })?;
    Ok(Some(millis as i64))
}

/// Waits for a turn held to the time it was given (`within`): past it its
/// program is stopped, and what the step is given says so (`cut`) and
/// fails nothing, so that whoever asked may ask the agent what it had
/// done. The time is the turn's own, kept with it, so a step taken up
/// after a restart holds it to the same.
async fn held(agents: &Agents, cx: &ActionCx, args: &Fields, id: String) -> ActionResult {
    if within_of(args)?.is_none() {
        return answered(agents, cx, turn(agents, cx, id).await?).await;
    }
    let until = agents.turn(&id).await?.until.unwrap_or(i64::MAX);
    let clock = cx.clock().clone();
    let waited = turn(agents, cx, id.clone());
    tokio::pin!(waited);
    let finished = tokio::select! {
        biased;
        finished = &mut waited => finished?,
        () = clock.sleep_until(until) => {
            agents.cancel(&id).await;
            waited.await?
        }
    };
    if finished.error.is_none() || clock.now_ms() < until {
        return answered(agents, cx, finished).await;
    }
    cx.log('s', "its time ran out, and its program was stopped");
    let mut said = report(&finished);
    (said["cut"], said["reply"], said["decision"]) = (json!(true), json!(""), Value::Null);
    Ok(said)
}

/// What a step that chose by role says of the agents it passed over.
const PASSED: &str = "with `if_available`, when there was none: each agent of the role passed over as whoever applied \
                      this may not ask it (`agent`, what it `holds` that they do not, and `why` in a sentence); \
                      absent where nobody was";

pub(crate) fn register(registry: &mut Registry, agents: &Agents) {
    add(
        registry,
        agents,
        ActionSpec::new("agent.ensure", "Bring an agent into the fleet, or update the one with this name.")
            .arg("environment", T::String, "the project environment it works under, by default the caller's")
            .making("an agent", "name")
            .required("name", T::String, "the agent's name")
            .arg("project", T::String, "the project it works in (default: this instance's)")
            .arg("channel", T::String, "a channel it should listen in")
            .arg(
                "reports",
                T::String,
                "a channel it is in to say there what it is asked there, as whatever brings it up reports \
                 there: listed among its members and asked there by its name. Into one kept to its members only \
                 where it may be in one",
            )
            .arg(
                "adapter",
                T::String,
                "what runs it: an installed extension, or `builtin` (default: this device's default)",
            )
            .arg("model", T::String, "which model, if the adapter has a choice")
            .arg("instructions", T::String, "standing instructions, given on every turn")
            .arg("scopes", T::List, "what its credential holds (no more than whoever applied this holds): said empty, the usual for an agent unless `usual` is `off`, and nothing then; not said, as it was, and the usual for a new one")
            .arg("usual", T::String, "whether `scopes` said empty means what an agent usually holds (`on`, the default) or nothing (`off`)")
            .arg("permission_mode", T::String, "how much it may do unasked: read, edit (default) or full")
            .arg(
                "role",
                T::String,
                "the role it is brought up in: a word of the fleet's own, by which work is given to whichever \
                 agent of that role is free",
            )
            .arg(
                "rank",
                T::Int,
                "how it is ranked among those of its role, the higher before the lower: read only where work is \
                 given with `pick: rank` (default: 0, or what it was)",
            )
            .arg(
                "signins",
                T::List,
                "what its program signs in with, drawn for each turn from the sign-ins the factory holds, in \
                 order: `subscription`, `key`, or the name of one, e.g. [subscription, key]; needs \
                 `secrets:use`. [] for the sign-in of whoever runs the daemon (default)",
            )
            .arg(
                "wall",
                T::String,
                "whether its program works behind a wall, shown its work and a home of its own and nothing else \
                 of this device: `on` or `off`. A new agent has one; said as nothing, it is as it was. `off` \
                 needs `shell`",
            )
            .arg(
                "reads",
                T::List,
                "what else its program may read behind its wall: folders or files, written from the top or \
                 from the home of whoever runs the daemon (`~/.cargo`); needs `shell`",
            )
            .arg("changes", T::List, "what else it may change there, written the same way; needs `shell`")
            .arg(
                "git",
                T::String,
                "what its program may do with its project's repository behind its wall: `off` (it is not there), \
                 `read` (the usual: what it changes is committed for it), `commit` (it may commit its own work, \
                 and not move the project's own branch) or `write` (all of it). Whatever is said, the \
                 repository's settings and hooks are not its to change. Said as nothing, it is as it was",
            )
            .arg(
                "secrets",
                T::List,
                "the keys its program is handed, each a secret the factory keeps under a variable of the program's \
                 environment, written `VARIABLE=name` (`REMOTE_TOKEN=remote-bot`): a key of another service's, which \
                 says what the agent may do there; needs `secrets:use`. [] for none",
            )
            .arg(
                "outlives",
                T::String,
                "whether its program goes on without the daemon: `on` or `off`. With it on, the program is started \
                 so that it does not end when the daemon does, and a daemon that is started again takes its turn up \
                 where it is, still at work or finished, and the agent is not asked again. A new agent's does not; \
                 said as nothing, it is as it was",
            )
            .arg(
                "web",
                T::String,
                "whether its program may use the web unasked: `on` or `off`. With it on, a program that asks leave \
                 before it looks something up or fetches a page is told it need not, where its package says how; \
                 turning it on takes `shell`. A new agent's may not; said as nothing, it is as it was",
            )
            .arg(
                "steps",
                T::String,
                "whether it is asked to list its steps before it starts and keep the list as it goes: `on` or \
                 `off`. With it on, one sentence asking that is added to what it is told, and its program's own \
                 list is turned on where its package says how. A new agent is not; said as nothing, it is as it was",
            )
            .arg(
                "commands",
                T::List,
                "the commands its program may run unasked under `edit`, each a program and its first words (`npm test`); \
                 naming one it may not yet run takes `shell`. Said as nothing, they are as they were",
            )
            .arg("on_stop", T::String, "what stopping it does to what waits for it: `fail`, `keep` or `hand_on`")
            .arg("order", T::String, "the order it takes what waits in: `oldest`, `people_first` or `cards_first`")
            .arg(
                "works",
                T::String,
                "where it works being of no project: `own` (its own folder, whatever it is asked about) or `asked` \
                 (the project of what each turn is about). A new one of no project works where it is asked",
            )
            .arg(
                "activates",
                T::List,
                "the blueprints it activates, each started under what brings it up and handed `slot`, its name: \
                 `usual` for those that ship for every agent, `none` alone for nothing; said empty, the usual. Not \
                 said, nothing is started for it",
            )
            .capability("agents:write")
            .output("name", "the agent's name")
            .output("adapter", "what runs it")
            .output("role", "the role it is in, if any")
            .idempotent(),
        |agents, cx, args| async move {
            // Like a child call, a slot may name an environment only from under none or the same one.
            let under = cx.engine().process(cx.process()).await?.environment;
            let named = text(&args, "environment");
            let project = text(&args, "project").or_else(|| cx.project().map(str::to_string));
            let chosen = environments::held::chosen(Some(under), named.as_deref(), "agent.ensure", project.as_deref(), false)?;
            let actor = cx.principal().actor();
            let entering = matches!(chosen, environments::held::Chosen::Named(..)).then(|| {
                environments::rules::Entering::of(&actor, &args, Some(cx.run()))
                    .managing(cx.principal().can(environments::members::MANAGES))
            });
            let spec = SlotSpec {
                environment: Some(match chosen {
                    environments::held::Chosen::Is(name) | environments::held::Chosen::Named(_, name) => name,
                    environments::held::Chosen::OneOf(_) => unreachable!("only a person chooses a default"),
                }),
                name: text(&args, "name").unwrap_or_default(),
                adapter: text(&args, "adapter"),
                // The slot resolves a missing model before it is written.
                model: args.get("model").and_then(Value::as_str).map(str::to_string),
                // Always said: the instance's, where nothing else is, and where that is none an
                // agent it brings up works in none (empty), as the text was applied for.
                project: Some(project.unwrap_or_default()),
                channel: text(&args, "channel"),
                instructions: args.get("instructions").and_then(Value::as_str).map(str::to_string),
                // Said and empty, it is what an agent usually holds: a
                // row whose cell was emptied goes back to that, where
                // saying nothing would leave it holding what it held. Told
                // `usual: off` (an agent added or changed by hand), it is nothing.
                scopes: args.get("scopes").and_then(Value::as_array).map(|scopes| {
                    match (scopes.is_empty(), text(&args, "usual").as_deref() == Some("off")) {
                        (true, false) => {
                            kernel::principal::AGENT_SCOPES.iter().map(|scope| scope.to_string()).collect()
                        }
                        _ => scopes.iter().map(kernel::text::display).collect(),
                    }
                }),
                permission_mode: text(&args, "permission_mode"),
                signins: listed(&args, "signins"),
                // Said as nothing, it is no role: an agent that had one has none.
                role: args.get("role").and_then(Value::as_str).map(str::to_string),
                rank: args.get("rank").and_then(Value::as_i64),
                wall: crate::walled::said(args.get("wall"))?,
                reads: listed(&args, "reads"),
                changes: listed(&args, "changes"),
                git: text(&args, "git"),
                secrets: listed(&args, "secrets"),
                outlives: crate::running::said(args.get("outlives"))?,
                web: crate::running::said_of_the_web(args.get("web"))?,
                steps: crate::running::said_of_steps(args.get("steps"))?,
                commands: listed(&args, "commands"),
                on_stop: text(&args, "on_stop"),
                order: text(&args, "order"),
                works: text(&args, "works"),
            };
            // One this factory does not start is nothing a behaviour
            // brings up, counts or holds: it is never a row of a fleet's.
            let outside = agents.find(&kernel::text::slug(&spec.name)).await?.filter(Slot::external);
            if let Some(outside) = outside {
                return Err(ActionError::new(format!(
                    "`{name}` is an external agent, which this factory does not start: nothing that runs here \
                     brings it up or counts it. Call the agent this brings up something else, or take `{name}` \
                     away first (`{cli} agent remove {name}`)",
                    name = outside.name,
                    cli = brand::CLI
                )));
            }
            // What it would activate, refused before anything of it is set up.
            if let Some(said) = args.get("activates") {
                let slot = kernel::text::slug(&spec.name);
                let limited = cx.labels().contains_key(runner::Engine::SHIPPED_ONLY);
                let limited = limited.then(|| (cx.process(), slot.as_str()));
                crate::reacting::may_activate(cx.engine(), cx.project(), Some(said), limited, None).await?;
            }
            agents.may_bring_now(&cx).await?;
            let slot = agents.brought(spec, cx.principal(), false, entering, Some(cx.process())).await?;
            if let Some(reports) = text(&args, "reports") {
                agents.reports_in(&reports, &slot, cx.principal()).await?;
            }
            cx.hold(&format!("agent:{}", slot.name)).await?;
            // What it does beyond the hard rules, as its slot says (decision 0026).
            if args.contains_key("activates") {
                let said = (slot.name.as_str(), args.get("activates"));
                let under = (cx.process(), cx.labels());
                agents.activate(cx.engine(), under, cx.principal(), cx.project(), said).await?;
            }
            let mut out = json!({ "name": slot.name, "adapter": slot.adapter, "project": slot.project });
            if !slot.role.is_empty() {
                out["role"] = json!(slot.role);
            }
            Ok(out)
        },
    );

    registry.add(Task {
        spec: ActionSpec::new("agent.task", "Give an agent a piece of work and wait for it to finish.")
            .required("prompt", T::String, "what to do")
            .arg(
                "slot",
                T::String,
                "which agent, by its name, or as a record names one (`agent:<name>`; what names a person names no \
                 agent). Default: the one a `thread` that is named was last held with, or else whichever is \
                 available for the project, one with nothing in hand first",
            )
            .arg(
                "given",
                T::String,
                "who the work is given to, as a record says it, where `slot` names nobody: the same is taken of \
                 it as of `slot`",
            )
            .arg(
                "role",
                T::String,
                "with no `slot`: only an agent brought up in this role, whichever of them has nothing in hand",
            )
            .arg("thread", T::String, THREAD)
            .arg("apart", T::String, APART)
            .arg("not", T::List, "agents that may not take it, by name, whatever names them: such as those whose work it looks at")
            .arg("pick", T::String, PICK)
            .arg("about", T::Object, ABOUT)
            .arg(
                "cwd",
                T::String,
                "the directory the agent works in, relative to its project (default: the project itself); a conversation is carried on only where it was held",
            )
            .arg(
                "hidden",
                T::List,
                "folders within its project, from the project's top, its program is not shown, such as the places other pieces of work on the same item are done in; held by its wall, and by nothing where it has none (`unhidden`)",
            )
            .arg(
                "if_available",
                T::Bool,
                "succeed with `available: false` when there is no agent, instead of failing",
            )
            .arg(
                "channel",
                T::String,
                "a channel the agent says its reply in, as itself, when it has finished (default: it is said nowhere); needs `channels:write` as well. Where `thread` is one of that channel's (`thread:<message>`), it is said in that thread, and the agent is shown what was said there",
            )
            .arg("answers", T::String, "with `channel`: the id of a message there its reply answers, said beside it")
            .arg(
                "options",
                T::List,
                "ways the work may end that the agent chooses between, e.g. [done, ask]; the choice is `decision`, and is null when it made none",
            )
            .arg("after_restart", T::String, AFTER_RESTART)
            .arg("restarts", T::Int, RESTARTS)
            .arg("asking", T::String, ASKING)
            .arg("within", T::String, "how long the turn may take, as `45m`: past it the agent's program is stopped and this ends with `cut`, failing nothing, for whoever asked to ask it what it had done; one agent's, and not a council's")
            .arg("seats", T::Int, SEATS)
            .arg("needed", T::Int, "with `seats`: how many have to choose `yes` for it to pass; more than half of them, if 0 or not said")
            .arg("looker", T::String, "with `seats`: the agents who look, by name, apart by spaces, each in a seat from the first in place of one chosen of the role; any seat over is the role's")
            .arg("yes", T::String, "with `seats`: the choice counted for the work (default `approve`)")
            .arg("no", T::String, "with `seats`: the choice counted against it (default `send_back`)")
            .arg("decides", T::String, "with `seats`: `enough` (the usual), decided as soon as it can be; `all`, decided once every seat has chosen, none called off")
            .arg("external", T::Bool, EXTERNAL)
            .arg("waits", T::String, "with `external`: how long an external agent is waited for to answer, as `4h` (default `1d`); then its seat is called off, having chosen neither")
            .arg("work", T::String, "with `external`: what an external agent is told it is asked to do, in place of sitting in a seat, as `work a step of Brief`")
            .arg("program_apart", T::String, PROGRAM_APART)
            // The same done twice where it says which asking it is, and
            // refused by itself where it does not (`task`).
            .idempotent()
            .capability("agents:write")
            .output("reply", "what the agent said, without the line it chose on")
            .output("decision", "the option it chose, where it was given some; null when it chose none")
            .output("available", "whether there was an agent to ask")
            .output("named", "with `if_available`, when there was none: the agent that was named and is not up, if one was")
            .output("passed", PASSED)
            .output("external", "with `if_available`, when there was none: whether the agent that was named is one this factory does not start, which takes up what is given to it itself")
            .output("slot", "the agent that did it")
            .output("unhidden", "with `hidden`: that its program was shown them all the same, having no wall to hide them")
            .output("cost_usd", "what the turn cost, where the adapter reports it")
            .output("refused", "what the agent's program said it was refused as it went, each by a word, where its package says how it tells; none where it said nothing")
            .output("helpers", "the helpers the agent's program said it started, each with what it was given to do (`words`) and what it took (`tokens`, `cost_usd`) where it said; none where it said nothing")
            .output("permission", "how much its program was let do unasked, as its agent's slot says: `read`, `edit` or `full`")
            .output("program", "the program its agent runs on, as its slot says")
            .output("model", "the model its agent's slot names, empty only for an agent still needing a model")
            .output("again", "how many times the daemon was stopped in the middle of it and started again; 0 where it never was")
            .output("cut", "with `within`: its time ran out and its program was stopped, saying nothing")
            .output("duration_ms", "how long the turn took")
            .output("came", "with `seats`: `passed`, `failed` or `undecided`")
            .output("by", "with `seats`: who decided it, those who chose `yes` or those who chose `no`")
            .output("words", "with `seats`: what they said, each as `<agent>: <words>` where several look")
            .output("approved", "with `seats`: how many chose `yes`")
            .output("against", "with `seats`: how many chose `no`")
            .output("votes", "with `seats`: each seat that was counted, in order, with who sat, what it chose and what it said")
            .output("went_on", "with `seats`: each agent the daemon was stopped in the middle of, with how often")
            // The two rules a turn is given by, which are asked and
            // which no text that gives work writes.
            .reaching(dispatch::RULE)
            .reaching(crate::rule::RULE),
        agents: agents.clone(),
    });

    add(
        registry,
        agents,
        ActionSpec::new("agent.consult", "Ask an agent to look at something and choose what happens next.")
            .required("prompt", T::String, "what to look at, and what the choice is about")
            .required("options", T::List, "the answers to choose between, e.g. [retry, fail]")
            .arg(
                "slot",
                T::String,
                "which agent (default: the one a `thread` that is named was last held with, or else whichever is \
                 available for the project, one with nothing in hand first)",
            )
            .arg(
                "role",
                T::String,
                "with no `slot`: only an agent brought up in this role, whichever of them has nothing in hand",
            )
            .arg("thread", T::String, THREAD)
            .arg("apart", T::String, APART)
            .arg("pick", T::String, PICK)
            .arg("about", T::Object, ABOUT)
            .arg(
                "if_available",
                T::Bool,
                "succeed with `available: false` when there is no agent, instead of failing",
            )
            .capability("agents:write")
            .output(
                "decision",
                "the option chosen; in a failure hook, `retry`, `continue` and `fail` take effect",
            )
            .output("reply", "what the agent said")
            .output("available", "whether there was an agent to ask")
            .output("passed", PASSED)
            .reaching(dispatch::RULE)
            .reaching(crate::rule::RULE),
        |agents, cx, args| async move {
            if let Some(thread) = text(&args, "thread") {
                agents.may_go_on(&thread, cx.principal()).await?;
            }
            let chosen = agents.inner.choosing.lock().await;
            let picked = pick(&agents, &cx, &args).await?;
            let Some(slot) = picked.slot.clone() else {
                let mut none = json!({ "available": false, "reply": "", "decision": null });
                picked.said(&mut none);
                return Ok(none);
            };
            let options: Vec<String> = args
                .get("options")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .map(kernel::text::display)
                .collect();
            if options.is_empty() {
                return Err(ActionError::new("`options` needs at least one answer to choose from"));
            }
            let request = TurnRequest {
                slot: slot.name,
                kind: "consult".into(),
                thread: text(&args, "thread").unwrap_or_else(|| format!("instance:{}", cx.process())),
                prompt: text(&args, "prompt").unwrap_or_default(),
                options,
                labels: cx.labels().clone(),
                place: cx.project().map(str::to_string),
        person: false,
                ..TurnRequest::default()
            };
            let id = agents.enqueue_chosen(request).await?;
            drop(chosen);
            let finished = turn(&agents, &cx, id).await?;
            match &finished.error {
                None => Ok(report(&finished)),
                Some(error) => Err(ActionError::new(format!("{} did not decide: {error}", finished.slot))
                    .with_data(report(&finished))),
            }
        },
    );

    add(
        registry,
        agents,
        ActionSpec::new("agent.stop", "Stop an agent: at once, or when it has finished what it has in hand.")
            .required("name", T::String, "the agent's name")
            .arg(
                "idle",
                T::Bool,
                "let it finish what it has in hand first: it is given no more work from now, and is stopped \
                 when it has none (default: it is stopped at once, and what it was doing with it)",
            )
            .arg(
                "queue",
                T::String,
                "stopped at once, what waits for it: `fail`, `keep` or `hand_on`; its slot's, if unsaid",
            )
            .capability("agents:write")
            .output("stopped", "the agent's name")
            .output("leaving", "whether it is still finishing what it had in hand")
            .idempotent(),
        |agents, cx, args| async move {
            let name = text(&args, "name").unwrap_or_default();
            // One stopped already is left so, and only let go of: what a
            // role held itself, and what its own text stopped first.
            let stopped = agents.find(&name).await?.is_some_and(|slot| !slot.active);
            let leaving = if stopped {
                false
            } else if args.get("idle").and_then(Value::as_bool).unwrap_or(false) {
                !agents.leave(&name, cx.principal()).await?
            } else {
                let queue = text(&args, "queue").map(|word| kernel::queues::OnStop::of(&word)).transpose();
                agents.stop_as(&name, queue.map_err(ActionError::new)?, cx.principal()).await?;
                false
            };
            let _ = cx.release(&format!("agent:{name}")).await;
            Ok(json!({ "stopped": name, "leaving": leaving }))
        },
    );
}

/// Whether a behaviour's text says that what it is doing is not written
/// down as it goes (`durable: false`, said at the top of the text): an
/// instance of it that the daemon was stopped under is over, and begun
/// again is another instance under the same name.
pub(crate) fn keeps_nothing(engine: &runner::Engine, source: &str) -> bool {
    // A behaviour says so of itself.
    if let Some(says) = engine.behaviour_keeps_nothing(source) {
        return says;
    }
    source.lines().filter_map(|line| line.strip_prefix("durable:")).any(|said| {
        let said = said.split('#').next().unwrap_or_default().trim();
        said.trim_matches(|quote| quote == '"' || quote == '\'') == "false"
    })
}
