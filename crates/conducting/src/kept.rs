//! The process that keeps a project's runs (`std/runs-kept`): each
//! conductor starts one for its place (`runs.keep`), as itself and looked
//! after by it, at the time of day its project's setting says
//! (`settings::runs_kept`, the factory's where it says nothing); each night
//! it packs the runs that ended before the days kept whole, in the days of
//! its zone (`runs.pack`, which `runs::archive` does). Only that process
//! may ask it: what is packed is what every blueprint of the project was
//! handed, and a person's blueprint, an agent's or another process of the
//! conductor's is refused, as the conductor's own actions are.
//!
//! The night's counts are said (`runs.kept`); the first pack of a factory
//! is told once in its owner's inbox, with what it packed, that the file
//! does not shrink by itself, and how to keep every run whole.
//!
//! A change of the setting, or of the zone of the factory's owner, is
//! heard ([`follow`]) and the process applied again with what it says now.

use behaviour::ActionSpec;
use behaviour::ValueType as T;
use kernel::{BoxFut, Principal, Result};
use runner::{ActionCx, ActionError, ActionResult, Apply, Engine, Registry};
use serde_json::{Value, json};
use typed::runs_kept::Whole;

use crate::Conducting;
use crate::actions::failed;
use crate::answer::named;

/// The blueprint, and the key each conductor applies it under at the top of its place.
pub const NAME: &str = "std/runs-kept";
pub const KEY: &str = "runs-kept";
/// The time of day it packs at where nothing is said, in the owner's zone (UTC where they keep none).
pub const AT: &str = "03:00";
/// For how many minutes a night it packs at most, where nothing is said.
pub const WITHIN: u32 = 60;
/// Said with a night's counts.
pub const KEPT: &str = "runs.kept";
/// Kept once the first pack of the factory has been told.
const FIRST: &str = "runs.first-pack";

pub fn register(registry: &mut Registry, conducting: &Conducting) {
    let it = conducting.clone();
    registry.add_fn(
        ActionSpec::new(
            "runs.keep",
            "Have the conductor asking keep the runs of its place: `std/runs-kept` applied as it and looked after by \
             it, at the time of day the project's setting says. Found, or applied again with what is said now, \
             where it is there.",
        )
        .output("instance", "the process that keeps them")
        .output("created", "whether it was made now")
        .idempotent(),
        move |cx, _| -> BoxFut<'static, ActionResult> {
            let it = it.clone();
            Box::pin(async move {
                let me = it.installed(&cx).await?;
                let applied = keep(cx.engine(), &it, cx.project(), &me.id).await.map_err(failed)?;
                Ok(json!({ "instance": applied.instance, "created": applied.created }))
            })
        },
    );

    let it = conducting.clone();
    registry.add_fn(
        ActionSpec::new(
            "runs.pack",
            "Pack the runs of the asking process's place that ended before the days kept whole into its archive: \
             their steps and their event's data, read back from there as they were. Each row stays. Only the \
             `std/runs-kept` its conductor started asks it.",
        )
        .required("at", T::String, "the time of day it is asked at, with its zone, whose days are counted")
        .arg("within", T::Number, "for at most so many minutes: what is left is packed the next night; 60 unless said")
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
                it.keeper(&cx).await?;
                let at = args.get("at").and_then(Value::as_str).unwrap_or_default();
                let days = behaviour::at::read(at).map_err(ActionError::new)?.days();
                let minutes = args.get("within").and_then(Value::as_u64).unwrap_or(u64::from(WITHIN));
                let packed = it.pack(&cx, &days, minutes).await.map_err(failed)?;
                Ok(packed)
            })
        },
    );
}

/// The process that keeps the runs of `project` (nobody's with none),
/// applied as its conductor and looked after by `by`: found where it is
/// there with what is said now, applied again where that changed. One
/// made for a conductor that was stopped meanwhile (its project put in the
/// Trash or deleted as the run asking was under way, an action being done
/// to its end) is stopped again and refused: what stopped the conductor
/// stopped what keeps its runs before this one was there, and nothing
/// else would. So is one for a project that is in the Trash or gone, or
/// that went as it was made (card 1378): looked at before the apply and
/// again after it, so that whatever forgot the project either finds it
/// as it stops what was the project's, or it is stopped here.
pub async fn keep(
    engine: &Engine,
    conducting: &Conducting,
    project: Option<&str>,
    by: &str,
) -> Result<runner::Applied> {
    if let Some(project) = project
        && !conducting.there(project).await
    {
        return Err(by_nothing(Some(project), "it is in the Trash or gone"));
    }
    let said = match project {
        Some(project) => settings::runs_kept::setting(&conducting.studio, project).await?,
        None => typed::runs_kept::Said::default(),
    };
    let at = match said.at {
        Some(at) => at,
        None => conducting.usual_at().await,
    };
    let blueprint = match (conducting.kept_at.get(), project) {
        (Some(version), Some(_)) => format!("{NAME}@{version}"),
        _ => NAME.to_string(),
    };
    let mut apply = Apply::new(&blueprint, Principal::conductor(project));
    apply.key = Some(KEY.to_string());
    apply.project = project.map(str::to_string);
    // The daemon's own, applied by no person: under none of the project's environments.
    apply.environment = Some(String::new());
    apply.params.insert("project".into(), json!(project.unwrap_or_default()));
    apply.params.insert("at".into(), json!(at));
    apply.params.insert("within".into(), json!(said.within.unwrap_or(WITHIN)));
    apply.supervisor = Some(by.to_string());
    let applied = engine.apply(apply).await?;
    if applied.created {
        let why = match project {
            _ if !engine.is_there(by).await => Some(format!("its conductor `{by}` was stopped as it asked")),
            Some(project) if !conducting.there(project).await => {
                Some("it went to the Trash or was deleted as it was asked".to_string())
            }
            _ => None,
        };
        if let Some(why) = why {
            engine.stop(&applied.instance).await?;
            return Err(by_nothing(project, &why));
        }
    }
    Ok(applied)
}

/// That the runs of `project` (the factory's with none) are kept by nothing, and why.
fn by_nothing(project: Option<&str>, why: &str) -> kernel::Error {
    let place = match project {
        Some(project) => format!("`{project}`"),
        None => "the factory".to_string(),
    };
    kernel::Error::conflict(format!("the runs of {place} are kept by nothing: {why}"))
}

/// The live process that keeps the runs of `project` (nobody's with none), where there is one.
pub async fn of(engine: &Engine, project: Option<&str>) -> Result<Option<runner::ProcessInfo>> {
    let filter = runner::ProcessFilter {
        live_only: true,
        roots_only: true,
        behaviour: Some(NAME.to_string()),
        project: project.map(str::to_string),
        limit: 100,
        ..runner::ProcessFilter::default()
    };
    let all = engine.processes(filter).await?;
    Ok(all.into_iter().find(|one| one.key == KEY && one.project.as_deref() == project))
}

/// Every live process that keeps a place's runs, of every project and of nobody's.
pub async fn all(engine: &Engine) -> Result<Vec<runner::ProcessInfo>> {
    let filter = runner::ProcessFilter {
        live_only: true,
        roots_only: true,
        behaviour: Some(NAME.to_string()),
        limit: 100_000,
        ..runner::ProcessFilter::default()
    };
    let all = engine.processes(filter).await?;
    Ok(all.into_iter().filter(|one| one.key == KEY && one.parent.is_none()).collect())
}

impl Conducting {
    /// When a night's packing is where nothing is said: three in the
    /// morning in the zone the factory's owner keeps, in UTC where they
    /// keep none, or one no time of day is read in.
    async fn usual_at(&self) -> String {
        let zone = match self.identity.owner().await.ok().flatten() {
            Some(owner) => self.studio.clocked.zone_of(&owner).await,
            None => None,
        };
        zone.map(|zone| format!("{AT} {zone}"))
            .filter(|at| behaviour::at::read(at).is_ok())
            .unwrap_or_else(|| format!("{AT} UTC"))
    }

    /// Refuses all but the process that keeps the runs of its place, as its
    /// conductor started it: `std/runs-kept`, at the top under its key,
    /// running as the conductor and looked after by the installed one.
    pub(crate) async fn keeper(&self, cx: &ActionCx) -> std::result::Result<(), ActionError> {
        let project = cx.project();
        let refused = || {
            ActionError::new(format!(
                "only the process that keeps the runs of {}, the `{NAME}` its conductor started, packs them: `{}` \
                 is not it",
                match project {
                    Some(project) => format!("`{project}`"),
                    None => "the factory".to_string(),
                },
                cx.process(),
            ))
        };
        if cx.principal().id != Principal::conductor(project).id || named(cx.behaviour()) != NAME {
            return Err(refused());
        }
        let row = cx.engine().process(cx.process()).await.map_err(|_| refused())?;
        let conductor = self.answer.installed(cx.engine(), project).await.map_err(failed)?;
        match conductor {
            Some(conductor)
                if row.key == KEY
                    && row.parent.is_none()
                    && row.project.as_deref() == project
                    && row.supervisor.as_deref() == Some(conductor.id.as_str()) =>
            {
                Ok(())
            }
            _ => Err(refused()),
        }
    }

    /// A night's packing of the place `cx` asks for, in `days`, for at most
    /// `minutes`: said, and the factory's first told to its owner once.
    async fn pack(&self, cx: &ActionCx, days: &runs::archive::Days, minutes: u64) -> Result<Value> {
        let project = cx.project();
        let factory = cx.engine().journal().clone();
        let whole = match project {
            Some(project) => settings::runs_kept::setting(&self.studio, project).await?.whole,
            None => Whole::Factory,
        };
        let days_whole = match whole {
            Whole::Days(days) => Some(days),
            Whole::Always => None,
            Whole::Factory => factory.logs_kept().await.runs_whole(),
        };
        let place = runs::archive::folder_of(project.unwrap_or_default()).to_string();
        let Some(days_whole) = days_whole else {
            return Ok(json!({ "project": place, "runs": 0, "stopped": "its runs are kept whole always" }));
        };
        let now = factory.now_ms();
        let cut =
            days.cut(now, days_whole).ok_or_else(|| kernel::Error::internal("no day of the calendar"))?;
        let until = std::time::Instant::now() + std::time::Duration::from_secs(minutes.saturating_mul(60));
        let journal = factory.of(project);
        let archive = runs::archive::Archive::of(&factory);
        let packed = archive.pack(&journal, (project.unwrap_or_default(), days), cut, Some(until)).await?;
        let mut said = json!(packed);
        said["project"] = json!(place);
        said["days"] = json!(days_whole);
        said["cut"] = json!(cut);
        journal.emit(KEPT, cx.source(), said.clone()).await?;
        if packed.runs > 0 {
            self.first_told(&factory, &place, &packed).await?;
        }
        Ok(said)
    }

    /// Tells the factory's owner, once ever, that its runs were first packed.
    async fn first_told(
        &self,
        factory: &journal::Journal,
        place: &str,
        packed: &runs::archive::Packed,
    ) -> Result<()> {
        if factory.kv_get(crate::take_up::KEPT, FIRST).await?.is_some() {
            return Ok(());
        }
        let Some(owner) = self.identity.owner().await? else { return Ok(()) };
        let cli = brand::CLI;
        let says = format!(
            "The runs of {place} that ended before the days it keeps them whole were packed into its archive, the \
             first this factory has packed: {} runs and {} steps, {} of lines into {} of parts. Each opens as before, \
             its row where it was. The factory's files do not shrink by themselves: `{cli} repack`, on a stopped \
             factory, gives the room back to the disk. To keep every run whole, say `{cli} logs --runs-whole \
             always`, or `always = true` in a project's runs settings (`{cli} settings show <project> runs`).",
            packed.runs,
            packed.steps,
            size(packed.before),
            size(packed.after),
        );
        let telling = talk::telling::Telling {
            to: vec![owner],
            says,
            why: "packed".into(),
            about: KEY.into(),
            place: String::new(),
            said_by: "once runs-kept first pack".into(),
            parts: Vec::new(),
            agent: String::new(),
            notice: None,
            kind: "runs.packed".into(),
        };
        self.channels.tell(&Principal::system(), telling).await?;
        factory.kv_set(crate::take_up::KEPT, FIRST, &json!({ "place": place, "runs": packed.runs })).await
    }
}

/// Applies again the process that keeps the runs of a project whose
/// setting changed, and of every place where the owner's zone did, for as
/// long as the daemon runs, from `after`. One that cannot be applied is
/// applied at the next start, by its conductor.
pub async fn follow(
    conducting: Conducting,
    engine: Engine,
    journal: journal::Journal,
    after: journal::Places,
) {
    let mut follow = journal.follow_every(after, "record.created,record.updated,clock.kept");
    while let Ok(event) = follow.next().await {
        let places: Vec<Option<String>> = match event.topic.as_str() {
            "clock.kept" => {
                let owner = conducting.identity.owner().await.ok().flatten();
                if owner.is_none() || event.source.actor != owner {
                    continue;
                }
                let live = crate::answer::live(&engine).await.unwrap_or_default();
                live.into_iter().map(|one| one.project).collect()
            }
            _ if event.data["collection"] == typed::runs_kept::TABLE => {
                vec![event.data["project"].as_str().map(str::to_string)]
            }
            _ => continue,
        };
        for place in places {
            if let Ok(Some(conductor)) = conducting.answer.installed(&engine, place.as_deref()).await {
                let _ = keep(&engine, &conducting, place.as_deref(), &conductor.id).await;
            }
        }
    }
}

/// A number of bytes as a person reads it: `3.4 MB`.
pub(crate) fn size(bytes: u64) -> String {
    match bytes {
        0..1_000 => format!("{bytes} bytes"),
        1_000..1_000_000 => format!("{:.1} kB", bytes as f64 / 1e3),
        1_000_000..1_000_000_000 => format!("{:.1} MB", bytes as f64 / 1e6),
        _ => format!("{:.1} GB", bytes as f64 / 1e9),
    }
}
