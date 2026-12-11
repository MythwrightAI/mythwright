//! A page's visuals as its writer names them (`kernel::topics::visual`,
//! `Written`): an agent that writes or rewrites a page of a project whose
//! pages are given visuals as they are written is asked, after the text, to
//! name the few passages a moving picture would help most, each with a
//! sentence on what it shows and why that helps, and each becomes a visual
//! asked for as Visualise asks for one. Asked through `std/visualise`
//! (`kind: pick`), which says each passage through `topic.visualise`; asked
//! of a page by hand too (`POST /api/topics/<id>/visuals/pick`).
//!
//! Whether a page's writer picks them, and how many at most a page, is a
//! setting of the project's: the one row of its table `page-visuals`
//! (`kernel::topics::visual::TABLE`), beside its board, mirrored in its
//! `pages` settings file and changed wherever a row is (a cell, the file,
//! `page visuals`), each checked as the model says. A project is given the
//! table as its board is made, and one from before as the daemon starts,
//! with what the journal kept of it then. The most is of what a writer picks
//! by itself: asking for a visual at will is never limited by it.

use behaviour::ActionSpec;
use behaviour::ValueType as T;
use kernel::BoxFut;
use kernel::topics::visual::{self, FAILED, ROW, TABLE, VISUALS, WRITTEN, Written};
use kernel::{Error, Principal, Result};
use runner::{ActionError, Apply, ProcessFilter, Registry};
use serde_json::{Map, Value, json};
use studio::models::Topic;

use crate::Topics;
use crate::visuals::{Asking, BEHAVIOUR};

impl Topics {
    /// Whether a page's writer picks visuals as it writes a page of the project, and how many at most a page: as its
    /// row says, and as it is where it was never set.
    pub async fn written(&self, project: &str, by: &Principal) -> Result<Written> {
        by.require("projects:read")?;
        Ok(self.written_now(project).await?.0)
    }

    /// The setting as its row says now, with the row where there is one.
    async fn written_now(&self, project: &str) -> Result<(Written, Option<String>)> {
        if self.studio.collections.find(project, TABLE).await?.is_none() {
            return Ok((Written::default(), None));
        }
        let rows = self.studio.records.list(project, TABLE, &Principal::system()).await?;
        let row = rows
            .iter()
            .find(|row| row.data.get("title").and_then(Value::as_str) == Some(ROW))
            .or(rows.first());
        Ok(row.map_or((Written::default(), None), |row| {
            (visual::written_of_row(&row.data), Some(row.id.clone()))
        }))
    }

    /// Gives the project the table of the setting and its row, where it has neither: the row as the journal kept the
    /// setting before it was one, else on and three. What its row is.
    pub async fn given_written(&self, project: &str) -> Result<String> {
        let system = Principal::system();
        if self.studio.collections.find(project, TABLE).await?.is_none() {
            let table = visual::table();
            let declared =
                table.as_object().ok_or_else(|| Error::internal("the table of visuals is no object"))?;
            let spec = studio::declared(declared, "topics")?;
            self.studio.collections.ensure(project, TABLE, spec, None, &system).await?;
        }
        if let (_, Some(row)) = self.written_now(project).await? {
            return Ok(row);
        }
        let kept = self.journal.kv_get(WRITTEN, project).await?;
        // Kept as its first row: two at once give it once.
        let row =
            self.studio.records.keep((project, TABLE, 1), visual::first_row(kept.as_ref()), &system, None);
        Ok(row.await?.id)
    }

    /// Sets it, as whoever may change the project: `on` and `most` where each is said, written to its row. What it is
    /// now.
    pub async fn set_written(
        &self,
        project: &str,
        on: Option<&Value>,
        most: Option<&Value>,
        by: &Principal,
    ) -> Result<Written> {
        by.require("projects:write")?;
        self.studio.projects.get(project).await?;
        let now =
            visual::written_set(self.written_now(project).await?.0, on, most).map_err(Error::invalid)?;
        let row = self.given_written(project).await?;
        let mut cells = Map::new();
        cells.insert("on".into(), json!(now.on));
        cells.insert("most".into(), json!(now.most));
        let written = self.studio.records.update(&row, cells, by, None).await?;
        Ok(visual::written_of_row(&written.data))
    }

    /// Asks the agent `writer` (the project's tutor where none is named) to name the passages of a page a moving
    /// picture would help most, as many as the page lacks of the most its project gives one, each made a visual of,
    /// under the environment `under` of the page's project, else its only one (`runner::Engine::environment_taken`).
    /// How many were asked for; an error where none can be (the setting off, the page given its most, or several
    /// environments and none named).
    pub async fn pick(&self, named: &str, writer: &str, under: Option<&str>, by: &Principal) -> Result<u32> {
        let found = self.page(named, by).await?;
        // No agent's turn is spent on a part's row, which has no body to picture (card 905, B3).
        crate::not_a_part(&found)?;
        let project = self.project_of(&found).await?;
        let Some(engine) = &self.engine else {
            return Err(Error::unavailable(
                "this factory runs no blueprints, and no agent can be asked for visuals",
            ));
        };
        // The table is there for the blueprint to read the setting from as it asks. A page of no project has no
        // setting: asked by hand, it is given as many as one is where nothing was set (card 870, A2).
        let written = match &project {
            Some(project) => {
                self.given_written(project).await?;
                self.written_now(project).await?.0
            }
            None => Written::default(),
        };
        let have =
            visual::visuals_of(found.data.get(VISUALS)).iter().filter(|one| one.status != FAILED).count();
        let most = visual::to_pick(written, have);
        if most == 0 {
            let why = if written.on {
                format!(
                    "this page has the {} visuals its writer picks at most as it is written; asking for one at will \
                     is never limited",
                    written.most
                )
            } else {
                format!(
                    "no visuals are picked as the pages of {} are written: turn {ROW:?} on first; asking for one at \
                     will is never limited",
                    project.as_deref().unwrap_or_default()
                )
            };
            return Err(Error::invalid(why));
        }
        // One asking at a time for a page: a page written again while its writer names passages adds none.
        let key = format!("pick-{}", found.id);
        let filter = ProcessFilter {
            live_only: true,
            project: project.clone(),
            behaviour: Some(BEHAVIOUR.into()),
            ..ProcessFilter::default()
        };
        if engine.processes(filter).await?.iter().any(|running| running.key == key) {
            return Err(Error::invalid("the passages of this page are being named already"));
        }
        let environment = engine.environment_taken(project.as_deref(), under).await?;
        let topic = Topic::read(&found.data);
        let mut apply = Apply::new(BEHAVIOUR, by.clone());
        apply.project = project.clone();
        apply.key = Some(key);
        // What it asks for each passage it is told runs under the same (`topic.visualise`).
        apply.environment = environment;
        let mut params = Map::new();
        for (name, value) in [
            ("project", json!(project.unwrap_or_default())),
            ("topic", json!(found.id)),
            ("title", json!(topic.title)),
            ("visual", json!("")),
            ("file", json!("")),
            ("kind", json!("pick")),
            ("around", json!(found.data.get("body").and_then(Value::as_str).unwrap_or_default())),
            ("agent", json!(writer)),
            // What it reads the most from is the setting's row (`TABLE`): it is told how many the page has.
            ("have", json!(have)),
            ("asked_at", json!(self.journal.clock().now_ms())),
        ] {
            params.insert(name.into(), value);
        }
        apply.params = params;
        engine.apply(apply).await?;
        Ok(most)
    }

    /// A page of a project written by one of its agents (`topic.revised`, by `agent:<name>`): its writer asked to name
    /// passages where its project gives pages visuals as they are written, as the factory itself; nothing otherwise.
    pub async fn written_by(&self, topic: &str, actor: &str) {
        let Some(writer) = actor.strip_prefix("agent:") else { return };
        let system = Principal::system();
        let Ok(found) = self.find(topic, &system).await else { return };
        // A page of no project has no setting to pick by, and picks none by itself.
        let Ok(Some(project)) = self.project_of(&found).await else { return };
        let Ok((written, _)) = self.written_now(&project).await else { return };
        if !written.on {
            return;
        }
        // Several environments and none to choose by itself: said once on the page, and nothing asked.
        if let Some(engine) = &self.engine
            && engine.environment_taken(Some(&project), None).await.is_err()
        {
            let _ = self.unpicked(&found.id, &project, writer).await;
            return;
        }
        // Refused where the page has its most already, or is being named: nothing more is asked, and nobody waits.
        let _ = self.pick(&found.id, writer, None, &system).await;
    }

    /// Says on the page, once, that no visuals were picked as it was written, and why: its project has several
    /// environments and nothing named one (`kernel::topics::visual::unpicked`), kept among its visuals as the factory.
    async fn unpicked(&self, page: &str, project: &str, writer: &str) -> Result<()> {
        let Some(engine) = &self.engine else { return Ok(()) };
        let names: Vec<String> =
            engine.environments_of(project).await?.into_iter().map(|one| one.name).collect();
        let why = visual::unpicked_why(project, &names, page, brand::CLI);
        let system = Principal::system();
        let (at, by, project) = (self.journal.clock().now_ms(), system.actor(), project.to_string());
        let writer = writer.to_string();
        self.own(page, &system, move |data| {
            let visuals = visual::visuals_of(data.get(VISUALS));
            let Some(now) = visual::unpicked(&visuals, &why, (&by, &writer), &project, at) else {
                return Ok(None);
            };
            let one = now.last().cloned().unwrap_or_default();
            data.insert(VISUALS.into(), visual::kept(&now));
            Ok(Some((
                "topic.visual",
                json!({ "visual": one.id, "status": FAILED, "kind": one.kind, "file": "" }),
            )))
        })
        .await?;
        Ok(())
    }
}

/// What the blueprint that asks a writer for passages says each through, and what any blueprint asks for a visual or a
/// simulation of a page with, at its words or its section, as a person does on the page.
pub(crate) fn register(registry: &mut Registry, topics: Topics) {
    let spec = ActionSpec::new(
        "topic.visualise",
        "Ask for a visual of a page, as Visualise and Simulate ask for one: a moving picture of a passage, or a \
         simulation of a section's ideas at work, made by the project's tutor through `std/visualise` in one turn, \
         kept with the page, and marked beside its words or its heading.",
    )
    .required("topic", T::String, "the page, by its id or its title")
    .arg("passage", T::String, "the words it is of, as the page says them; or say `heading`")
    .arg("on", T::Object, "the words it is of as a comment on words keeps them, where the same words are said twice")
    .within("on", kernel::anchor::WITHIN)
    .arg(
        "heading",
        T::String,
        "the section it is of, by its heading, whatever its capitals: what it is of is the section's words, to the \
         next heading as great, where no words are said",
    )
    .arg("simulation", T::Bool, "`true`: a simulation of the section's ideas at work, as Simulate asks for one")
    .arg("shows", T::String, "what it is to show and why that helps, a sentence, for the agent that makes it")
    .arg("agent", T::String, "the agent to make it, by its name; the project's tutor where none is named")
    .capability("records:write")
    .output("visual", "the page's visual asked for, being made");
    registry.add_fn(spec, move |cx, args| -> BoxFut<'static, runner::ActionResult> {
        let topics = Topics { engine: Some(cx.engine().clone()), ..topics.clone() };
        Box::pin(async move {
            let found =
                topics.find(&said(&args, "topic"), cx.principal()).await.map_err(ActionError::from)?;
            let body = found.data.get("body").and_then(Value::as_str).unwrap_or_default();
            let mut asking = asking_of(&args, body).map_err(ActionError::from)?;
            // Asked by a blueprint of the page's project, under the environment it runs under (a pick's under the one
            // it was asked under); one of another project's environments names none of the page's.
            let ours = topics.project_of(&found).await.map_err(ActionError::from)?;
            if ours.is_some() && ours.as_deref() == cx.project() {
                let under = cx.engine().process(cx.process()).await.map(|info| info.environment);
                asking.environment = under.ok().filter(|under| !under.is_empty());
            }
            let made =
                topics.visualise(&found.id, asking, cx.principal()).await.map_err(ActionError::from)?;
            Ok(json!({ "visual": made["visual"] }))
        })
    });
}

fn said(args: &kernel::Fields, key: &str) -> String {
    args.get(key).and_then(Value::as_str).unwrap_or_default().to_string()
}

/// What a blueprint's asking comes to, as the page asks it of the person: of a section by its heading, its words
/// those of the section, and what is around them the section; of words, found where the page says them, with the
/// heading over them and what is around them. Refused where the page has no such heading.
fn asking_of(args: &kernel::Fields, body: &str) -> Result<Asking> {
    let simulation = args.get("simulation").and_then(Value::as_bool).unwrap_or(false);
    let on = match args.get("on") {
        None | Some(Value::Null) => None,
        Some(on) => Some(json!(kernel::anchor::read(Some(on))?)),
    };
    // Words said only as a comment on words keeps them are its quote.
    let words = match (said(args, "passage"), &on) {
        (words, Some(on)) if words.trim().is_empty() => on["quote"].as_str().unwrap_or_default().to_string(),
        (words, _) => words,
    };
    let asked = said(args, "heading");
    let (heading, around, passage) = if asked.trim().is_empty() {
        let shown = visual::read_as_shown(&words);
        // Found as it was named, or else as the page reads it, its marks taken out.
        let (heading, around) = match visual::placed(body, &words) {
            (_, around) if around.is_empty() => visual::placed(body, &shown),
            placed => placed,
        };
        (heading, around, shown)
    } else {
        let (heading, section) = visual::section(body, &asked).ok_or_else(|| {
            let headings: Vec<String> = visual::headings(body).into_iter().map(|(_, said)| said).collect();
            Error::invalid(match headings.is_empty() {
                true => {
                    format!("this page has no heading `{asked}`: it has no headings at all, so say its words")
                }
                false => {
                    format!("this page has no heading `{asked}`; its headings are: {}", headings.join(", "))
                }
            })
        })?;
        let passage = if words.trim().is_empty() { section.clone() } else { visual::read_as_shown(&words) };
        (heading, section, passage)
    };
    // A passage is marked beside its words, as a person's is; a simulation beside its heading.
    let on =
        on.or_else(|| (!simulation && !words.trim().is_empty()).then(|| visual::anchor_of(&words)).flatten());
    Ok(Asking {
        kind: if simulation { "simulation" } else { "passage" }.into(),
        on,
        passage,
        heading,
        around,
        agent: said(args, "agent"),
        shows: said(args, "shows"),
        ..Asking::default()
    })
}
