//! The installed answer (`runner::Supervisors`): who looks after what
//! is applied at the top of a project, or of nobody's, which is the live
//! `std/conductor` under the key `conductor` there, and what is kept for
//! the conductors alone.
//!
//! The runner asks it as it writes a row, which cannot wait on a read, so
//! it answers from what it keeps by place: filled from the rows as it is
//! installed, written as a conductor is applied here, and kept by what is
//! said as one starts and ends ([`follow`]). Where it names one that has
//! ended since, nothing is lost: a supervisor that is not live is nobody,
//! and the next conductor's sweep takes the row up. Whether a step is an
//! installed conductor's is never answered from here but from the rows
//! ([`Answer::installed`]).

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use behaviours::conducts::{KEY, NAME};
use kernel::{Principal, PrincipalKind, Result};
use runner::{Engine, ProcessFilter, ProcessInfo};

/// The place of a project, or of nobody's, as it is kept here.
type Place = Option<String>;

/// What answers, and what it keeps: each place's conductor, by its id.
#[derive(Default)]
pub struct Answer {
    known: Mutex<HashMap<Place, String>>,
    /// Failures already told while no replacement had started, by place and root key.
    pub(crate) waiting: Mutex<HashMap<(Place, String), String>>,
}

impl runner::Supervisors for Answer {
    fn of(&self, project: Option<&str>, behaviour: &str) -> Option<String> {
        // A conductor is looked after by whom applies it, never by the answer.
        if named(behaviour) == NAME {
            return None;
        }
        self.known.lock().expect("answer lock").get(&project.map(str::to_string)).cloned()
    }

    fn refuses(
        &self,
        project: Option<&str>,
        behaviour: &str,
        key: &str,
        principal: &Principal,
        (top, there): (bool, Option<&str>),
    ) -> Option<String> {
        let its_own =
            principal.kind == PrincipalKind::Bot && principal.id == Principal::conductor(project).id;
        let (behaviour, there) = (named(behaviour), there.map(named));
        if behaviour == NAME && !(top && key == KEY && its_own) {
            return Some(format!(
                "`{NAME}` is applied only by the factory, as each project's conductor and its own, at the top under \
                 the key `{KEY}`: nobody else applies it. `mw conductor` says what each looks after"
            ));
        }
        // What keeps a place's runs is its conductor's alone, and so is its key.
        let (kept, keeping) = (crate::kept::NAME, crate::kept::KEY);
        if behaviour == kept && !(top && key == keeping && its_own) {
            return Some(format!(
                "`{kept}` is applied only by each project's conductor, as itself, at the top under the key \
                 `{keeping}`: nobody else applies it. How long a project's runs are kept is its `runs` settings"
            ));
        }
        // What checks a project's gates is its conductor's alone, under a key of its own (`ready`).
        if top && key.starts_with(crate::ready::KEY) && !its_own {
            return Some(format!(
                "`{behaviour}` was not applied: keys beginning `{}` are kept for what each project's conductor checks \
                 its gates with, which a gate's row names (`ready`). Apply it under another key",
                crate::ready::KEY
            ));
        }
        match there {
            Some(there) if behaviour == kept && there != kept => {
                return Some(format!(
                    "the runs were not kept: `{there}` holds the key `{keeping}` there from before. It goes on as it \
                     is; with it stopped, they are kept from the daemon's next start"
                ));
            }
            _ if behaviour != kept && top && key == keeping && there.is_none_or(|there| there == kept) => {
                return Some(format!(
                    "`{behaviour}` was not applied: the key `{keeping}` is kept for what keeps each project's runs. \
                     Apply it under another key"
                ));
            }
            _ => {}
        }
        match there {
            // What held the key from before the conductors goes on as it is, and keeps it from them.
            Some(there) if behaviour == NAME && there != NAME => Some(format!(
                "the conductor was not applied: `{there}` holds the key `{KEY}` there from before conductors were. \
                 It goes on as it is; with it stopped, the conductor is applied as the daemon next starts"
            )),
            _ if behaviour != NAME && top && key == KEY && there != Some(behaviour) => Some(format!(
                "`{behaviour}` was not applied: the key `{KEY}` is kept for the conductor of each project. Apply \
                 it under another key"
            )),
            _ => None,
        }
    }
}

/// A behaviour's name, without the version it may be said with (`std/conductor@1`).
pub fn named(behaviour: &str) -> &str {
    behaviour.split_once('@').map_or(behaviour, |(name, _)| name)
}

impl Answer {
    /// What answers, filled from the rows: each place's live conductor.
    pub async fn read(engine: &Engine) -> Result<Arc<Answer>> {
        let answer = Arc::new(Answer::default());
        for one in live(engine).await? {
            answer.set(one.project.as_deref(), &one.id);
        }
        Ok(answer)
    }

    /// `id` is the conductor of `project` (None: the factory's), from the
    /// write that made it.
    pub fn set(&self, project: Option<&str>, id: &str) {
        self.known.lock().expect("answer lock").insert(project.map(str::to_string), id.to_string());
    }

    /// `id` ended: no place keeps it.
    pub fn ended(&self, id: &str) {
        self.known.lock().expect("answer lock").retain(|_, kept| kept != id);
    }

    /// Who it says looks after what is applied at the top of `project`.
    pub fn said(&self, project: Option<&str>) -> Option<String> {
        self.known.lock().expect("answer lock").get(&project.map(str::to_string)).cloned()
    }

    /// The installed conductor of `project` (None: the factory's) as the
    /// rows say it now, kept here as they say: the one live `std/conductor`
    /// at the top there, under its key, running as its own.
    pub async fn installed(&self, engine: &Engine, project: Option<&str>) -> Result<Option<ProcessInfo>> {
        let found = live_of(engine, project).await?.into_iter().find(|one| {
            one.project.as_deref() == project && one.principal.id == Principal::conductor(project).id
        });
        match &found {
            Some(one) => self.set(project, &one.id),
            None => self.known.lock().expect("answer lock").retain(|place, _| place.as_deref() != project),
        }
        Ok(found)
    }
}

/// Every live conductor, of every project and of nobody's, as the rows say.
pub async fn live(engine: &Engine) -> Result<Vec<ProcessInfo>> {
    conductors(engine, ProcessFilter::default()).await
}

/// The live conductors of `project` (None: the factory's) as the rows say, read where its rows are kept and nowhere
/// else: a conductor looks itself up at each step it takes up, and reading every journal for it made a start grow
/// with the square of the projects (card 1415).
pub async fn live_of(engine: &Engine, project: Option<&str>) -> Result<Vec<ProcessInfo>> {
    let filter = ProcessFilter {
        project: project.map(str::to_string),
        nobodys: project.is_none(),
        ..ProcessFilter::default()
    };
    conductors(engine, filter).await
}

/// The live conductors at the top that `narrowed` leaves.
async fn conductors(engine: &Engine, narrowed: ProcessFilter) -> Result<Vec<ProcessInfo>> {
    let filter = ProcessFilter {
        live_only: true,
        roots_only: true,
        behaviour: Some(NAME.to_string()),
        limit: 100_000,
        ..narrowed
    };
    let all = engine.processes(filter).await?;
    Ok(all.into_iter().filter(|one| one.key == KEY && one.parent.is_none()).collect())
}

/// Keeps the answer by what is said as a conductor starts and ends, in
/// every journal, from `after`, for as long as the daemon runs: and what
/// each project is called, which its conductor is named after; and hands
/// a project's conductor the factory's bot's place in its channels as it
/// starts.
pub async fn follow(
    conducting: crate::Conducting,
    engine: Engine,
    journal: journal::Journal,
    after: journal::Places,
) {
    let (answer, speaker) = (&conducting.answer, &conducting.channels.speaker);
    let topics = "instance.started,instance.finished,instance.stopped,project.created,project.renamed,project.removed,\
                  memory.ended";
    let mut follow = journal.follow_every(after, topics);
    while let Ok(event) = follow.next().await {
        let project = event.data["project"].as_str();
        if event.topic == "instance.started"
            && event.data["parent"].is_null()
            && let (Some(id), Some(key)) = (event.source.instance.as_deref(), event.data["key"].as_str())
        {
            let _ = conducting.replaced(&engine, project, key, id).await;
        }
        match (event.topic.as_str(), event.source.instance.clone()) {
            ("memory.ended", _) => {
                let _ = short_of_memory(&conducting, &event).await;
            }
            ("project.created" | "project.renamed", _) => {
                if let (Some(project), Some(name)) = (project, event.data["name"].as_str()) {
                    speaker.project_called(project, Some(name));
                }
            }
            ("project.removed", _) => {
                if let Some(project) = project {
                    speaker.project_called(project, None);
                }
            }
            ("instance.started", Some(id))
                if event.data["blueprint"].as_str().map(named) == Some(NAME)
                    && event.data["key"] == KEY
                    && event.data["parent"].is_null() =>
            {
                answer.set(project, &id);
                if let Some(project) = project {
                    // The same done twice does nothing, so one missed at a stop is done at the next start.
                    let _ = conducting.channels.hand_over(project).await;
                }
            }
            ("instance.finished" | "instance.stopped", Some(id)) => {
                // The factory's conductor failing while the daemon runs tells its owner's inbox, once, and whoever
                // else its setting `told_also` names.
                if event.topic == "instance.finished"
                    && event.data["status"] == "failed"
                    && answer.said(None).as_deref() == Some(id.as_str())
                {
                    let also =
                        engine.process(&id).await.ok().map(|row| told_also(&row.params)).unwrap_or_default();
                    let _ = rung(&conducting, &id, also).await;
                }
                answer.ended(&id);
            }
            _ => {}
        }
    }
}

/// Tells the factory's owner's inbox, as a notice, of a program ended for lack of memory (`hosting::memory`): once an
/// hour for one thing that was started, however many of its programs were, since one that goes on starting more ends
/// as many a second. It is of the kind `memory.ended` (`talk::notices::OWN`), which says whether it is told, and
/// whom in the owner's place.
async fn short_of_memory(conducting: &crate::Conducting, event: &kernel::Event) -> kernel::Result<()> {
    let Some(owner) = conducting.identity.owner().await? else { return Ok(()) };
    let of = |name: &str| event.data[name].as_str().unwrap_or_default().to_string();
    let turn = of("turn");
    let agent = if of("part") == "turn" { of("name") } else { String::new() };
    let about = if !turn.is_empty() {
        format!("turn:{turn}")
    } else if !agent.is_empty() {
        format!("agent:{agent}")
    } else {
        format!("{}:{}", of("part"), of("name"))
    };
    let telling = talk::telling::Telling {
        to: vec![owner],
        says: format!("{}.", of("said").trim_end_matches('.')),
        why: "memory.ended".into(),
        place: about.clone(),
        said_by: format!("once memory {about} {}", event.ts / 3_600_000),
        about,
        parts: Vec::new(),
        agent,
        notice: Some(talk::noticing::Noticed {
            project: event.data["project"].as_str().map(str::to_owned),
            takes: None,
            hears: None,
        }),
        kind: "memory.ended".into(),
    };
    conducting.channels.tell(&kernel::Principal::system(), telling).await.map(drop)
}

/// Who beside the factory's owner the factory's conductor, applied with `params`, says is told where it fails: its
/// setting `told_also`, each `user:<id>` or `agent:<name>`; anything else is no one to tell.
pub fn told_also(params: &kernel::Fields) -> Vec<String> {
    let listed = params.get(behaviours::conducts::again::TOLD_ALSO).and_then(serde_json::Value::as_array);
    let mut also: Vec<String> = listed
        .into_iter()
        .flatten()
        .filter_map(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|one| one.starts_with("user:") || one.starts_with("agent:"))
        .map(str::to_string)
        .collect();
    also.sort();
    also.dedup();
    also
}

/// Tells the factory's owner's inbox, as a notice, of the factory's conductor `id`
/// failing, and each of `also`: once, whatever hears it again. The next factory's
/// conductor tells it in their inbox as a told line. It is of the kind `conductor.failed`.
async fn rung(conducting: &crate::Conducting, id: &str, also: Vec<String>) -> kernel::Result<()> {
    let owner = conducting.identity.owner().await?;
    let mut to: Vec<String> = owner.into_iter().collect();
    for one in also {
        if !to.contains(&one) {
            to.push(one);
        }
    }
    if to.is_empty() {
        return Ok(());
    }
    let telling = talk::telling::Telling {
        to,
        says:
            "The factory's conductor failed: nothing looks after what is nobody's, nor gives a project its \
               conductor, until the daemon is started again."
                .into(),
        why: "conductor.failed".into(),
        about: format!("process:{id}"),
        place: id.to_string(),
        said_by: format!("once conductor-bell {id}"),
        parts: Vec::new(),
        agent: String::new(),
        notice: Some(talk::noticing::Noticed { project: None, takes: None, hears: None }),
        kind: "conductor.failed".into(),
    };
    conducting.channels.tell(&kernel::Principal::system(), telling).await.map(drop)
}
