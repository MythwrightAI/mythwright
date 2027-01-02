//! A file kept in sync by itself (card 822, the pipelines' card 4): a
//! round begun so long after the last one its timer began (`every 1h`),
//! at a time of day (`at 02:00 Europe/Zagreb`), or as the file changes
//! (`watch`). `std/synced`, one a pipeline that syncs by itself and kept
//! going by `std/fills`, waits on its timer (`std/later`) or the time of
//! day (`std/pipeline-at`), or has the file followed (`source.follow`),
//! and asks for each round here (`sync.begin`).
//!
//! A round is begun as Sync now begins one ([`Connects::begin`]): never
//! two at once. It is begun as whoever last set the pipeline (its row's
//! last writer, who chose that it syncs by itself), who is asked where it
//! waits for somebody, as whoever presses Sync now is. A round due while
//! one is under way is not begun, the round under way reading the file as
//! it is; a file that changes while one is under way has one more begun
//! after it, however often it changed, and none for a change a round
//! begun since has read. What connects the file is under way as a round is
//! (card 1282): its pipeline's row, which has the rounds asked for, is
//! there before it has ended, and only then is the file known as read.
//!
//! The file is followed as the system says it changes (`hosting::Watch`,
//! looking slowly where it says nothing), and a round begins once it has
//! been quiet for [`SETTLE`] on the conductor's clock, so a file written
//! in bursts is read once, whole. What is followed is kept in memory: the
//! follower is asked again as the daemon starts, and a file that changed
//! while it was stopped (its fingerprint other than the last round read)
//! has one round then. A time that came while it was stopped is a round
//! as it starts, once, which says so.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use behaviour::ActionSpec;
use behaviour::ValueType as T;
use journal::Journal;
use kernel::{BoxFut, Fields, Principal, PrincipalKind, Source};
use runner::{ActionCx, ActionError, ActionResult, Registry};
use serde_json::{Value, json};
use studio::{Record, Studio};
use typed::contract::{self, CONTRACT, Contract, ON};

use crate::actions::{project_of, text};
use crate::door::Connects;
use crate::events::{CHANGED, CHANGING};
use crate::synced::{Began, TAKES};

/// The blueprint that syncs a file by itself, one a pipeline.
pub const BLUEPRINT: &str = "std/synced";
/// How long a file followed is quiet after it changes before a round reads it.
pub const SETTLE: Duration = Duration::from_secs(2);

/// What follows each file kept in sync as it changes, by its pipeline's
/// row: the file, and what stops the following. Kept for as long as the
/// daemon runs; asked for again as it starts.
#[derive(Default)]
pub struct Followed {
    held: Mutex<HashMap<String, (PathBuf, Arc<tokio::sync::Notify>)>>,
}

impl Followed {
    /// Whether `row` is followed at `path` already; else what stops the
    /// one that is to be begun, any following of another file stopped.
    fn begin(&self, row: &str, path: &Path) -> Option<Arc<tokio::sync::Notify>> {
        let mut held = self.held.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if held.get(row).is_some_and(|(was, stop)| was == path && Arc::strong_count(stop) > 1) {
            return None;
        }
        let stop = Arc::new(tokio::sync::Notify::new());
        if let Some((_, was)) = held.insert(row.to_string(), (path.to_path_buf(), stop.clone())) {
            was.notify_one();
        }
        Some(stop)
    }

    /// Stops following `row`'s file; whether it was followed.
    fn end(&self, row: &str) -> bool {
        let held = self.held.lock().unwrap_or_else(std::sync::PoisonError::into_inner).remove(row);
        held.map(|(_, stop)| stop.notify_one()).is_some()
    }
}

/// What a file holds, in short: its fingerprint, or none where it is not
/// there. Its size and when it was written were not enough: a second
/// write of the same size within one tick of the system's coarse clock
/// keeps the time the first gave it, and was taken for no change.
async fn looks(path: &Path) -> Option<String> {
    tokio::fs::read(path).await.ok().map(|bytes| crate::read::fingerprint(&bytes))
}

/// Follows the file at `path` (`said`, as the contract names it) for the
/// pipeline of `row` until `stop`: each change, once the file has been
/// quiet for [`SETTLE`], said (`project.connect.changed`) where it holds
/// other than it did; each wait for quiet said as it begins, in passing.
async fn follow(
    (watch, journal): (hosting::Watch, Journal),
    (project, row, said): (String, String, String),
    path: PathBuf,
    stop: Arc<tokio::sync::Notify>,
) {
    let clock = journal.clock().clone();
    let mut changes = watch.files(&[&path]).or_looking_slowly();
    let mut was = looks(&path).await;
    let about = json!({ "project": project, "pipeline": row, "path": said });
    loop {
        tokio::select! {
            () = changes.next() => {}
            () = stop.notified() => return,
        }
        // Quiet for so long, from the last change: a file written in bursts is read once it settles.
        'settling: loop {
            // The wait is begun before it is said, so that a clock moved by whoever heard it wakes it.
            let until = clock.now_ms() + SETTLE.as_millis() as i64;
            let quiet = clock.sleep_until(until);
            let mut settling = about.clone();
            settling["until"] = json!(until);
            journal.emit_ephemeral(CHANGING, Source::actor("system"), settling);
            tokio::select! {
                () = quiet => break 'settling,
                () = changes.next() => {}
                () = stop.notified() => return,
            }
        }
        let now = looks(&path).await;
        if now == was {
            continue;
        }
        was = now;
        let _ = journal.emit(CHANGED, Source::actor("system"), about.clone()).await;
    }
}

/// The pipeline of row `id` of `project`, kept in sync with a file, and
/// its contract, as the daemon reads them.
async fn pipeline(studio: &Studio, project: &str, id: &str) -> Result<(Record, Contract), ActionError> {
    let gone = || ActionError::new(format!("the pipeline `{id}` is gone, and nothing is synced"));
    let (table, row) = studio.collections.record(id).await.map_err(|_| gone())?;
    if table.name != contract::TABLE || table.project != project {
        return Err(gone());
    }
    let said = row.data.get(CONTRACT).and_then(Value::as_str).unwrap_or_default();
    let contract = contract::read(said).map_err(|wrong| {
        ActionError::new(format!("the contract of `{id}` is refused: {}", wrong.join("; ")))
    })?;
    if contract.source.kind != "file" {
        return Err(ActionError::new(format!("{} fills its table from no file", contract.name)));
    }
    Ok((row, contract))
}

/// Who a round of the pipeline `row` is begun as: whoever last set it,
/// as they hold now, who must be a person who may sync it.
async fn asker(
    studio: &Studio,
    project: &str,
    row: &Record,
    contract: &Contract,
) -> Result<Principal, String> {
    let actor =
        row.edited_by.clone().filter(|actor| !actor.is_empty()).unwrap_or_else(|| row.created_by.clone());
    let name = &contract.name;
    let refused = |why: String| {
        format!(
            "a round of {name} is begun as whoever last set it, {actor}, who {why}: set it again as one who may \
             (Pause and Resume it, or Edit it)"
        )
    };
    let holder = studio.identity.holder(&actor).await.map_err(|error| refused(error.message))?;
    let Some(by) = holder.filter(|by| by.kind == PrincipalKind::User) else {
        return Err(refused("is no person here now".into()));
    };
    if let Some(lacks) = TAKES.iter().find(|scope| !by.can(scope)) {
        return Err(refused(format!("does not hold `{lacks}`")));
    }
    if studio.projects.may_read_path(project, &contract.source.path, &by).await.is_err() {
        return Err(refused(format!("may not read {}", contract.source.path)));
    }
    Ok(by)
}

/// A moment handed in ms, whole or as a blueprint written in JavaScript hands a number on.
fn moment(args: &Fields, key: &str) -> Option<i64> {
    let said = args.get(key)?;
    said.as_i64().or_else(|| said.as_f64().map(|ms| ms as i64))
}

/// When a round begun `why` was due: the time of day that came (`at`, as
/// it is handed), or so long after its timer began (`every`, the timer
/// named `later`).
async fn due(cx: &ActionCx, args: &Fields) -> Option<i64> {
    match text(args, "why").as_str() {
        "at" => moment(args, "due"),
        "every" => {
            let later = cx.engine().process(&text(args, "later")).await.ok()?;
            let after = later.params.get("after").and_then(Value::as_str)?;
            Some(later.created + kernel::duration::parse(after).ok()? as i64)
        }
        _ => None,
    }
}

/// Waits until `instance` has ended, however it ends.
async fn ended(cx: &ActionCx, process: &str) -> Result<(), ActionError> {
    let journal = cx.engine().journal();
    // Followed before it is looked at, so that an end between the two is heard.
    let mut follow = journal.follow_every(journal.now(), "instance.finished");
    if !cx.engine().process(process).await?.status.is_live() {
        return Ok(());
    }
    loop {
        let event = follow.next().await?;
        if event.source.instance.as_deref() == Some(process) {
            return Ok(());
        }
    }
}

/// `sync.begin`: a round of a file kept in sync by itself, begun as whoever
/// last set it; said to be late where it was due before the daemon `began`
/// (by its clock), as it was stopped (or in the moment it went).
async fn begin((studio, began): (&Studio, i64), cx: &ActionCx, args: &Fields) -> ActionResult {
    let project = project_of(cx, args)?;
    let id = text(args, "pipeline");
    let why = text(args, "why");
    let (row, contract) = pipeline(studio, &project, &id).await?;
    let name = contract.name.clone();
    let not = |says: String| Ok(json!({ "begun": false, "says": says }));
    let when = typed::when::of_file(&contract.sync.when).map_err(ActionError::new)?;
    if !when.by_itself() {
        return not(format!("{name} is synced {} now, and not by itself", when.said()));
    }
    if row.data.get(ON).and_then(Value::as_bool) == Some(false) {
        return not(format!("{name} is paused"));
    }
    let door = Connects::new(studio, cx.engine());
    // Done again after a stop: a round begun since this step's run began is the one it began.
    if cx.again() {
        let run = cx.engine().run(cx.run()).await.map(|run| run.started).unwrap_or(i64::MAX);
        if let Some(own) = door.rounds(&project, &id).await?.iter().find(|one| one.created >= run) {
            return Ok(json!({ "begun": true, "instance": own.id, "late": own.params.get("late") }));
        }
    }
    // A change a round has read since (begun once it was said, the file then quiet): that round wrote what it came to.
    let since = moment(args, "since").unwrap_or(0);
    if since > 0 && door.rounds(&project, &id).await?.iter().any(|one| one.created >= since) {
        return not("a round begun after the file changed read it as it is".into());
    }
    let path = contract.source.path.clone();
    // As the file is first followed, as at a start: begun only where it is other than the last round read, but
    // nothing was missed while the factory was stopped.
    let first = args.get("first").and_then(Value::as_bool).unwrap_or(false);
    let checked = first || args.get("check").and_then(Value::as_bool).unwrap_or(false);
    let same = || async {
        let now =
            studio.projects.read_bytes(&project, &path).await.map(|bytes| crate::read::fingerprint(&bytes));
        let left = crate::sync::fingerprint_left(cx.engine(), &project, &id, &path).await?;
        Ok::<bool, ActionError>(now.ok().is_some_and(|now| left == Some(json!(now))))
    };
    let as_it_was = || not(format!("{path} is as it was when it was last synced"));
    if checked && same().await? {
        return as_it_was();
    }
    let mut waited = false;
    if checked {
        // What was read last is asked again after the look for what is under way: what connects the file, or a round,
        // that ended since it was first asked is under way no more, and a round would be begun for nothing.
        if let (Some((busy, _)), _) = door.under_way(&project, &id, &path).await? {
            ended(cx, &busy).await?;
            waited = true;
        }
        if same().await? {
            return as_it_was();
        }
    }
    let late = match due(cx, args).await {
        Some(due) if due < began => {
            "It was due while the factory was stopped, and began as it started again.".to_string()
        }
        _ if checked && !first => {
            format!("{path} changed while the factory was stopped: this round began as it started again.")
        }
        _ => String::new(),
    };
    let by = asker(studio, &project, &row, &contract).await.map_err(ActionError::new)?;
    loop {
        match door.begin(&project, &row, &contract, &by, (&why, &late)).await? {
            Began::Round(round) => {
                return Ok(json!({ "begun": true, "instance": round["instance"], "late": late }));
            }
            // The file changed while a round read it: one more, once it is over, which reads it as it is then.
            Began::Busy(busy, _) if why == "watch" && !waited => {
                ended(cx, &busy).await?;
                waited = true;
                if checked && same().await? {
                    return not(format!("{path} is as the round before read it"));
                }
            }
            Began::Busy(..) if waited => return not("a round begun meanwhile reads the file as it is".into()),
            Began::Busy(_, key) => {
                return not(format!("{key} of {name} was under way, and reads the file as it is"));
            }
        }
    }
}

/// `source.follow`: the file of a pipeline that syncs as it changes followed, until the daemon stops.
async fn followed(
    (studio, watch, held): (&Studio, &hosting::Watch, &Arc<Followed>),
    cx: &ActionCx,
    args: &Fields,
) -> ActionResult {
    let project = project_of(cx, args)?;
    let id = text(args, "pipeline");
    let (_, contract) = pipeline(studio, &project, &id).await?;
    let said = contract.source.path.clone();
    studio.projects.may_read_path(&project, &said, cx.principal()).await?;
    let dir = studio
        .projects
        .dir_of(&project)
        .ok_or_else(|| ActionError::new(format!("there is no project `{project}`")))?;
    let path = dir.join(&said);
    if let Some(stop) = held.begin(&id, &path) {
        let given = (watch.clone(), cx.engine().journal().clone());
        cx.engine().spawn(follow(given, (project, id, said.clone()), path, stop));
    }
    Ok(json!({ "path": said, "told": watch.problem().is_none() }))
}

pub fn register(registry: &mut Registry, studio: &Studio, (watch, began): (&hosting::Watch, i64)) {
    let held = Arc::new(Followed::default());
    let spec = ActionSpec::new(
        "sync.begin",
        "Begin a round of a file kept in sync by itself (on a timer, at a time of day, or as it changes), as whoever last set its pipeline: none where it is paused or a round is under way (one more after it, for a change), or where a round begun since read the change.",
    )
    .idempotent()
    .required("pipeline", T::String, "the pipeline, by its row's id")
    .required("why", T::String, "what it is begun for: `every`, `at` or `watch`")
    .arg("due", T::Int, "for `at`: when the time came, in ms")
    .arg("later", T::String, "for `every`: the timer that ended, by its instance's id")
    .arg("since", T::Int, "for `watch`: when the file was said to have changed, in ms")
    .arg("check", T::Bool, "for `watch` as the daemon starts: begun only where the file is other than the last round read")
    .arg("first", T::Bool, "for `watch` as the file is first followed: begun only where it is other than the last round read, and not late")
    .arg("project", T::String, "which project (default: this instance's)")
    .capability("records:read")
    .output("begun", "whether a round was begun")
    .output("instance", "the round, where one was")
    .output("late", "where it was due while the factory was stopped, a sentence saying so")
    .output("says", "why none was, where none was");
    let given = studio.clone();
    registry.add_fn(spec, move |cx, args| -> BoxFut<'static, ActionResult> {
        let studio = given.clone();
        Box::pin(async move { begin((&studio, began), &cx, &args).await })
    });
    let spec = ActionSpec::new(
        "source.follow",
        "Follow the file of a pipeline kept in sync as it changes, until the daemon stops: each change, once the file is quiet, said (`project.connect.changed`). Asked again it changes nothing.",
    )
    .idempotent()
    .required("pipeline", T::String, "the pipeline, by its row's id")
    .arg("project", T::String, "which project (default: this instance's)")
    .capability("records:read")
    .output("path", "the file followed")
    .output("told", "whether the system says when it changes (else it is looked at once a second)");
    let (given, watched, kept) = (studio.clone(), watch.clone(), held.clone());
    registry.add_fn(spec, move |cx, args| -> BoxFut<'static, ActionResult> {
        let (studio, watch, held) = (given.clone(), watched.clone(), kept.clone());
        Box::pin(async move { followed((&studio, &watch, &held), &cx, &args).await })
    });
    let spec = ActionSpec::new(
        "source.unfollow",
        "Stop following the file of a pipeline kept in sync as it changes.",
    )
    .idempotent()
    .required("pipeline", T::String, "the pipeline, by its row's id")
    .output("followed", "whether it was followed");
    registry.add_fn(spec, move |_cx, args| -> BoxFut<'static, ActionResult> {
        let held = held.clone();
        Box::pin(async move { Ok(json!({ "followed": held.end(&text(&args, "pipeline")) })) })
    });
}
