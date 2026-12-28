//! A channel's documents as somebody may see them, and what an agent
//! asked there is told of them; and what is attached to the card an
//! agent's turn is about, which it is told the same way.
//!
//! The list is the channel's (`talk::docs`), kept as what each entry is
//! said as and nothing more. What an entry names is looked at here, as
//! whoever is shown it may read it: a library's record as its library
//! lets them read records, and a project's file as reading that project's
//! files lets them, links followed. An entry is never left out: one that
//! names nothing now is said to be gone, and one whoever looks may not
//! read is said to be kept from them, with nothing of it shown but what
//! the entry itself says. What an entry says names its project, so one of a
//! project whoever looks does not open is said to be kept and no more
//! (decision 0012): neither which, nor whether it is there, and what it is
//! listed as in its place (`Kept::listed`). Whoever adds one is held to
//! reading it, there and then ([`Agents::may_add_doc`]), and one is taken
//! away only by what it is listed as to whoever asks ([`Agents::remove_doc`]).
//!
//! An agent asked something in a channel that keeps documents is told,
//! in a few lines of what it is told ahead of every prompt, each one it
//! may read by what it is called and where it is, with the command that
//! reads it: titles and places only, never a word of what is in them. One
//! it may not read is not told at all.

use kernel::{Error, Principal, Result};
use serde::Serialize;
use studio::docs::{Doc, Kept};
use studio::documents;

use crate::{Agents, prompts};

/// An entry of a channel's documents, as somebody may see it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Seen {
    /// What it is said as, which is how it is taken away: to somebody who
    /// does not open its project, what it is listed as, which names nothing.
    pub doc: String,
    /// `record`, `file` or `table`.
    pub kind: &'static str,
    /// The project whose it is, where whoever looks opens it: of a file
    /// always, of a record where it was found.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
    /// Its file, from the top of its project, where it may be read; of a
    /// table, its name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// What it is called, where it may be read: a document by its title,
    /// a file by its name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// `there`; `gone`, where it names nothing now; or `kept`, where
    /// whoever looks may not read it.
    pub state: &'static str,
    /// Who added it, as an actor, and when.
    pub by: String,
    pub added: i64,
}

/// Where a document is, read as somebody may read it.
enum Found {
    There {
        project: String,
        path: String,
        title: String,
    },
    Gone,
    Kept(Error),
    /// Of a project whoever looks does not open: whether it is there is not looked at.
    Unopened,
}

impl Agents {
    /// Whether `id`, a record's that is not there, may be said to `by`: it begins with its project's name, so it is
    /// said to somebody who opens every project, or each there is whose record it could have been, where a library of
    /// one of those would hold it. The project it was of may be gone too, and one they open begin the same (`a-b` and
    /// `a`), so where no library takes it as its own it is kept: also where it was a library of theirs that went.
    async fn may_be_named(&self, id: &str, by: &Principal) -> bool {
        if by.opens == kernel::Opens::Every {
            return true;
        }
        let studio = &self.inner.studio;
        let projects = studio.projects.list().await.unwrap_or_default();
        let whose: Vec<_> =
            projects.iter().filter(|project| id.starts_with(&format!("{}-", project.id))).collect();
        if !whose.iter().all(|project| by.opens(&project.id)) {
            return false;
        }
        for project in whose {
            let tables = studio.collections.list(Some(&project.id)).await.unwrap_or_default();
            let mut libraries = tables.iter().filter(|table| table.store == studio::Store::Documents);
            if libraries.any(|library| documents::path_of(library, id).is_some()) {
                return true;
            }
        }
        false
    }

    /// What `doc` names, as `by` may read it.
    async fn look_at(&self, doc: &Doc, by: &Principal) -> Found {
        let studio = &self.inner.studio;
        match doc {
            Doc::File { project, .. } | Doc::Table { project, .. } if !by.opens(project) => Found::Unopened,
            Doc::Record(id) => {
                let Ok((collection, record)) = studio.collections.record(id).await else {
                    return if self.may_be_named(id, by).await { Found::Gone } else { Found::Unopened };
                };
                if !by.opens(&collection.project) {
                    return Found::Unopened;
                }
                let Some(path) = documents::path_of(&collection, id)
                    .filter(|_| collection.store == studio::Store::Documents)
                else {
                    return Found::Gone;
                };
                if let Err(why) = collection.may_read(by) {
                    return Found::Kept(why);
                }
                let title =
                    record.data.get("title").and_then(|title| title.as_str()).unwrap_or(id).to_string();
                Found::There {
                    project: collection.project.clone(),
                    path: documents::file_of(&collection, &path),
                    title,
                }
            }
            // A table as reading its rows asks (card 1105): one kept from whoever looks is said to be kept from them.
            Doc::Table { project, name } => match studio.records.readable_table(project, name, by).await {
                Ok(table) => {
                    Found::There { project: table.project, path: table.name.clone(), title: table.name }
                }
                Err(why) if why.kind == kernel::ErrorKind::NotFound => Found::Gone,
                Err(why) => Found::Kept(why),
            },
            Doc::File { project, path } => {
                if let Err(why) = by.require("projects:read") {
                    return Found::Kept(why);
                }
                let Some(root) = studio.projects.dir_of(project) else { return Found::Gone };
                if let Err(why) = studio.projects.may_read_path(project, path, by).await {
                    return Found::Kept(why);
                }
                if !root.join(path).is_file() {
                    return Found::Gone;
                }
                let title = path.rsplit('/').next().unwrap_or(path).to_string();
                Found::There { project: project.clone(), path: path.clone(), title }
            }
        }
    }

    /// The entries of a channel's documents as `by` may see them, in the
    /// order they were kept.
    pub async fn docs_seen(&self, kept: Vec<Kept>, by: &Principal) -> Vec<Seen> {
        let mut seen = Vec::with_capacity(kept.len());
        for entry in kept {
            let named = Doc::parse(&entry.doc).ok();
            let kind = match named {
                Some(Doc::File { .. }) => "file",
                Some(Doc::Table { .. }) => "table",
                _ => "record",
            };
            let mut one = Seen {
                doc: entry.doc,
                kind,
                project: None,
                path: None,
                title: None,
                state: "gone",
                by: entry.by,
                added: entry.added,
            };
            match &named {
                Some(Doc::File { project, path }) => {
                    (one.project, one.path) = (Some(project.clone()), Some(path.clone()))
                }
                Some(Doc::Table { project, name }) => {
                    (one.project, one.path) = (Some(project.clone()), Some(name.clone()))
                }
                _ => {}
            }
            match named {
                None => {}
                Some(doc) => match self.look_at(&doc, by).await {
                    Found::There { project, path, title } => {
                        (one.project, one.path, one.title, one.state) =
                            (Some(project), Some(path), Some(title), "there");
                    }
                    Found::Gone => one.state = "gone",
                    Found::Kept(_) => one.state = "kept",
                    Found::Unopened => {
                        (one.project, one.path, one.state) = (None, None, "kept");
                        one.doc = entry.listed;
                    }
                },
            }
            seen.push(one);
        }
        seen
    }

    /// Takes away the entry of a channel's documents that is listed to `by`
    /// as `said` ([`Seen::doc`]), whether it names anything now or not.
    /// Whether one was: anything else takes nothing away, so that a name
    /// guessed right by somebody who is shown no name answers as one guessed
    /// wrong.
    pub async fn remove_doc(
        &self,
        reader: &studio::Reader,
        channel: &str,
        said: &str,
        by: &Principal,
    ) -> Result<bool> {
        let channels = &self.inner.studio.channels;
        let seen = self.docs_seen(channels.docs(reader, channel).await?, by).await;
        let listed = seen.into_iter().map(|one| one.doc).find(|doc| doc == said.trim());
        // Asked with no entry's name too, which takes nothing away: what refuses a change of the channel itself, as its
        // being archived does, then refuses a wrong guess as it does a right one.
        channels.remove_doc(reader, channel, &listed.unwrap_or_default(), by).await
    }

    /// Refuses `doc` to `by` unless it is there and they may read it:
    /// nobody adds to a channel what they could not read themselves. One of
    /// a project they do not open is refused as one that is not there.
    pub async fn may_add_doc(&self, doc: &Doc, by: &Principal) -> Result<()> {
        match self.look_at(doc, by).await {
            Found::There { .. } => Ok(()),
            Found::Kept(why) => Err(why),
            Found::Gone | Found::Unopened => Err(Error::not_found(match doc {
                Doc::Record(id) => format!("there is no document `{id}` in any library"),
                Doc::File { project, path } => format!("there is no file `{path}` in `{project}`"),
                Doc::Table { project, name } => format!("there is no table `{name}` in `{project}`"),
            })),
        }
    }

    /// What an agent asked something in `channel` is told of it: what it
    /// says it is for, where its managers said (`channel describe`), and
    /// the documents it keeps that the agent may read, each by what it is
    /// called and where it is, with the command that reads it. Nothing
    /// where the channel says neither, or the agent may read none of them.
    pub(crate) async fn docs_told(
        &self,
        channel: Option<&str>,
        agent: &Principal,
        of: Option<&str>,
    ) -> String {
        let Some(channel) = channel else { return String::new() };
        let channels = &self.inner.studio.channels;
        // As the agent reads the channel, which it is asked in.
        let Ok(reader) = channels.may_read(channel, agent).await else { return String::new() };
        let described = match channels.get(&reader, channel).await {
            Ok(found) if !found.topic.trim().is_empty() => {
                format!("\n\n{}", self.told(&prompts::DESCRIBED, of, &[("topic", found.topic.trim())]))
            }
            _ => String::new(),
        };
        let Ok(kept) = channels.docs(&reader, channel).await else { return described };
        let cli = brand::CLI;
        let mut lines = Vec::new();
        for seen in self.docs_seen(kept, agent).await.into_iter().filter(|seen| seen.state == "there") {
            let (title, project, path) = (
                seen.title.unwrap_or_default(),
                seen.project.unwrap_or_default(),
                seen.path.unwrap_or_default(),
            );
            lines.push(match seen.kind {
                "file" => {
                    let with =
                        [("title", title.as_str()), ("path", &path), ("project", &project), ("cli", cli)];
                    self.told(&prompts::DOC_FILE, of, &with)
                }
                "table" => {
                    let with =
                        [("title", title.as_str()), ("table", &path), ("project", &project), ("cli", cli)];
                    self.told(&prompts::DOC_TABLE, of, &with)
                }
                _ => {
                    let with =
                        [("title", title.as_str()), ("doc", &seen.doc), ("project", &project), ("cli", cli)];
                    self.told(&prompts::DOC_RECORD, of, &with)
                }
            });
        }
        match lines.is_empty() {
            true => described,
            false => {
                let kept = self.told(&prompts::KEPT, of, &[("documents", &lines.join("\n"))]);
                format!("{described}\n\n{kept}")
            }
        }
    }
}

impl Agents {
    /// What is attached to a message, as `agent` is told of it: each with
    /// the command that reads it as they may read it, since where it is on
    /// this device means nothing behind a wall or on another. A project's
    /// file posted as that file is read as that project's file is, and one
    /// that is kept from them is said to be, with no command that would be
    /// refused and nothing of where it is (`studio::posted`).
    pub(crate) async fn files_told(&self, attached: &[studio::Attachment], agent: &Principal) -> String {
        let cli = brand::CLI;
        let mut told = String::new();
        for one in attached {
            told.push_str(&format!("\n  attached: {} ({}), ", one.name, one.media));
            told.push_str(&match &one.file {
                Some(file) => match studio::posted::standing(&self.inner.studio, agent, file).await {
                    ("kept", _) => "a file of a project that is kept from you".to_string(),
                    _ => format!(
                        "the file `{}` of `{}` (`{cli} file read {} {}`)",
                        file.path, file.project, file.project, file.path
                    ),
                },
                // A copy is read through this program, as whoever the agent is, wherever it runs.
                None => format!("read with `{cli} attachment {} --out <file>`", one.id),
            });
        }
        told
    }

    /// Whether anybody who can read `channel`, a person or an agent, does
    /// not open the project of a file that `attached` names, and so is not
    /// handed that file: what whoever posts it is told, and never who.
    pub async fn kept_from_some(&self, channel: &str, attached: &[studio::Attachment]) -> bool {
        let projects: std::collections::BTreeSet<&str> =
            attached.iter().filter_map(|one| one.file.as_ref()).map(|file| file.project.as_str()).collect();
        if projects.is_empty() {
            return false;
        }
        let (identity, channels) = (&self.inner.studio.identity, &self.inner.studio.channels);
        let people = identity.accounts().await.unwrap_or_default();
        let slots = self.slots().await.unwrap_or_default();
        let everybody = people.iter().map(|account| identity.principal_of(account));
        for one in everybody.chain(slots.iter().map(|slot| self.principal_of(slot))) {
            if projects.iter().any(|project| !one.opens(project))
                && channels.may_read(channel, &one).await.is_ok()
            {
                return true;
            }
        }
        false
    }

    /// What is attached to the card a turn's conversation is about
    /// (`lane:<card>`, `review:<card>:<seat>` and the rest of
    /// `deciding::spent::CONVERSATIONS`), as the agent may read the card:
    /// each by its name and size with the command that reads it, and
    /// never what is in it. Nothing where the conversation is about no
    /// card, or the card has nothing attached.
    pub(crate) async fn attached_told(&self, thread: &str, agent: &Principal, of: Option<&str>) -> String {
        let Some(card) = deciding::spent::card_in(thread) else { return String::new() };
        // Most cards have nothing attached: that is asked by one look, and
        // the card and who may read it only where something is.
        if !self.inner.studio.collections.any_attached(card).await.unwrap_or(false) {
            return String::new();
        }
        let Ok(attached) = self.inner.studio.records.attachments(card, agent).await else {
            return String::new();
        };
        let cli = brand::CLI;
        let lines: Vec<String> = attached
            .iter()
            .map(|one| {
                let size = match one.size {
                    size if size >= 1024 * 1024 => format!("{:.1} MB", size as f64 / (1024.0 * 1024.0)),
                    size if size >= 1024 => format!("{} KB", size.div_ceil(1024)),
                    size => format!("{size} bytes"),
                };
                let with = [
                    ("name", one.name.as_str()),
                    ("media", &one.media),
                    ("size", &size),
                    ("who", &one.who),
                    ("cli", cli),
                    ("id", &one.id),
                ];
                self.told(&prompts::ATTACHMENT, of, &with)
            })
            .collect();
        match lines.is_empty() {
            true => String::new(),
            false => {
                format!(
                    "\n\n{}",
                    self.told(&prompts::ATTACHED, of, &[("card", card), ("attached", &lines.join("\n"))])
                )
            }
        }
    }
}
