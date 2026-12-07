//! A visual of a page of no project, kept as an attachment of the page
//! (card 870, A2): such a page has no folder to keep a file in, so the page
//! of HTML its agent answers with is attached to it (`studio::attaching`),
//! read as the page is read, into the Trash as it is taken away, and played
//! through the sandboxed view every page attached to a record is
//! (`served::attachments::view`).
//!
//! Each asking is attached under a name of its own
//! (`kernel::topics::visual::attached_name`), so that a step asked again
//! after a stop finds what it attached and attaches nothing twice; made
//! again, the attachment made before goes to the Trash in the same pass;
//! and an outcome that no longer counts (the visual taken away, or asked
//! for again since) takes away what it attached. A step asked again after
//! a stop that came between the visual being said made and the one before
//! going to the Trash sends that one there then, found by its name.

use behaviour::ActionSpec;
use behaviour::ValueType as T;
use kernel::topics::visual::{self, MADE, MAKING, Outcome, VISUALS, Visual};
use kernel::{BoxFut, Error, ErrorKind, Principal, Result};
use runner::{ActionError, Registry};
use serde_json::{Value, json};
use studio::Record;
use studio::attaching::MOST;

use crate::Topics;

impl Topics {
    /// Refuses a visual of a page of no project where the page carries as many attachments as a record may, said
    /// before anything is kept or applied.
    pub(crate) async fn room_for_a_visual(&self, page: &Record, by: &Principal) -> Result<()> {
        if self.studio.records.attachments(&page.id, by).await?.len() >= MOST {
            return Err(Error::invalid(format!(
                "a visual of a page of no project is kept as an attachment of the page, and this one carries {MOST}, \
                 the most a page carries: take one away first"
            )));
        }
        Ok(())
    }

    /// How a visual of a page of no project came out made, with `page`, the HTML its agent answered with: attached
    /// to the page, and the visual made to name what it is kept as. What it was kept as before goes to the Trash.
    pub async fn made_attached(
        &self,
        named: &str,
        id: &str,
        outcome: Outcome,
        page: &str,
        by: &Principal,
    ) -> Result<Value> {
        let found = self.page(named, by).await?;
        let Some(one) = visual::visuals_of(found.data.get(VISUALS)).into_iter().find(|one| one.id == id)
        else {
            return self.came_out(&found.id, id, outcome, by).await;
        };
        // An outcome to an asking since replaced, or of one no longer being made, attaches nothing.
        let asked_at = outcome.asked_at.unwrap_or(one.at);
        if one.status != MAKING || asked_at != one.at {
            // Asked again after a stop that came once it was said made: what it was kept as before may not have
            // gone to the Trash yet, and goes now.
            if one.status == MADE && asked_at == one.at && one.attached.is_some() {
                self.earlier_gone(&found.id, &one, by).await?;
            }
            return self.came_out(&found.id, id, outcome, by).await;
        }
        let records = &self.studio.records;
        let name = visual::attached_name(&one.file, asked_at);
        let there = records.attachments(&found.id, by).await?.into_iter().find(|kept| kept.name == name);
        let (kept, fresh) = match there {
            Some(kept) => (kept, false),
            None => {
                let bytes = page.as_bytes().to_vec();
                (records.attach(&found.id, (&name, Some("text/html")), bytes, by, None).await?, true)
            }
        };
        let before = one.attached.clone().filter(|before| *before != kept.id);
        let outcome = Outcome { attached: Some(kept.id.clone()), ..outcome };
        let shown = self.came_out(&found.id, id, outcome, by).await?;
        let now = visual::visuals_of(shown["data"].get(VISUALS)).into_iter().find(|one| one.id == id);
        let counted =
            now.as_ref().is_some_and(|now: &Visual| now.attached.as_deref() == Some(kept.id.as_str()));
        // What no visual names any more is taken away: this asking's where it came too late, else the one before.
        let gone = match counted {
            true => before,
            false => fresh.then_some(kept.id),
        };
        if let Some(gone) = gone {
            match records.detach(&found.id, &gone, by, None).await {
                Err(not) if not.kind != ErrorKind::NotFound => return Err(not),
                _ => {}
            }
        }
        Ok(shown)
    }

    /// Takes into the Trash what the visual `one` of the page `page` was attached as for an asking before its own,
    /// by the names its askings are attached under: what a stop left attached that it no longer names.
    async fn earlier_gone(&self, page: &str, one: &Visual, by: &Principal) -> Result<()> {
        let records = &self.studio.records;
        for kept in records.attachments(page, by).await? {
            let ours = one.attached.as_deref() == Some(kept.id.as_str());
            if ours || !visual::attached_before(&one.file, one.at, &kept.name) {
                continue;
            }
            match records.detach(page, &kept.id, by, None).await {
                Err(not) if not.kind != ErrorKind::NotFound => return Err(not),
                _ => {}
            }
        }
        Ok(())
    }

    /// The page of HTML a visual of a page was made as, for its agent to change: the attachment it is kept as, or its
    /// file of the page's project. Nothing where there is none (never made, or taken away by hand).
    pub async fn made_before(&self, named: &str, id: &str, by: &Principal) -> Result<Option<String>> {
        let found = self.page(named, by).await?;
        let one = visual::visuals_of(found.data.get(VISUALS))
            .into_iter()
            .find(|one| one.id == id)
            .ok_or_else(|| Error::not_found(format!("this page has no visual `{id}`")))?;
        let read = match (&one.attached, self.project_of(&found).await?) {
            (Some(attached), _) => match self.studio.records.attachment(attached, by).await {
                Ok((_, path)) => tokio::fs::read(&path).await.ok(),
                Err(not) if not.kind == ErrorKind::NotFound => None,
                Err(not) => return Err(not),
            },
            (None, Some(project)) => self.studio.projects.read_bytes(&project, &one.file).await.ok(),
            (None, None) => None,
        };
        Ok(read.map(|bytes| String::from_utf8_lossy(&bytes).into_owned()))
    }
}

/// What the blueprint that asks an agent for a visual reads the one made before through, for Ask for changes.
pub(crate) fn register(registry: &mut Registry, topics: Topics) {
    let spec = ActionSpec::new(
        "topic.visual.before",
        "Read the page of HTML a visual of a page was made as before: the attachment of its page it is kept as, or \
         its file of the page's project.",
    )
    .required("topic", T::String, "the page, by its id")
    .required("visual", T::String, "which of its visuals, by its id (`v1`, …)")
    .capability("records:read")
    .output("exists", "whether there is one to read")
    .output("content", "the page of HTML, or nothing where there is none");
    registry.add_fn(spec, move |cx, args| -> BoxFut<'static, runner::ActionResult> {
        let topics = topics.clone();
        Box::pin(async move {
            let said = |key: &str| args.get(key).and_then(Value::as_str).unwrap_or_default().to_string();
            let before = topics.made_before(&said("topic"), &said("visual"), cx.principal()).await;
            let before = before.map_err(ActionError::from)?;
            Ok(json!({ "exists": before.is_some(), "content": before.unwrap_or_default() }))
        })
    });
}
