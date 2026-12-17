//! A page's visuals (`kernel::topics::visual`): asked for on its page, made
//! by one of its project's agents through the blueprint that asks it
//! (`std/visualise`), and kept with the page, in its `visuals`, written by
//! the keeper alone and each change said as `topic.visual`. A page of no
//! project has its visuals made by an agent of the factory, with the
//! blueprint applied in no project, and each kept as an attachment of the
//! page, since it has no folder (card 870, A2; `crate::attached`).
//!
//! Asked for, a visual is kept as being made, its file named, and the
//! blueprint is started as whoever asked, in the page's project (or none),
//! not waited for. The blueprint says how it came out (`topic.visual.came`, an action),
//! which is kept only while the visual is still being made: one taken away,
//! or asked for again and answered by the newer turn, is left as it is.
//! Taken away, its file goes to the Trash.

use std::collections::{BTreeSet, HashMap};

use behaviour::ActionSpec;
use behaviour::ValueType as T;
use kernel::BoxFut;
use kernel::topics::TOPICS;
use kernel::topics::visual::{self, MAKING, Maker, Outcome, VISUALS, Visual};
use kernel::{Error, Principal, Result};
use runner::{ActionError, Apply, ProcessFilter, Registry};
use serde_json::{Map, Value, json};
use studio::models::Topic;
use studio::{Collection, Record};

use crate::Topics;

/// The blueprint that asks an agent for a visual.
pub const BEHAVIOUR: &str = "std/visualise";

/// The blueprint that makes a simulation of a project's page, as a guided process (card 1424): it took over
/// [`BEHAVIOUR`]'s simulations, which keeps a page of no project's, which has no table to sweep into.
pub const SIMULATE: &str = "std/simulate";

/// What makes a visual of `kind`, of a page of a project run in `mode` (`typed::run_mode`), or of none: a
/// simulation of a project whose work a guided process runs is [`SIMULATE`]'s, and the rest [`BEHAVIOUR`]'s, the
/// agent making it in one turn by its own judgment.
pub fn maker(kind: &str, mode: Option<&str>) -> &'static str {
    match kind == "simulation" && mode.is_some_and(typed::run_mode::guided) {
        true => SIMULATE,
        false => BEHAVIOUR,
    }
}

/// The most pages a page is looked for its project above, through the pages it is under.
const DEEPEST: usize = 64;

/// As many instances as a project has of the blueprint, however many it has made visuals.
const EVERY: usize = 1 << 40;

/// What asking for a visual says.
#[derive(Clone, Debug, Default)]
pub struct Asking {
    /// `passage` or `simulation`.
    pub kind: String,
    /// The words it is of, as a comment on words keeps them.
    pub on: Option<Value>,
    pub passage: String,
    /// The heading of the section it is of.
    pub heading: String,
    /// What is around the passage on the page, for the agent to read it in.
    pub around: String,
    /// The agent to ask, by its name; nothing for the project's tutor.
    pub agent: String,
    /// The visual asked for again, with the changes `asked`, where it is one already made.
    pub again: Option<String>,
    pub asked: String,
    /// What it is to show and why that helps, where the page's writer named its passage.
    pub shows: String,
    /// The page and the reply on it that the agent asking answers just now, where it is one answering on a page: on
    /// this page, how the visual came out is said under that reply, and the agent is let ask for it
    /// (`crate::asked::GRANTED`).
    pub answering: Option<(String, u64)>,
    /// The environment of the page's project it is made under, where it is named: else the project's only one, or
    /// none where it has none (`runner::Engine::environment_taken`).
    pub environment: Option<String>,
}

impl Topics {
    /// The project a page is of: its own, or that of the nearest page it is under that is one's; nothing where it is
    /// of none, whose visuals an agent of the factory makes.
    pub(crate) async fn project_of(&self, record: &Record) -> Result<Option<String>> {
        // A library's document is its project's.
        if record.project != kernel::place::FACTORY {
            return Ok(Some(record.project.clone()));
        }
        let mut at = record.clone();
        for _ in 0..DEEPEST {
            let topic = Topic::read(&at.data);
            if let Some(project) = topic.project.filter(|project| !project.is_empty()) {
                return Ok(Some(project));
            }
            let Some(parent) = topic.parent.filter(|parent| !parent.is_empty()) else { break };
            at = self.studio.collections.record(&parent).await?.1;
        }
        Ok(None)
    }

    /// Asks for a visual of a page, or for one of its visuals again: kept as being made, and the agent asked. What
    /// the page's visual is now.
    pub async fn visualise(&self, named: &str, asking: Asking, by: &Principal) -> Result<Value> {
        let found = self.page(named, by).await?;
        let project = self.project_of(&found).await?;
        // Kept as an attachment of a page of no project: said before anything is applied where it has no room.
        if project.is_none() {
            self.room_for_a_visual(&found, by).await?;
        }
        let reply = asking.answering.as_ref().filter(|(page, _)| *page == found.id).map(|(_, reply)| *reply);
        // Refused before anything is kept, where whoever asks may not have it made: no visual is said not made.
        let asker = crate::asked::granted(by, reply.is_some());
        asker.for_later().require("blueprints:run")?;
        let Some(engine) = &self.engine else {
            return Err(Error::unavailable(
                "this factory runs no blueprints, and no agent can be asked for a visual",
            ));
        };
        // Refused before anything is kept, where the project has several environments and none is named.
        let under = engine.environment_taken(project.as_deref(), asking.environment.as_deref()).await?;
        let at = self.journal.clock().now_ms();
        let title = Topic::read(&found.data).title;
        let made_of = asking.clone();
        let (actor, agent) = (by.actor(), asking.agent.clone());
        let mut kept = None::<Visual>;
        let kept_out = &mut kept;
        let named_as = title.clone();
        let in_project = project.clone().unwrap_or_default();
        self.own(named, by, move |data| {
            let visuals = visual::visuals_of(data.get(VISUALS));
            let (now, one) = match &made_of.again {
                Some(id) => {
                    if visuals.iter().any(|one| one.id == *id && one.kind == visual::PICK) {
                        return Err(Error::invalid(format!(
                            "`{id}` says why no visuals were picked as this page was written, and is no visual to \
                             make again: ask for them with `{} page visualise <page> --pick`",
                            brand::CLI
                        )));
                    }
                    let named = (!agent.is_empty()).then_some(agent.as_str());
                    let now =
                        visual::again(&visuals, id, &made_of.asked, named, &actor, at).ok_or_else(|| {
                            Error::invalid(format!(
                                "this page has no visual `{id}` that is not being made already"
                            ))
                        })?;
                    let one = now.iter().find(|one| one.id == *id).cloned().unwrap_or_default();
                    (now, one)
                }
                None => {
                    visual::asked(&made_of.kind, &made_of.passage, &made_of.heading)
                        .map_err(Error::invalid)?;
                    let id = visual::next_id(&visuals);
                    let one = Visual {
                        file: visual::file_of(&named_as, &id),
                        id,
                        kind: made_of.kind.clone(),
                        // Words said with no place (`mw page visualise <page> <words>`) are found where the page says them.
                        on: made_of.on.clone().or_else(|| {
                            (made_of.kind == "passage").then(|| visual::anchor_of(&made_of.passage)).flatten()
                        }),
                        heading: made_of.heading.trim().to_string(),
                        passage: visual::passage_kept(&made_of.passage),
                        agent: agent.clone(),
                        by: actor.clone(),
                        at,
                        status: MAKING.to_string(),
                        shows: made_of.shows.trim().to_string(),
                        asked: made_of.asked.trim().to_string(),
                        ..Visual::default()
                    };
                    let mut now = visuals;
                    now.push(one.clone());
                    (now, one)
                }
            };
            let (mut now, mut one) = (now, one);
            // Asked for again where no agent answers on the page, it is said nowhere it was asked before.
            (one.project, one.reply) = (in_project.clone(), reply);
            if let Some(kept) = now.iter_mut().find(|kept| kept.id == one.id) {
                (kept.project, kept.reply) = (in_project.clone(), reply);
            }
            data.insert(VISUALS.into(), visual::kept(&now));
            let said = json!({ "visual": one.id, "status": MAKING, "kind": one.kind, "file": one.file });
            *kept_out = Some(one);
            Ok(Some(("topic.visual", said)))
        })
        .await?;
        let one = kept.ok_or_else(|| Error::internal("the visual asked for was not kept"))?;
        // Asked of its agent as whoever asked for it, in the page's project (or none); each asking a key of its own.
        let mode = match &project {
            Some(project) => Some(self.studio.run_mode(project).await?),
            None => None,
        };
        let mut apply = Apply::new(maker(&one.kind, mode), asker);
        apply.project = project.clone();
        apply.key = Some(visual::key_of(&found.id, &one));
        apply.environment = under;
        let mut params = Map::new();
        for (key, value) in [
            ("project", json!(project.clone().unwrap_or_default())),
            ("topic", json!(found.id)),
            ("title", json!(title)),
            ("visual", json!(one.id)),
            ("file", json!(one.file)),
            ("kind", json!(one.kind)),
            ("passage", json!(one.passage)),
            ("heading", json!(one.heading)),
            ("around", json!(visual::passage_kept(&asking.around))),
            ("agent", json!(one.agent)),
            ("asked", json!(one.asked)),
            ("shows", json!(one.shows)),
            ("again", json!(asking.again.is_some())),
            ("asked_at", json!(one.at)),
        ] {
            params.insert(key.into(), value);
        }
        // A simulation made as a guided process is asked what a visual is of, and not how it is drawn.
        if apply.behaviour == SIMULATE {
            for key in ["kind", "shows"] {
                params.remove(key);
            }
        }
        apply.params = params;
        if let Err(not) = engine.apply(apply).await {
            // Not asked at all: said so on the page, as a turn that failed would be.
            let outcome =
                Outcome { status: visual::FAILED.into(), why: not.message.clone(), ..Outcome::default() };
            self.came_out(&found.id, &one.id, outcome, by).await?;
            return Err(not);
        }
        // Where it is kept, as a person reads it: a file of the project, or an attachment of a page of none.
        let kept = project
            .as_ref()
            .map_or_else(|| "an attachment of its page".into(), |p| format!("{} in {p}", one.file));
        Ok(json!({ "visual": one, "project": project, "kept": kept }))
    }

    /// How a visual being made came out, said by the blueprint that asked its agent: kept only where it is still
    /// being made.
    pub async fn came_out(&self, named: &str, id: &str, outcome: Outcome, by: &Principal) -> Result<Value> {
        let id = id.to_string();
        self.own(named, by, move |data| {
            let visuals = visual::visuals_of(data.get(VISUALS));
            let Some(now) = visual::came_out(&visuals, &id, &outcome).map_err(Error::invalid)? else {
                return Ok(None);
            };
            let one = now.iter().find(|one| one.id == id).cloned().unwrap_or_default();
            data.insert(VISUALS.into(), visual::kept(&now));
            Ok(Some((
                "topic.visual",
                json!({ "visual": id, "status": one.status, "kind": one.kind, "file": one.file }),
            )))
        })
        .await
    }

    /// Stops a visual being made, as whoever may change its page: the page says it was stopped and by whom, and the
    /// blueprint that asked its agent is stopped, which ends the agent's turn where it is.
    pub async fn stop(&self, named: &str, id: &str, by: &Principal) -> Result<Value> {
        let found = self.page(named, by).await?;
        let one = visual::visuals_of(found.data.get(VISUALS))
            .into_iter()
            .find(|one| one.id == id)
            .ok_or_else(|| Error::not_found(format!("this page has no visual `{id}`")))?;
        if one.status != MAKING {
            return Err(Error::invalid(format!(
                "the visual `{id}` is not being made: there is nothing to stop"
            )));
        }
        let outcome = Outcome {
            status: visual::FAILED.into(),
            why: format!("Stopped by {}.", by.name),
            asked_at: Some(one.at),
            ..Outcome::default()
        };
        // Said first, as whoever may change the page: a turn ended by the stop says nothing over it.
        let shown = self.came_out(&found.id, id, outcome, by).await?;
        if let Some(engine) = &self.engine {
            let key = visual::key_of(&found.id, &one);
            // Whichever made it: the project's mode may have changed since it was asked for.
            for behaviour in [BEHAVIOUR, SIMULATE] {
                let filter = ProcessFilter {
                    live_only: true,
                    project: Some(one.project.clone()).filter(|project| !project.is_empty()),
                    behaviour: Some(behaviour.into()),
                    ..ProcessFilter::default()
                };
                for running in
                    engine.processes(filter).await?.into_iter().filter(|running| running.key == key)
                {
                    engine.stop(&running.id).await?;
                }
            }
        }
        Ok(shown)
    }

    /// Writes failed each visual still said to be made whose blueprint will never say how it came out: its instance
    /// is over (failed, stopped, or ended by a restart that did not take it up) or was never begun, the daemon
    /// stopping between the two. Why is what its instance ended with, its first line, or that it was stopped. Asked as
    /// the daemon starts, before anything is taken up, so that nothing begins a visual meanwhile; a second start
    /// finds none left. How many were written so; what cannot be read is tried again at the next start.
    pub async fn left_making(&self) -> Result<usize> {
        let Some(engine) = &self.engine else { return Ok(0) };
        // The pages of wikis, and the documents of every library, which are pages as much (card 735).
        let mut tables: Vec<Collection> =
            self.studio.collections.get(kernel::place::FACTORY, TOPICS).await.into_iter().collect();
        tables.extend(self.libraries(&Principal::system()).await?);
        let mut making: Vec<(String, Visual)> = Vec::new();
        for (page, _, cells) in self.cells_of(&tables).await? {
            let visuals =
                visual::visuals_of(cells.get(VISUALS)).into_iter().filter(|one| one.status == MAKING);
            making.extend(visuals.map(|one| (page.clone(), one)));
        }
        // Their makers, by the key each was applied with, from the conductor of each project they are of, as written:
        // whether one is live, and what it ended with where it is over. A key applied twice is live where either is.
        let mut makers: HashMap<String, (bool, Option<String>)> = HashMap::new();
        let projects: BTreeSet<&str> = making.iter().map(|(_, one)| one.project.as_str()).collect();
        for (project, behaviour) in
            projects.into_iter().flat_map(|project| [(project, BEHAVIOUR), (project, SIMULATE)])
        {
            let filter = ProcessFilter {
                project: Some(project.to_string()).filter(|project| !project.is_empty()),
                behaviour: Some(behaviour.into()),
                limit: EVERY,
                ..ProcessFilter::default()
            };
            for one in engine.processes_written(filter).await? {
                let live = one.status.is_live();
                let known = makers.entry(one.key).or_insert((live, one.error.clone()));
                known.0 |= live;
            }
        }
        let mut written = 0;
        for (page, one) in making {
            let key = visual::key_of(&page, &one);
            let maker = match makers.get(&key) {
                None => Maker::None,
                Some((true, _)) => Maker::Live,
                Some((false, error)) => Maker::Over(error.as_deref()),
            };
            let Some(why) = visual::left(&one, maker) else { continue };
            let outcome =
                Outcome { status: visual::FAILED.into(), why, asked_at: Some(one.at), ..Outcome::default() };
            // One page that cannot be written leaves the rest to be.
            if self.came_out(&page, &one.id, outcome, &Principal::system()).await.is_ok() {
                written += 1;
            }
        }
        Ok(written)
    }

    /// The visuals of every page of `tables`, each by its page.
    async fn cells_of(&self, tables: &[Collection]) -> Result<Vec<(String, f64, Map<String, Value>)>> {
        let mut all = Vec::new();
        for table in tables {
            all.extend(self.studio.collections.cells(table, &[VISUALS]).await?);
        }
        Ok(all)
    }

    /// Takes one of a page's visuals away: what the page keeps of it, and its file, into the Trash.
    pub async fn unvisualise(&self, named: &str, id: &str, by: &Principal) -> Result<Value> {
        let found = self.page(named, by).await?;
        let visuals = visual::visuals_of(found.data.get(VISUALS));
        let one = visuals
            .iter()
            .find(|one| one.id == id)
            .cloned()
            .ok_or_else(|| Error::not_found(format!("this page has no visual `{id}`")))?;
        let gone = id.to_string();
        let said = one.clone();
        let shown = self
            .own(named, by, move |data| {
                let now: Vec<Visual> =
                    visual::visuals_of(data.get(VISUALS)).into_iter().filter(|one| one.id != gone).collect();
                data.insert(VISUALS.into(), visual::kept(&now));
                Ok(Some((
                    "topic.visual",
                    json!({ "visual": gone, "status": "removed", "kind": said.kind, "file": said.file }),
                )))
            })
            .await?;
        // One kept as an attachment of its page goes as that does; one taken away by hand is not there to go.
        if let Some(attached) = &one.attached {
            return match self.studio.records.detach(&found.id, attached, by, None).await {
                Err(not) if not.kind != kernel::ErrorKind::NotFound => Err(not),
                _ => Ok(shown),
            };
        }
        // A visual never made has no file; one whose project is gone has nowhere to take it from.
        if let Ok(Some(project)) = self.project_of(&found).await {
            let trashed = self.studio.projects.delete(&project, &one.file, by).await;
            if let Err(not) = trashed
                && one.status == visual::MADE
            {
                return Err(not);
            }
        }
        Ok(shown)
    }
}

/// What the blueprint that asks an agent for a visual says how it came out through.
pub(crate) fn register(registry: &mut Registry, topics: Topics) {
    crate::attached::register(registry, topics.clone());
    let spec = ActionSpec::new(
        "topic.visual",
        "Say how a visual of a page being made came out: made, or not and why.",
    )
    .required("topic", T::String, "the page, by its id")
    .required("visual", T::String, "which of its visuals, by its id (`v1`, …)")
    .required("status", T::String, "`made` or `failed`")
    .arg("why", T::String, "why it was not made, for whoever asked: a sentence")
    .arg("slot", T::String, "the agent that made it")
    .arg("cost", T::Number, "what its turn cost, where the agent's program says")
    .arg(
        "asked_at",
        T::Int,
        "when the visual it answers was asked for: an answer to an asking since replaced changes nothing",
    )
    .arg(
        "page",
        T::String,
        "with `made`, for a page of no project: the visual's page of HTML, attached to the page and kept as it",
    )
    .capability("records:write")
    .output("visual", "the page's visual as it stands now, or nothing where it was no longer being made");
    registry.add_fn(spec, move |cx, args| -> BoxFut<'static, runner::ActionResult> {
        let topics = topics.clone();
        Box::pin(async move {
            let said = |key: &str| args.get(key).and_then(Value::as_str).unwrap_or_default().to_string();
            let outcome = Outcome {
                status: said("status"),
                why: said("why"),
                made_by: said("slot"),
                cost: args.get("cost").and_then(Value::as_f64),
                asked_at: args.get("asked_at").and_then(Value::as_i64),
                attached: None,
            };
            let (topic, id, page) = (said("topic"), said("visual"), said("page"));
            let shown = match page.is_empty() || outcome.status != visual::MADE {
                true => topics.came_out(&topic, &id, outcome, cx.principal()).await,
                false => topics.made_attached(&topic, &id, outcome, &page, cx.principal()).await,
            };
            let shown = shown.map_err(ActionError::from)?;
            let now = visual::visuals_of(shown["data"].get(VISUALS)).into_iter().find(|one| one.id == id);
            Ok(json!({ "visual": now }))
        })
    });
}
