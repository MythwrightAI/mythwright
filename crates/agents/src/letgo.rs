//! Letting go of what was asked before a restart, by something that is
//! over without having asked for it again (`agent.let_go`).
//!
//! A turn an agent had in hand when the daemon stopped, or had waiting in
//! its queue, is begun as it starts, before anybody asks for it, so that
//! the work goes on; what
//! asked for it is asked for again by whatever started it, and is given
//! that turn ([`Agents::claim`]). Something that keeps nothing as it goes
//! may come to an end this time without asking: a card's round begun
//! again finds that somebody moved the card away meanwhile, or is stopped
//! by that move before it has come to its agent. Nothing then waits for
//! the turn, and its agent would work for nobody. So whatever started it,
//! once it is over, lets go of what it asked: each such turn that nobody
//! has asked for since this daemon began is called off, and its program
//! ended ([`Agents::let_go_under`]).

use behaviour::ActionSpec;

use behaviour::ValueType as T;
use runner::{ActionCx, ActionError, Engine, ProcessFilter, ProcessInfo, Registry};
use serde_json::json;

use crate::Agents;
use crate::actions::{add, keeps_nothing, text};
use crate::asked::Left;

pub(crate) fn register(registry: &mut Registry, agents: &Agents) {
    add(
        registry,
        agents,
        ActionSpec::new(
            "agent.let_go",
            "Call off what something this started asked of an agent before the daemon last stopped, once it is \
             over without having asked for it again: begun again as the daemon started, nobody waits for it.",
        )
        .required(
            "under",
            T::String,
            "the key of what this started (`as:` of the step that started it); what that asked, or anything it \
             started, is let go of",
        )
        .capability("agents:write")
        .output("called_off", "the turns called off: none where whatever asked had asked for each again")
        .idempotent(),
        |agents, cx, args| async move {
            let under = text(&args, "under").ok_or_else(|| ActionError::new("`under` names what this started"))?;
            let asker = asker(&cx, &under).await?;
            let called_off = agents.let_go_under(&asker).await;
            if !called_off.is_empty() {
                cx.log('s', &format!("let go of {}, which nobody asked for again", called_off.join(", ")));
            }
            Ok(json!({ "called_off": called_off }))
        },
    );
}

/// Who `under`, started by this instance, is as a turn it asked for keeps
/// it (`asked_by` of `agent.task`): whoever applied this, the instance
/// above that keeps what it does, and the names under that of those that
/// keep nothing, down to `under`.
async fn asker(cx: &ActionCx, under: &str) -> Result<String, ActionError> {
    let mut names = vec![under.to_string()];
    let mut at = Some(cx.process().to_string());
    let mut kept = String::new();
    while let Some(id) = at.take() {
        let one = cx.engine().process(&id).await?;
        if keeps_nothing(cx.engine(), &one.source) {
            names.push(one.key);
            at = one.parent;
        } else {
            kept = id;
        }
    }
    names.reverse();
    Ok(format!("{}/{kept}/{}", cx.principal().id, names.join("/")))
}

/// Who an instance is as a turn it asked for keeps it (`asked_by` of
/// `agent.task`, read the same way): whoever runs it, the instance above
/// it that keeps what it does, and the names under that of it and of
/// those between that keep nothing.
async fn asker_of(engine: &Engine, info: &ProcessInfo) -> String {
    let (mut names, mut above, mut kept) = (vec![info.key.clone()], info.parent.clone(), String::new());
    while let Some(id) = above.take() {
        let Ok(one) = engine.process(&id).await else { break };
        if keeps_nothing(engine, &one.source) {
            names.push(one.key);
            above = one.parent;
        } else {
            kept = id;
        }
    }
    names.reverse();
    format!("{}/{kept}/{}", info.principal.id, names.join("/"))
}

impl Agents {
    /// Whether any turn an earlier daemon left is still to be asked for
    /// again: what follows is looked at only then, so that a factory that
    /// has none does nothing more as anything stops.
    fn any_left(&self) -> bool {
        let left = self.inner.left_in_hand.lock().expect("agents lock");
        left.values().any(|left| matches!(left, Left::Open | Left::Waiting))
    }

    /// Lets go of what `info` asked before the daemon last stopped, and
    /// what anything under it that keeps nothing asked, as it is stopped:
    /// it keeps what it does, so it is not begun again, and nobody will
    /// ask for those turns again. Stopped as the daemon started (its stop
    /// owed), or by a run taken up after it, its agent was otherwise left
    /// at work for nobody (card 428: a review whose card was moved away,
    /// a discussion taken away). What keeps nothing is begun again by
    /// whatever started it, which asks again, or lets go itself (card 426).
    pub(crate) async fn let_go_of_stopped(&self, engine: &Engine, info: &ProcessInfo) {
        if !self.any_left() || keeps_nothing(engine, &info.source) {
            return;
        }
        self.let_go_under(&asker_of(engine, info).await).await;
        self.let_go_under(&format!("{}/{}", info.principal.id, info.id)).await;
    }

    /// As the daemon starts, once what was running is taken up: lets go of
    /// each turn left in hand whose asker was over before the daemon
    /// stopped, its turn not yet called off (the step cut by the stop calls
    /// it off a moment after): the instance above it that keeps what it
    /// does is over, or the one under that which asked keeps what it does
    /// and is over. What the turns that were let go of are.
    pub async fn let_go_of_the_gone(&self, engine: &Engine) -> Vec<String> {
        if !self.any_left() {
            return Vec::new();
        }
        let open: Vec<String> = {
            let left = self.inner.left_in_hand.lock().expect("agents lock");
            left.iter()
                .filter(|(_, left)| matches!(left, Left::Open | Left::Waiting))
                .map(|(id, _)| id.clone())
                .collect()
        };
        let mut called_off = Vec::new();
        for id in open {
            let Some(by) = self.turn(&id).await.ok().and_then(|turn| turn.asked_by) else { continue };
            if gone(engine, &by).await {
                called_off.extend(self.let_go_under(&by).await);
            }
        }
        called_off
    }
}

/// Whether what `by` names (`asked_by`) is over and will ask for nothing
/// again. An instance is called by a name that may hold a `/`, so the one
/// under the kept instance is found among its children by the names `by`
/// begins with.
async fn gone(engine: &Engine, by: &str) -> bool {
    let Some((_, rest)) = by.split_once('/') else { return false };
    let Some((kept, names)) = rest.split_once('/') else { return false };
    if kept.is_empty() {
        return false;
    }
    match engine.process(kept).await {
        Ok(above) if above.status.is_live() => {}
        Ok(_) => return true,
        // Not found where it is looked for: nothing is said of it.
        Err(_) => return false,
    }
    let filter = ProcessFilter { parent: Some(kept.to_string()), limit: 10_000, ..ProcessFilter::default() };
    let under = engine.processes(filter).await.unwrap_or_default();
    let named = |one: &&ProcessInfo| names == one.key || names.starts_with(&format!("{}/", one.key));
    match under.iter().filter(named).max_by_key(|one| one.created) {
        Some(asked) => !asked.status.is_live() && !keeps_nothing(engine, &asked.source),
        None => false,
    }
}
