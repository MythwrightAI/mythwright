//! What a run of an instance that keeps nothing as it goes is part of,
//! where it is begun again under a kept step that the conductor's stop
//! cut in the middle of (card 63).
//!
//! An instance of a text that says `durable: false` is over when the
//! conductor stops under it, and the kept step that asked for it, taken
//! up, asks for it again: begun again, it is another instance with
//! another run, under the same name. So the steps of that run cannot find
//! what they said by their run, as a step of a kept run that is done
//! again does: their run is new. What they had said they would say a
//! second time (a card's round said again that its agent worked it, what
//! it posts where its stage reports).
//!
//! They are found by the asking instead: the kept step that asked, and
//! below it each step that called and the name what it called is known
//! by, down to the run. That is the same for the run before and the run
//! begun again, and for nothing else: another asking of the same name is
//! another run of the kept step's, or another kept step, and two children
//! of one step have two names. It is carried down as a run of a child is
//! begun ([`within`], [`current`]), and only where the kept step was taken
//! up after a stop: a run begun the first time is told nothing and looks
//! for nothing, so what it costs is a few readings at a restart.
//!
//! A run that keeps nothing is held to it a level at a time, from what is
//! kept of every run: which step asked for it and the name its instance
//! has (`runs::Store::asked_of`). What is looked for is only what was said
//! after the kept step began ([`Anew::after`], [`Anew::since`]).

use std::sync::Arc;

use crate::engine::Engine;
use crate::run::RunCx;

/// The asking a run that keeps nothing is part of, under a kept step that
/// was taken up after a stop.
#[derive(Clone, Debug)]
pub(crate) struct Anew {
    /// The kept run whose step asked.
    top: String,
    /// Below it, from the top down: the step that called, and the name
    /// what it called is known by.
    levels: Vec<(String, String)>,
    /// Where the kept step began, in the journal of the conductor that
    /// keeps the run (`journal`): what was said under it was said after
    /// this. A place in it means nothing in another.
    pub after: u64,
    pub journal: String,
    /// When it began, to the millisecond, for what is kept by when.
    pub since: i64,
}

tokio::task_local! {
    static ANEW: Arc<Anew>;
}

/// The asking a run being begun here is part of, where it is one begun
/// again.
pub(crate) fn current() -> Option<Arc<Anew>> {
    ANEW.try_with(Clone::clone).ok()
}

/// What a run of `live`'s steps being begun is part of: the asking it
/// is begun in, where it keeps nothing as it goes and is begun anew and
/// not taken up.
pub(crate) fn of_run(live: &crate::engine::Live, taken_up: bool) -> Option<Arc<Anew>> {
    current().filter(|_| !taken_up && !live.blueprint().durable)
}

/// Does `work` as a part of `anew`, where there is one.
pub(crate) async fn within<T>(anew: Option<Arc<Anew>>, work: impl Future<Output = T>) -> T {
    match anew {
        Some(anew) => ANEW.scope(anew, work).await,
        None => work.await,
    }
}

/// What a call or a spawn by `step` of `cx`'s run, of its child called
/// `key`, is part of: where `cx`'s run is kept and the step, a call, was
/// under way when the conductor stopped, the asking begins there; where
/// `cx`'s run keeps nothing and is part of one, it goes on below it. A
/// step done for each of a list names a child for each, so the name tells
/// the elements apart. Nothing otherwise.
pub(crate) async fn of_call(
    cx: &RunCx,
    step: &str,
    key: &str,
    again: bool,
    spawned: bool,
) -> Option<Arc<Anew>> {
    let level = (step.to_string(), key.to_string());
    match (cx.kept(), &cx.anew) {
        (true, _) if again && !spawned => {
            let (after, since) = crate::intrinsic::first_began(cx, step).await?;
            let journal = cx.engine.own().name().to_string();
            Some(Arc::new(Anew { top: cx.run_id.clone(), levels: vec![level], after, journal, since }))
        }
        (false, Some(above)) => {
            let mut levels = above.levels.clone();
            levels.push(level);
            Some(Arc::new(Anew { levels, ..(**above).clone() }))
        }
        _ => None,
    }
}

/// The asking a step's own action is part of, where its run is one begun
/// again: for its first try, and not for an element of a list, inside a
/// task, or for what is done around it, none of which a run of before
/// would tell apart from the next by its name alone. And for a rule that
/// watches the step, the first time it fires: what it says is said by the
/// step, as what its action says is. A rule is told no try (`attempt` 0,
/// `hooks::watch`): a command begun again with its run ran past its time
/// again and said a second time that it did (`std/run`, `card.slow`).
pub(crate) fn of_step<'a>(call: &crate::step::Call<'a>) -> Option<&'a Arc<Anew>> {
    let first = call.rule.is_none_or(|(_, nth)| nth == 1);
    let plain = call.entry.is_none() && call.list.is_none() && first && (!call.around || call.rule.is_some());
    let tried = call.attempt == 1 || (call.rule.is_some() && call.attempt == 0);
    let once = tried && call.element.is_none() && call.cx.under.is_empty();
    match plain && once && !call.again && !call.step.is_empty() {
        true => call.cx.anew.as_ref(),
        false => None,
    }
}

impl Anew {
    /// What the run this one is begun again in the place of made under
    /// `key`: found a level at a time from the kept step's run, the first
    /// level the one the conductor's stop ended (the last there by its
    /// name that is over), and each below it the last by its name. So a
    /// call of a run begun again begins its child on what the one before
    /// began it on.
    pub(crate) async fn made_before(&self, engine: &Engine, key: &str) -> Option<runs::InstanceInfo> {
        let store = &engine.inner.store;
        let mut parent = store.run(&self.top).await.ok()??.instance;
        for (nth, (_, level)) in self.levels.iter().enumerate() {
            let found = match nth {
                0 => store.last_over_by_key(&parent, level).await,
                _ => store.last_instance_by_key(&parent, level).await,
            };
            parent = found.ok()??.id;
        }
        store.last_instance_by_key(&parent, key).await.ok()?
    }
}

impl Engine {
    /// Whether `run` was a run of the same asking as `anew`: asked for by
    /// the same steps, of children of the same names, a level at a time
    /// up to the kept step's run. A run begun again is one; the run it
    /// was begun again in the place of is another.
    ///
    /// A run a call began says which step asked for it. One a spawn began
    /// says none, and is of the run of what it is a child of: below the
    /// kept step everything keeps nothing, and has that one run.
    pub(crate) async fn alike(&self, anew: &Anew, run: &str) -> bool {
        let store = &self.inner.store;
        let mut run = run.to_string();
        for (step, key) in anew.levels.iter().rev() {
            let Ok(Some(asked)) = store.asked_of(&run).await else { return false };
            if &asked.key != key {
                return false;
            }
            run = match (&asked.by, &asked.parent) {
                (Some(by), _) => match by.split_once('\n') {
                    Some((above, by_step)) if by_step == step => above.to_string(),
                    _ => return false,
                },
                (None, Some(parent)) => match store.last_main_run(parent).await {
                    Ok(Some(above)) => above.id,
                    _ => return false,
                },
                (None, None) => return false,
            };
        }
        run == anew.top
    }
}
