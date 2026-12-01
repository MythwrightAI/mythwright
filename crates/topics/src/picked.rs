//! A page's visuals as its writer names them (`kernel::topics::visual`,
//! `Written`): an agent that writes or rewrites a page of a project whose
//! pages are given visuals as they are written is asked, after the text, to
//! name the few passages a moving picture would help most, each with a
//! sentence on what it shows and why that helps, and each becomes a visual
//! asked for as Visualise asks for one. Asked through `std/visualise`
//! (`kind: pick`), which says each passage through `topic.visualise`; asked
//! of a page by hand too (`POST /api/topics/<id>/visuals/pick`).
//!
//! Whether a project's pages are given them, and how many at most a page,
//! is a setting of the project's, kept in the factory's journal and changed
//! with what is said of it as one write (`topic.visuals.written`).

use behaviour::ActionSpec;
use behaviour::ValueType as T;
use conductor::{ActionError, Apply, InstanceFilter, Registry};
use kernel::BoxFut;
use kernel::topics::visual::{self, FAILED, VISUALS, WRITTEN, Written};
use kernel::{Error, Principal, Result, Source};
use serde_json::{Map, Value, json};
use studio::models::Topic;

use crate::Topics;
use crate::visuals::{Asking, BEHAVIOUR};

impl Topics {
    /// Whether the project's pages are given visuals as they are written, and how many at most a page.
    pub async fn written(&self, project: &str, by: &Principal) -> Result<Written> {
        by.require("projects:read")?;
        Ok(visual::written_of(self.journal.kv_get(WRITTEN, project).await?.as_ref()))
    }

    /// Sets it, as whoever may change the project: `on` and `most` where each is said. What it is now.
    pub async fn set_written(
        &self,
        project: &str,
        on: Option<&Value>,
        most: Option<&Value>,
        by: &Principal,
    ) -> Result<Written> {
        by.require("projects:write")?;
        self.studio.projects.get(project).await?;
        let now = visual::written_set(self.written(project, by).await?, on, most).map_err(Error::invalid)?;
        let (kept, key) = (json!(now), project.to_string());
        let said = json!({ "project": project, "on": now.on, "most": now.most, "by": by.actor() });
        let source = Source::actor(by.actor());
        self.journal
            .write(move |writing| {
                writing.keep(WRITTEN, &key, &kept)?;
                writing.say_here("topic.visuals.written", source, said)
            })
            .await?;
        Ok(now)
    }

    /// Asks the agent `writer` (the project's tutor where none is named) to name the passages of a page a moving
    /// picture would help most, as many as the page lacks of the most its project gives one, each made a visual of. How
    /// many were asked for; an error where none can be (the setting off, or the page given its most).
    pub async fn pick(&self, named: &str, writer: &str, by: &Principal) -> Result<u32> {
        let found = self.find(named, by).await?;
        let project = self.project_of(&found).await?;
        let Some(engine) = &self.engine else {
            return Err(Error::unavailable(
                "this factory runs no blueprints, and no agent can be asked for visuals",
            ));
        };
        let written = visual::written_of(self.journal.kv_get(WRITTEN, &project).await?.as_ref());
        let have =
            visual::visuals_of(found.data.get(VISUALS)).iter().filter(|one| one.status != FAILED).count();
        let most = visual::to_pick(written, have);
        if most == 0 {
            let why = if written.on {
                format!(
                    "this page has the {} visuals its project gives a page as it is written",
                    written.most
                )
            } else {
                format!("the pages of {project} are given no visuals as they are written: turn it on first")
            };
            return Err(Error::invalid(why));
        }
        // One asking at a time for a page: a page written again while its writer names passages adds none.
        let key = format!("pick-{}", found.id);
        let filter = InstanceFilter {
            live_only: true,
            project: Some(project.clone()),
            behaviour: Some(BEHAVIOUR.into()),
            ..InstanceFilter::default()
        };
        if engine.instances(filter).await?.iter().any(|running| running.key == key) {
            return Err(Error::invalid("the passages of this page are being named already"));
        }
        let topic = Topic::read(&found.data);
        let mut apply = Apply::new(BEHAVIOUR, by.clone());
        apply.project = Some(project.clone());
        apply.key = Some(key);
        let mut params = Map::new();
        for (name, value) in [
            ("project", json!(project)),
            ("topic", json!(found.id)),
            ("title", json!(topic.title)),
            ("visual", json!("")),
            ("file", json!("")),
            ("kind", json!("pick")),
            ("around", json!(found.data.get("body").and_then(Value::as_str).unwrap_or_default())),
            ("agent", json!(writer)),
            ("most", json!(most)),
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
        let Ok(project) = self.project_of(&found).await else { return };
        let written =
            visual::written_of(self.journal.kv_get(WRITTEN, &project).await.ok().flatten().as_ref());
        if !written.on {
            return;
        }
        // Refused where the page has its most already, or is being named: nothing more is asked, and nobody waits.
        let _ = self.pick(&found.id, writer, &system).await;
    }
}

/// What the blueprint that asks a writer for passages says each through.
pub(crate) fn register(registry: &mut Registry, topics: Topics) {
    let spec = ActionSpec::new(
        "topic.visualise",
        "Ask for a visual of a passage of a page, as Visualise asks for one: made by the project's tutor through \
         `std/visualise`, kept with the page, and marked beside the passage.",
    )
    .required("topic", T::String, "the page, by its id")
    .required("passage", T::String, "the words it is of, as the page says them")
    .arg("shows", T::String, "what it is to show and why that helps, a sentence, for the agent that makes it")
    .arg("agent", T::String, "the agent to make it, by its name; the project's tutor where none is named")
    .capability("records:write")
    .output("visual", "the page's visual asked for, being made");
    registry.add_fn(spec, move |cx, args| -> BoxFut<'static, conductor::ActionResult> {
        let topics = Topics { engine: Some(cx.engine().clone()), ..topics.clone() };
        Box::pin(async move {
            let said = |key: &str| args.get(key).and_then(Value::as_str).unwrap_or_default().to_string();
            let (topic, passage) = (said("topic"), said("passage"));
            let found = topics.find(&topic, cx.principal()).await.map_err(ActionError::from)?;
            let body = found.data.get("body").and_then(Value::as_str).unwrap_or_default();
            let shown = visual::read_as_shown(&passage);
            // Found as it was named, or else as the page reads it, its marks taken out.
            let (heading, around) = match visual::placed(body, &passage) {
                (_, around) if around.is_empty() => visual::placed(body, &shown),
                placed => placed,
            };
            let asking = Asking {
                kind: "passage".into(),
                on: visual::anchor_of(&passage),
                passage: shown,
                heading,
                around,
                agent: said("agent"),
                shows: said("shows"),
                ..Asking::default()
            };
            let made =
                topics.visualise(&found.id, asking, cx.principal()).await.map_err(ActionError::from)?;
            Ok(json!({ "visual": made["visual"] }))
        })
    });
}
