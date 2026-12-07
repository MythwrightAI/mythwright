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
use runner::{ActionCx, ActionError, ActionResult, Engine, ProcessInfo, Registry};
use serde_json::{Value, json};

use crate::Conducting;
use crate::answer::live;

pub fn register(registry: &mut Registry, conducting: &Conducting) {
    let it = conducting.clone();
    registry.add_fn(
        ActionSpec::new(
            "process.owed",
            "What the conductor asking owes: the live processes at the top of its project that nothing live looks \
             after, and nothing where its project is gone or in the Trash; for the factory's, also each project's \
             conductor that nothing live looks after, every project, those with no conductor, and the conductors of \
             projects that are gone. Writes nothing.",
        )
        .output("adopt", "the processes to take up, by id")
        .output("projects", "every project, by id (the factory's only)")
        .output("unconducted", "the projects with no live conductor (the factory's only)")
        .output("gone", "the projects that are gone whose conductor is live (the factory's only)")
        .output("owed", "the failures to decide, each with its `instance`, `name`, whether it had `stood`, whether a `newer` one is under its key, and the `run` that failed")
        .output("greet", "what the factory's owes saying once ever in its own channel: `greeting` on a new factory, `note` on one from before, nothing once either is said (the factory's only)")
        .idempotent()
        .deciding(),
        move |cx, _| -> BoxFut<'static, ActionResult> {
            let it = it.clone();
            Box::pin(async move {
                let me = it.installed(&cx).await?;
                let owed = it.owed(&cx, &me).await.map_err(failed)?;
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
        .output("instance", "its conductor")
        .output("created", "whether it was made now")
        .idempotent(),
        move |cx, args| -> BoxFut<'static, ActionResult> {
            let it = it.clone();
            Box::pin(async move {
                let me = it.installed(&cx).await?;
                factorys(&cx, "conductor.ensure")?;
                let project = text(&args, "project");
                it.projects.get(&project).await.map_err(failed)?;
                let applied = ensure(cx.engine(), &it, &project, &me.id).await.map_err(failed)?;
                Ok(json!({ "instance": applied.instance, "created": applied.created }))
            })
        },
    );

    let it = conducting.clone();
    registry.add_fn(
        ActionSpec::new(
            "conductor.stop",
            "Stop the conductor of a project that is gone: the factory's conductor alone asks it.",
        )
        .required("project", T::String, "the project that is gone, by its id")
        .output("stopped", "whether there was one to stop")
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
                let found = live(cx.engine()).await.map_err(failed)?;
                let Some(one) = found.into_iter().find(|one| one.project.as_deref() == Some(project.as_str())) else {
                    return Ok(json!({ "stopped": false }));
                };
                cx.engine().stop(&one.id).await.map_err(failed)?;
                it.answer.ended(&one.id);
                Ok(json!({ "stopped": true }))
            })
        },
    );
}

/// Adds `runs.pack`: a project's runs that ended before the days it keeps
/// them whole, their steps and their event's data packed into its archive
/// (`runs::archive`). The owner's to ask for now; the nightly process
/// that asks it is a project's conductor's (`std/runs-kept`).
pub(crate) fn register_pack(registry: &mut Registry, conducting: &Conducting) {
    let it = conducting.clone();
    registry.add_fn(
        ActionSpec::new(
            "runs.pack",
            "Pack the runs of a project that ended before the days it keeps them whole into its archive: their \
             steps and their event's data, read back from there as they were. Each row stays.",
        )
        .required("project", T::String, "the project, by its id; `@` for the runs of no project")
        .arg("within", T::Number, "for at most so many seconds: what is left is packed by the next pass; 3600 unless said")
        // What any blueprint was handed is in what is packed: the owner's, until a project's conductor asks it.
        .capability("admin")
        .output("parts", "the parts written")
        .output("runs", "the runs packed")
        .output("steps", "their steps")
        .output("before", "the bytes of what was packed, as lines")
        .output("after", "the bytes of the parts")
        .output("swept", "files no row named, removed first")
        .output("stopped", "why it stopped before packing everything due, where it did")
        .idempotent(),
        move |cx, args| -> BoxFut<'static, ActionResult> {
            let it = it.clone();
            Box::pin(async move {
                let project = text(&args, "project");
                let said = if project == runs::archive::NOBODYS { "" } else { project.as_str() };
                if !said.is_empty() {
                    it.projects.get(said).await.map_err(failed)?;
                }
                let factory = cx.engine().journal().clone();
                let Some(days) = runs::archive::whole_days(&factory, said).await.map_err(failed)? else {
                    return Ok(json!({ "runs": 0, "stopped": "its runs are kept whole always" }));
                };
                let cut = runs::archive::cut(factory.now_ms(), days);
                let within = args.get("within").and_then(Value::as_u64).unwrap_or(3600);
                let until = std::time::Instant::now() + std::time::Duration::from_secs(within);
                let journal = factory.of(Some(said).filter(|said| !said.is_empty()));
                let archive = runs::archive::Archive::of(&factory);
                Ok(json!(archive.pack(&journal, said, cut, Some(until)).await.map_err(failed)?))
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
    async fn owed(&self, cx: &ActionCx, me: &ProcessInfo) -> kernel::Result<Value> {
        let project = cx.project();
        // A project gone, or in the Trash, has its conductor stopped by the factory's, which may come after it
        // hears what failed there (the daemon stopped between the two, train 91): until then it owes nothing,
        // and what failed there is left as it was, its own, to be decided once the project is given back.
        if let Some(project) = project
            && !self.projects.list().await?.iter().any(|one| one.id == project)
        {
            return Ok(json!({ "adopt": [], "owed": [] }));
        }
        let mut adopt: Vec<String> = Vec::new();
        for one in cx.engine().to_adopt(project).await? {
            if one.id != me.id && crate::answer::named(&one.behaviour) != NAME {
                adopt.push(one.id);
            }
        }
        let owed = self.failures(cx.engine(), project, me).await?;
        if project.is_some() {
            return Ok(json!({ "adopt": adopt, "owed": owed }));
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
        let gone: Vec<&String> = conducted.iter().filter(|one| !projects.contains(one)).collect();
        let greet = self.greet_owed().await?;
        Ok(json!({
            "adopt": adopt, "owed": owed, "projects": projects, "unconducted": unconducted, "gone": gone,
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

/// The conductor of `project`, applied as that conductor and looked after
/// by `by`: found where it is there.
pub async fn ensure(
    engine: &Engine,
    conducting: &Conducting,
    project: &str,
    by: &str,
) -> kernel::Result<runner::Applied> {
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
    Ok(applied)
}
