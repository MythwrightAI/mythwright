//! What a conductor does, and only an installed one: each action declares
//! no capability and asks for itself whether the step asking is the
//! installed conductor of its project, read from the rows, running as its
//! own `Bot`; the two that give and stop a project's conductor, whether
//! it is the factory's.
//!
//! So a person's own blueprint, or a second `std/conductor` under another
//! key, is refused each of them, and what a conductor may begin needs no
//! more than it holds (`kernel::CONDUCTOR_SCOPES`).

use behaviour::ActionSpec;
use behaviour::ValueType as T;
use behaviours::conducts::NAME;
use kernel::{BoxFut, Fields, Principal};
use runner::{ActionCx, ActionError, ActionResult, Engine, ProcessFilter, ProcessInfo, Registry};
use serde_json::{Value, json};

use crate::Conducting;
use crate::answer::live;

/// The most failures a page of `process.owed` hands: a run decides three things of each (say, tell, decide), and a
/// few beside, under its ceiling of decisions (`behaviour::MOST_DECIDED`).
pub const MOST_PAGE: usize = (behaviour::MOST_DECIDED - 16) / 3;

pub fn register(registry: &mut Registry, conducting: &Conducting) {
    let it = conducting.clone();
    registry.add_fn(
        ActionSpec::new(
            "process.owed",
            "What the conductor asking owes: the live processes at the top of its project that nothing live looks \
             after, and nothing where its project is gone or in the Trash; for the factory's, also each project's \
             conductor that nothing live looks after, every project, those with no conductor, and the projects that \
             are gone whose conductor or what keeps their runs is live. Writes nothing.",
        )
        .arg(
            "page",
            T::Number,
            "at most so many failures handed at once, of those to decide and those whose word is owed together, the \
             oldest first; the rest are kept, undecided, for the next page (`more`). At most 80, so that a run that \
             decides three things of each stays under its ceiling of decisions. All of them where none is said",
        )
        .output("adopt", "the processes to take up, by id")
        .output("projects", "every project, by id (the factory's only)")
        .output("unconducted", "the projects with no live conductor (the factory's only)")
        .output("gone", "the projects that are gone whose conductor, or what keeps their runs, is live (the factory's only)")
        .output("owed", "the failures to decide, each with its `instance`, `name`, whether it had `stood`, whether a `newer` one is under its key, and the `run` that failed")
        .output("unsaid", "the failures whose word in the channel was kept as owed, now that it may be said there, each with its `instance`, `name` and the `run` that failed")
        .output("more", "whether more is owed than the page handed: what is to be asked for next")
        .output("greet", "what the factory's owes saying once ever in its own channel: `greeting` on a new factory, `note` on one from before, nothing once either is said (the factory's only)")
        .idempotent()
        .deciding(),
        move |cx, args| -> BoxFut<'static, ActionResult> {
            let it = it.clone();
            Box::pin(async move {
                let me = it.installed(&cx).await?;
                let page = args.get("page").and_then(Value::as_u64).filter(|page| *page > 0);
                let page = page.map(|page| (page as usize).min(MOST_PAGE));
                let owed = it.owed(&cx, &me, page).await.map_err(failed)?;
                let held = if cx.project().is_none() { it.held.lock().expect("held lock").take() } else { None };
                if let Some((reached, go)) = held {
                    reached.cancel();
                    go.cancelled().await;
                }
                Ok(owed)
            })
        },
    );

    let it = conducting.clone();
    registry.add_fn(
        ActionSpec::new(
            "process.adopt",
            "Have the conductor asking look after a live process at the top of its project that nothing live looks \
             after; the factory's also a project's conductor so. The same asked twice writes once.",
        )
        .required("instance", T::String, "the process, by its instance's id")
        .output("adopted", "whether it wrote: false where the conductor looked after it already")
        .idempotent(),
        move |cx, args| -> BoxFut<'static, ActionResult> {
            let it = it.clone();
            Box::pin(async move {
                let me = it.installed(&cx).await?;
                it.adopt(&cx, &me, &text(&args, "instance")).await
            })
        },
    );

    let it = conducting.clone();
    registry.add_fn(
        ActionSpec::new(
            "conductor.ensure",
            "Give a project its conductor, as that conductor and looked after by the factory's: the factory's \
             conductor alone asks it. Found where it is there already.",
        )
        .required("project", T::String, "the project, by its id")
        .arg(
            "again_most",
            T::Int,
            "where the project's conductors failed so many times within `again_within`, none is made now, and \
             why is said (`held`): one that fails as it begins is not made again and again. None held, if 0 or \
             not said",
        )
        .arg("again_within", T::String, "how far back failures are counted, as `10m`; ten minutes, if not said")
        .output("instance", "its conductor; nothing where it was held")
        .output("created", "whether it was made now")
        .output("held", "why none was made, where it was held; nothing otherwise")
        .idempotent(),
        move |cx, args| -> BoxFut<'static, ActionResult> {
            let it = it.clone();
            Box::pin(async move {
                let me = it.installed(&cx).await?;
                factorys(&cx, "conductor.ensure")?;
                let project = text(&args, "project");
                let most = args.get("again_most").and_then(Value::as_u64).unwrap_or(0);
                if most > 0 {
                    let within = text(&args, "again_within");
                    let within = if within.trim().is_empty() { "10m".to_string() } else { within };
                    let within = kernel::duration::parse(&within).map_err(ActionError::new)?;
                    let since = cx.engine().journal().now_ms().saturating_sub(within as i64);
                    let failed = failed_lately(cx.engine(), &project, since).await.map_err(failed)?;
                    if failed >= most as usize {
                        let why = format!(
                            "the conductor of `{project}` failed {failed} times within {}: none is made again until \
                             a person looks (`{cli} conductor {project}`), or the daemon starts again",
                            kernel::duration::format(within),
                            cli = brand::CLI
                        );
                        return Ok(json!({ "instance": null, "created": false, "held": why }));
                    }
                }
                let applied = ensure(cx.engine(), &it, &project, &me.id).await.map_err(failed)?;
                Ok(json!({ "instance": applied.instance, "created": applied.created, "held": null }))
            })
        },
    );

    let it = conducting.clone();
    registry.add_fn(
        ActionSpec::new(
            "conductor.stop",
            "Stop the conductor of a project that is gone, and what keeps its runs: the factory's conductor \
             alone asks it.",
        )
        .required("project", T::String, "the project that is gone, by its id")
        .output("stopped", "whether there was either to stop")
        .idempotent(),
        move |cx, args| -> BoxFut<'static, ActionResult> {
            let it = it.clone();
            Box::pin(async move {
                it.installed(&cx).await?;
                factorys(&cx, "conductor.stop")?;
                let project = text(&args, "project");
                if it.projects.get(&project).await.is_ok() {
                    return Err(ActionError::new(format!(
                        "the conductor of `{project}` was not stopped: the project is there, and it looks after it"
                    )));
                }
                let stopped = let_go(cx.engine(), &it, &project).await.map_err(failed)?;
                Ok(json!({ "stopped": stopped }))
            })
        },
    );
}

/// Whether something live looks after `one`.
pub(crate) async fn looked_after(engine: &Engine, one: &ProcessInfo) -> bool {
    match one.supervisor.as_deref() {
        Some(supervisor) => engine.is_there(supervisor).await,
        None => false,
    }
}

pub(crate) fn text(args: &Fields, name: &str) -> String {
    args.get(name).and_then(Value::as_str).unwrap_or_default().to_string()
}

pub(crate) fn failed(err: kernel::Error) -> ActionError {
    ActionError::new(err.message)
}

/// Refuses all but the factory's conductor.
fn factorys(cx: &ActionCx, action: &str) -> Result<(), ActionError> {
    match cx.project() {
        None => Ok(()),
        Some(project) => Err(ActionError::new(format!(
            "`{action}` is the factory's conductor's alone, and the conductor of `{project}` asked it"
        ))),
    }
}

impl Conducting {
    /// The installed conductor the step asking is, read from the rows; a
    /// refusal for anything else.
    pub(crate) async fn installed(&self, cx: &ActionCx) -> Result<ProcessInfo, ActionError> {
        let project = cx.project();
        let refused = || {
            ActionError::new(format!(
                "only the installed conductor of {} does this: the live `{NAME}` there under its key, running as \
                 its own, and `{}` is not it",
                match project {
                    Some(project) => format!("`{project}`"),
                    None => "the factory".to_string(),
                },
                cx.process(),
            ))
        };
        if cx.principal().id != Principal::conductor(project).id {
            return Err(refused());
        }
        match self.answer.installed(cx.engine(), project).await.map_err(failed)? {
            Some(me) if me.id == cx.process() => Ok(me),
            _ => Err(refused()),
        }
    }

    /// What `me` owes ([`process.owed`]).
    async fn owed(&self, cx: &ActionCx, me: &ProcessInfo, page: Option<usize>) -> kernel::Result<Value> {
        let project = cx.project();
        // A project gone, or in the Trash, has its conductor stopped by the factory's, which may come after it
        // hears what failed there (the daemon stopped between the two, train 91): until then it owes nothing,
        // and what failed there is left as it was, its own, to be decided once the project is given back.
        if let Some(project) = project
            && !self.projects.list().await?.iter().any(|one| one.id == project)
        {
            return Ok(json!({ "adopt": [], "owed": [], "unsaid": [] }));
        }
        let mut adopt: Vec<String> = Vec::new();
        for one in cx.engine().to_adopt(project).await? {
            if one.id != me.id && crate::answer::named(&one.behaviour) != NAME {
                adopt.push(one.id);
            }
        }
        // A page of what failed at a time, where the conductor asks for one: what it owes beyond that, the runner keeps.
        let (owed, more) = self.failures(cx.engine(), project, me, page).await?;
        let (unsaid, beyond) =
            self.unsaid(cx.engine(), me, page.map(|page| page.saturating_sub(owed.len()))).await?;
        let more = more || beyond;
        if project.is_some() {
            return Ok(json!({ "adopt": adopt, "owed": owed, "unsaid": unsaid, "more": more }));
        }
        let conductors: Vec<ProcessInfo> =
            live(cx.engine()).await?.into_iter().filter(|one| one.project.is_some()).collect();
        for one in &conductors {
            if !looked_after(cx.engine(), one).await {
                adopt.push(one.id.clone());
            }
        }
        let projects: Vec<String> = self.projects.list().await?.into_iter().map(|one| one.id).collect();
        let conducted: Vec<String> = conductors.iter().filter_map(|one| one.project.clone()).collect();
        let unconducted: Vec<&String> = projects.iter().filter(|one| !conducted.contains(one)).collect();
        // What keeps a project's runs is looked for too: one whose conductor was stopped by hand before its
        // project went has no conductor for this to find it by (card 1378).
        let mut gone: Vec<String> = conducted.iter().filter(|one| !projects.contains(one)).cloned().collect();
        for kept in crate::kept::all(cx.engine()).await? {
            if let Some(project) = kept.project
                && !projects.contains(&project)
                && !gone.contains(&project)
            {
                gone.push(project);
            }
        }
        let greet = self.greet_owed().await?;
        Ok(json!({
            "adopt": adopt, "owed": owed, "unsaid": unsaid, "more": more, "projects": projects, "unconducted": unconducted, "gone": gone,
            "greet": greet,
        }))
    }

    /// Has `me` take up `id` ([`process.adopt`]).
    async fn adopt(&self, cx: &ActionCx, me: &ProcessInfo, id: &str) -> ActionResult {
        let refused = |why: &str| ActionError::new(format!("`{id}` was not taken up: {why}"));
        let row = cx.engine().process(id).await.map_err(|_| refused("there is no such process"))?;
        if row.supervisor.as_deref() == Some(me.id.as_str()) {
            return Ok(json!({ "adopted": false }));
        }
        let project = cx.project();
        let theirs = crate::answer::named(&row.behaviour) == NAME && row.project.is_some();
        match () {
            _ if !row.status.is_live() => return Err(refused("it is over")),
            _ if row.parent.is_some() => {
                return Err(refused("it was started by another, which looks after it"));
            }
            _ if row.id == me.id => return Err(refused("a conductor does not look after itself")),
            _ if theirs && project.is_some() => {
                return Err(refused("a conductor is looked after by the factory's"));
            }
            _ if !theirs && row.project.as_deref() != project => {
                return Err(refused("it is of another project, whose conductor looks after it"));
            }
            _ if looked_after(cx.engine(), &row).await => {
                return Err(refused("something live looks after it"));
            }
            _ => {}
        }
        let said = json!({ "process": row.id, "conductor": me.id, "project": row.project });
        let says = vec![runs::to_say(crate::events::ADOPTED, cx.source(), said)];
        let adopted = cx.engine().supervise(&row.id, &me.id, says).await.map_err(failed)?;
        Ok(json!({ "adopted": adopted }))
    }
}

/// How many conductors of `project` failed at `since` or after: the latest
/// thousand are read, far past any `again_most` that means anything.
async fn failed_lately(engine: &Engine, project: &str, since: i64) -> kernel::Result<usize> {
    let filter = ProcessFilter {
        project: Some(project.to_string()),
        roots_only: true,
        behaviour: Some(NAME.to_string()),
        limit: 1_000,
        ..ProcessFilter::default()
    };
    let all = engine.processes(filter).await?;
    Ok(all
        .iter()
        .filter(|one| {
            one.key == behaviours::conducts::KEY
                && one.status == runner::InstanceStatus::Failed
                && one.updated >= since
        })
        .count())
}

/// The conductor of `project`, applied as that conductor and looked after
/// by `by`: found where it is there. Refused for a project in the Trash or
/// gone, looked at before the apply and again after it: one made as its
/// project went is stopped, as whatever forgot it found nothing to stop.
pub async fn ensure(
    engine: &Engine,
    conducting: &Conducting,
    project: &str,
    by: &str,
) -> kernel::Result<runner::Applied> {
    conducting.projects.get(project).await?;
    let answer = &conducting.answer;
    let mut apply = runner::Apply::new(conducting.blueprint(), Principal::conductor(Some(project)));
    apply.key = Some(behaviours::conducts::KEY.to_string());
    apply.project = Some(project.to_string());
    // The daemon's own, applied by no person: under none of the project's
    // environments, which would refuse an apply that names none.
    apply.environment = Some(String::new());
    apply.params.insert("project".into(), json!(project));
    apply.supervisor = Some(by.to_string());
    let applied = engine.apply(apply).await?;
    answer.set(Some(project), &applied.instance);
    if applied.created && !conducting.there(project).await {
        engine.stop(&applied.instance).await?;
        answer.ended(&applied.instance);
        return Err(kernel::Error::conflict(format!(
            "`{project}` was given no conductor: it went to the Trash or was deleted as it was asked"
        )));
    }
    Ok(applied)
}

/// Stops what the factory runs for `project`, which is gone or in the
/// Trash: its conductor, and then what keeps its runs, which looks after
/// nothing else. Whether there was either. Asked by the factory's
/// conductor for a project it finds gone (`conductor.stop`) and by what
/// forgets a project, as it forgets it, so that what is listed once the
/// forgetting is answered names neither (card 1378).
///
/// What keeps the runs is looked for once the conductor is stopped: one a
/// run of it under way applies after that is stopped by that apply
/// ([`crate::kept::keep`], which finds its conductor not there or its
/// project gone), and one applied before is found here.
pub async fn let_go(engine: &Engine, conducting: &Conducting, project: &str) -> kernel::Result<bool> {
    let mut stopped = false;
    let found = crate::answer::live_of(engine, Some(project)).await?;
    if let Some(one) = found.into_iter().find(|one| one.project.as_deref() == Some(project)) {
        engine.stop(&one.id).await?;
        conducting.answer.ended(&one.id);
        stopped = true;
    }
    if let Some(kept) = crate::kept::of(engine, Some(project)).await? {
        engine.stop(&kept.id).await?;
        stopped = true;
    }
    Ok(stopped)
}
