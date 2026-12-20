//! A night's deleting of a place's packed runs (`runs.delete`), asked by
//! the process that keeps its runs (`std/runs-kept` 2) after its packing,
//! and only by it.
//!
//! Runs that ended more than `deleted_days` ago (a year unless said, the
//! project's own where it is longer or its owner said it) are deleted
//! through the Trash (`runs::archive::deleted`), but those something live
//! still needs, the runs of an instance a comparison under way counts
//! among them. Never at the daemon's start: only in this nightly step.
//! And never before the day the factory first said it would: the first
//! night that finds runs due says, in the owner's inbox, from which day
//! (fourteen days on) how many runs of which projects go, and how to keep
//! them; nothing goes before then. Each night that deletes tells the owner
//! once, with the counts.

use behaviour::ActionSpec;
use behaviour::ValueType as T;
use kernel::{BoxFut, Principal, Result};
use runner::{ActionCx, ActionError, ActionResult, Registry};
use runs::archive::deleted::{self, WAIT_DAYS};
use serde_json::{Value, json};
use typed::runs_kept::Deleted;

use crate::Conducting;
use crate::actions::failed;
use crate::kept::{KEY, WITHIN, size};

/// Kept once a night's deleting of a place was told to the owner.
const TOLD: &str = "runs.deleted.told";
const DAY_MS: i64 = 86_400_000;

pub fn register(registry: &mut Registry, conducting: &Conducting) {
    let it = conducting.clone();
    registry.add_fn(
        ActionSpec::new(
            "runs.delete",
            "Delete, through the Trash, the packed runs of the asking process's place that ended before the days it \
             keeps them, but those something live still needs: never before the day the factory said it would \
             first. Only the `std/runs-kept` its conductor started asks it.",
        )
        .required("at", T::String, "the time of day it is asked at, with its zone, whose days are counted")
        .arg("within", T::Number, "for at most so many minutes: what is left is deleted the next night; 60 unless said")
        .output("batches", "the batches deleted")
        .output("runs", "the runs deleted")
        .output("parts", "the parts written again or removed")
        .output("held", "runs due that something live still needs, left")
        .output("deleting_from", "the day the factory deletes runs from, where it said one")
        .output("stopped", "why it stopped before deleting everything due, where it did")
        .idempotent(),
        move |cx, args| -> BoxFut<'static, ActionResult> {
            let it = it.clone();
            Box::pin(async move {
                it.keeper(&cx).await?;
                let at = args.get("at").and_then(Value::as_str).unwrap_or_default();
                let days = behaviour::at::read(at).map_err(ActionError::new)?.days();
                let minutes = args.get("within").and_then(Value::as_u64).unwrap_or(u64::from(WITHIN));
                it.delete(&cx, &days, minutes).await.map_err(failed)
            })
        },
    );
}

/// Sends to the Trash the rows of the asking project's tables past their contract's `[keep]` (`settings::expiring`,
/// card 951 O4), and deletes its captured exports past their days (card 1120, O6): asked by its night after deleting,
/// and only by it, as `runs.delete` is.
pub fn register_expire(registry: &mut Registry, conducting: &Conducting) {
    let it = conducting.clone();
    registry.add_fn(
        ActionSpec::new(
            "fill.expire",
            "Send to the Trash the rows of each table the asking project's pipelines fill that have not been written \
             for the days its contract keeps them (`[keep]`), a window at a time, each one write and one entry: a \
             table people write by hand is passed over and said, and a row mended by hand stays. First, it deletes \
             the project's captured exports past the days its telemetry keeps them, a day's file at a time. Only \
             the `std/runs-kept` its conductor started asks it.",
        )
        .arg("within", T::Number, "for at most so many minutes: what is left goes the next night; 60 unless said")
        .output("rows", "how many rows went to the Trash")
        .output("windows", "in how many windows, each an entry of the Trash")
        .output("tables", "each table trimmed: its name, its pipeline, the rows and windows, or why it was passed over")
        .output("stopped", "why it stopped before every row past its keep went, where it did")
        .output("captured", "the project's captured exports deleted past their days: `files` and `bytes`")
        .idempotent(),
        move |cx, args| -> BoxFut<'static, ActionResult> {
            let it = it.clone();
            Box::pin(async move {
                it.keeper(&cx).await?;
                let captured = trim_captured(&cx).await.map_err(failed)?;
                let mut said = settings::expiring::expire(&it.studio, &cx, &args).await?;
                said["captured"] = captured;
                Ok(said)
            })
        },
    );
}

/// Deletes the asking project's captured exports past the days its telemetry keeps them (`received::archived`), its
/// capture on or off: what was captured while it was on still goes by its days.
async fn trim_captured(cx: &ActionCx) -> Result<Value> {
    let journal = cx.engine().journal().clone();
    let (Some(project), Some(data)) = (cx.project().map(str::to_string), journal.data_folder()) else {
        return Ok(json!({ "files": 0, "bytes": 0 }));
    };
    let kept = journal.records_of(Some(&project)).kv_get(received::setting::KEPT_AS, &project).await?;
    let days = received::setting::Setting::read(&kept.unwrap_or(Value::Null)).capture.days;
    let now = journal.now_ms();
    let captures = received::archived::Captures::under(&data);
    let owner = project.clone();
    let trimmed = tokio::task::spawn_blocking(move || captures.trim(&owner, days, now))
        .await
        .map_err(|err| kernel::Error::internal(err.to_string()))??;
    let said = json!({ "project": project, "files": trimmed.files, "bytes": trimmed.bytes, "days": days });
    if trimmed.files > 0 {
        // A deleted file is said once it is gone: it is no row, so there is no write to say it in.
        let source = cx.source().taking(Some("records:read"));
        journal.emit(crate::events::CAPTURED_TRIMMED, source, said.clone()).await?;
    }
    Ok(said)
}

impl Conducting {
    /// After how many days the place's packed runs are deleted: none for never.
    async fn deleted_days(&self, factory: &journal::Journal, project: Option<&str>) -> Result<Option<u32>> {
        let kept = factory.logs_kept().await.runs_deleted();
        let said = match project {
            Some(project) => settings::runs_kept::setting(&self.studio, project).await?.deleted,
            None => Deleted::Factory,
        };
        let owner = self.identity.owner().await?;
        Ok(said.days(kept, owner.as_deref()))
    }

    /// A night's deleting of the place `cx` asks for, in `days`, for at most `minutes`.
    async fn delete(&self, cx: &ActionCx, days: &runs::archive::Days, minutes: u64) -> Result<Value> {
        let project = cx.project();
        let factory = cx.engine().journal().clone();
        let place = runs::archive::folder_of(project.unwrap_or_default()).to_string();
        let Some(kept) = self.deleted_days(&factory, project).await? else {
            return Ok(json!({ "project": place, "runs": 0, "stopped": "its runs are never deleted" }));
        };
        let now = factory.now_ms();
        let cut = days.cut(now, kept).ok_or_else(|| kernel::Error::internal("no day of the calendar"))?;
        let journal = factory.of(project);
        let from = match deleted::deleting_from(&factory).await? {
            Some(from) => from,
            None => {
                let due = deleted::due(&journal, cut).await?;
                let said = project.unwrap_or_default();
                if !due.iter().any(|(one, runs, _)| one == said && *runs > 0) {
                    return Ok(json!({ "project": place, "runs": 0, "days": kept }));
                }
                let from = now + WAIT_DAYS * DAY_MS;
                if deleted::begin_deleting(&factory, from).await? {
                    self.deleting_told(&factory, from, kept, cut).await?;
                }
                deleted::deleting_from(&factory).await?.unwrap_or(from)
            }
        };
        if now < from {
            return Ok(json!({ "project": place, "runs": 0, "days": kept, "deleting_from": from }));
        }
        let night = days.day(now).map(|(day, ..)| day).unwrap_or_else(|| kernel::flags::day_of(now));
        let until = std::time::Instant::now() + std::time::Duration::from_secs(minutes.saturating_mul(60));
        let archive = runs::archive::Archive::of(&factory);
        let logs = cx.engine().logs().clone();
        // What a comparison under way counts is held: it counts its runs as they are (`runs.delete` knows none).
        let held = comparisons::Comparisons::under_way(cx.engine(), project).await;
        let deleted = archive
            .delete((&journal, &logs), (project.unwrap_or_default(), &night), (cut, &held), Some(until))
            .await?;
        let mut said = json!(deleted);
        said["project"] = json!(place);
        said["days"] = json!(kept);
        said["cut"] = json!(cut);
        said["deleting_from"] = json!(from);
        if deleted.runs > 0 {
            self.night_told(&factory, &place, &night, &deleted).await?;
        }
        Ok(said)
    }

    /// Tells the owner, once ever, from which day runs are deleted, and how many that is now.
    async fn deleting_told(&self, factory: &journal::Journal, from: i64, kept: u32, cut: i64) -> Result<()> {
        let Some(owner) = self.identity.owner().await? else { return Ok(()) };
        let (mut runs, mut bytes, mut places) = (0, 0, Vec::new());
        for journal in factory.every() {
            for (project, count, held) in deleted::due(&journal, cut).await? {
                runs += count;
                bytes += held;
                places.push(runs::archive::folder_of(&project).to_string());
            }
        }
        places.sort();
        places.dedup();
        let cli = brand::CLI;
        let says = format!(
            "From {}, runs that ended more than {kept} days ago are deleted each night, through the Trash, where only \
             you see them and can give them back until it is emptied. Today that is {runs} runs, about {} packed, of \
             {}. Nothing is deleted before then, and nothing a process still needs is ever deleted. To keep them \
             all, say `{cli} logs --runs-deleted never`, or a longer span; a project may say its own in its runs \
             settings (`{cli} settings show <project> runs`).",
            kernel::flags::day_of(from),
            size(bytes),
            if places.is_empty() { "no project".to_string() } else { places.join(", ") },
        );
        self.tell_owner(owner, says, ("runs.deleting", "deleting", "once runs-kept deleting from".into()))
            .await
    }

    /// Tells the owner, once a night for each place, what was deleted.
    async fn night_told(
        &self,
        factory: &journal::Journal,
        place: &str,
        night: &str,
        deleted: &runs::archive::deleted::Deleted,
    ) -> Result<()> {
        let key = format!("{place}/{night}");
        if factory.kv_get(TOLD, &key).await?.is_some() {
            return Ok(());
        }
        let Some(owner) = self.identity.owner().await? else { return Ok(()) };
        let says = format!(
            "{} runs of {place} that ended before the days it keeps them were deleted tonight, into the Trash, where \
             you can give them back ({} kept in its archive); {} that a process still needs were left.",
            deleted.runs,
            size(deleted.bytes),
            deleted.held,
        );
        self.tell_owner(owner, says, ("runs.deleted", "deleted", format!("runs-kept deleted {key}"))).await?;
        factory.kv_set(TOLD, &key, &json!({ "runs": deleted.runs })).await
    }

    /// Tells the owner a line of `kind`, the kind of notice that says whether it is told, and whom in their place.
    async fn tell_owner(
        &self,
        owner: String,
        says: String,
        (kind, why, said_by): (&str, &str, String),
    ) -> Result<()> {
        let telling = talk::telling::Telling {
            to: vec![owner],
            says,
            why: why.into(),
            about: KEY.into(),
            place: String::new(),
            said_by,
            parts: Vec::new(),
            agent: String::new(),
            notice: None,
            kind: kind.into(),
        };
        self.channels.tell(&Principal::system(), telling).await?;
        Ok(())
    }
}
