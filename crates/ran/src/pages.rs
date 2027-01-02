//! A page whose blocks are run, read as whoever asks may read it: a
//! topic's (`topic:<id>`, its article) or a document of a project's
//! (`file:<project>:<path>`), with who wrote on it as far as that is kept.

use journal::EventQuery;
use kernel::{Error, Principal, Result};
use serde_json::Value;

use crate::Ran;

/// A page, as far as running its blocks needs it.
pub struct Page {
    pub id: String,
    /// The project it is of, where it is a project's.
    pub project: Option<String>,
    /// Its Markdown as it is kept.
    pub text: String,
    /// Who wrote on it, each as an actor, or nobody known for a change
    /// made outside the factory; nothing where who wrote it is not kept.
    pub writers: Option<Vec<Option<String>>>,
    /// What hearing of a run of it takes, beside reading projects.
    pub takes: Option<String>,
    /// The title of the part it is the row of, where it is a part's row (card 905, B3): nothing is kept under it.
    pub part: Option<String>,
}

impl Page {
    /// Refuses keeping anything under a part's row (card 905, B3), hidden tests or a run: written by the keeper alone
    /// until its project's tree is drawn.
    pub fn not_a_part(&self) -> Result<()> {
        match &self.part {
            None => Ok(()),
            Some(title) => {
                Err(Error::invalid(format!("`{title}`'s page is written once the project's tree is drawn")))
            }
        }
    }
}

/// How many of a project's changes of files are looked through for those of one document.
const LOOKED: usize = 2000;

impl Ran {
    /// The page `id` names, as `by` may read it: a document's only where they open its project, which is refused
    /// otherwise as one that is not there.
    pub(crate) async fn page(&self, id: &str, by: &Principal) -> Result<Page> {
        if let Some(topic) = id.strip_prefix("topic:") {
            let record = self.inner.topics.find(topic, by).await?;
            let read = studio::models::Topic::read(&record.data);
            let project = match kernel::topics::Place::of(&record.data) {
                Some(kernel::topics::Place::Project(project)) => Some(project),
                _ => None,
            };
            let revisions = self.inner.topics.revisions(&record.id, by).await?;
            let writers = std::iter::once(Some(record.created_by.clone()))
                .chain(revisions.iter().map(|revision| revision["by"].as_str().map(str::to_string)))
                .collect();
            return Ok(Page {
                id: format!("topic:{}", record.id),
                project,
                text: read.body,
                writers: Some(writers),
                takes: Some("records:read".into()),
                part: kernel::topics::home_of(&record.data).map(|_| read.title.clone()),
            });
        }
        if let Some((project, path)) = id.strip_prefix("file:").and_then(|rest| rest.split_once(':')) {
            by.require("projects:read")?;
            let projects = &self.inner.studio.projects;
            projects.dir_for(project, by)?;
            projects.may_read_path(project, path, by).await?;
            let text = projects.read(project, path).await?;
            let query = EventQuery {
                topics: "project.file.changed".into(),
                limit: LOOKED,
                newest_first: true,
                ..Default::default()
            };
            let said = self.inner.journal.of(Some(project)).read(query).await?;
            let writers: Vec<Option<String>> = said
                .iter()
                .filter(|event| event.data.get("path").and_then(Value::as_str) == Some(path))
                .map(|event| event.source.actor.clone())
                .collect();
            return Ok(Page {
                id: id.to_string(),
                project: Some(project.to_string()),
                text,
                // A document nobody here is known to have written is not known to be anybody's.
                writers: (!writers.is_empty()).then_some(writers),
                takes: projects.takes_to_read(project, path),
                part: None,
            });
        }
        Err(Error::invalid(format!(
            "`{id}` is not a page whose blocks are run: it is `topic:<id>`, or `file:<project>:<path>` for a document"
        )))
    }
}
