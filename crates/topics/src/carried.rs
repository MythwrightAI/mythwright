//! A library's document moved in the one tree of pages (card 735), as a
//! page of a wiki is moved in Notion: under another page of its library.
//!
//! **A document is where its file is**, so moving it moves its file: renamed
//! on the disk (`projects::Projects::move_file`), with the folder called what
//! it is (its pictures and the pages under it) going with it, so that git
//! and every program that reads the folder see the move, and the bytes are
//! as they were. A document is known by where it is, so its id is its new
//! place's, and everything that was the old id's is carried to it:
//!
//! - what it has of a page beyond its words (summary, icon, cover, its
//!   discussion, followers and visuals), kept beside its file;
//! - what was said on it, and every line of its history, kept under the new
//!   id too as they were (`studio::Collections::carry`), nothing of them
//!   changed or taken away under the old;
//! - links: a link to it by its id (`topic:<id>`) in any page or document,
//!   and a link by where it is (`../guides/install.md`) in a document of its
//!   project, are written to where it is now; and what it links to by where
//!   that is, is written from where it is now. Each such page is written as
//!   any change of it is, by whoever moved it.
//!
//! Its revisions are its file's git history, which follows a file renamed.
//! It moves among the pages of its own library: another library keeps other
//! fields, and a wiki of pages keeps no files. Among those beside it a
//! document stands by its name, so moving it before another changes nothing.

use std::collections::BTreeMap;

use kernel::{Error, Principal, Result, Source};
use serde_json::{Map, Value, json};
use studio::collections::Say;
use studio::documents::{file_of, id_of, path_of};
use studio::{Collection, Record, Store};

use crate::Topics;
use crate::shelf::wiki_of;

impl Topics {
    /// Moves the document `record` of `library` under the page of its library `under` names: its file, the folder
    /// called what it is, and what goes with them. The page as it is now.
    pub(crate) async fn move_shelved(
        &self,
        (library, record): (Collection, Record),
        under: Option<&str>,
        by: &Principal,
    ) -> Result<Value> {
        by.require("records:write")?;
        library.may_change(by)?;
        let elsewhere = || {
            Error::invalid(format!(
                "`{}` is a document of `{}`'s library `{}`, and goes under a page of that library alone: `{}`, one of \
                 its folders or one of its documents. Its place is its file's, which another library or a wiki of \
                 pages does not keep",
                title_of(&record),
                library.project,
                library.name,
                wiki_of(&library)
            ))
        };
        let target = match under {
            Some(under) => self.shelved(under, by).await?.ok_or_else(elsewhere)?,
            None => return Err(elsewhere()),
        };
        if wiki_of(target.library()) != wiki_of(&library) {
            return Err(elsewhere());
        }
        let path = path_of(&library, &record.id).ok_or_else(elsewhere)?;
        let dir = target.holds_in();
        if !dir.is_empty() && library.field("path").is_none() {
            return Err(Error::invalid(format!(
                "`{}`'s library `{}` keeps no `path` of its documents, so they are all at its top",
                library.project, library.name
            )));
        }
        let name = path.rsplit('/').next().unwrap_or(&path);
        let to = if dir.is_empty() { name.to_string() } else { format!("{dir}/{name}") };
        if to == path {
            return self.read(&record.id, by).await.map(|read| read["page"].clone());
        }
        let stem = stem_of(&path);
        if dir == stem || dir.starts_with(&format!("{stem}/")) {
            return Err(Error::invalid(format!(
                "`{}` cannot go under itself, or under a page under it",
                title_of(&record)
            )));
        }
        let documents = self.studio.collections.records(&library).await?;
        let paths: Vec<String> = documents.iter().filter_map(|one| path_of(&library, &one.id)).collect();
        if paths.contains(&to) {
            return Err(Error::conflict(format!(
                "there is a document `{to}` there already: rename one of the two first"
            )));
        }
        let to_stem = stem_of(&to).to_string();
        // The document, then each in the folder called what it is, which go with it.
        let mut moved = vec![(path.clone(), to.clone())];
        for one in &paths {
            if let Some(rest) = one.strip_prefix(&format!("{stem}/")) {
                moved.push((one.clone(), format!("{to_stem}/{rest}")));
            }
        }
        let _turn = self.studio.collections.changing(&record.id).await;
        let project = &library.project;
        let projects = &self.studio.projects;
        projects.move_file(project, &file_of(&library, &path), &file_of(&library, &to), by).await?;
        let folder = file_of(&library, stem);
        if projects.stat(project, &folder).await.is_ok_and(|entry| entry.dir) {
            projects.move_file(project, &folder, &file_of(&library, &to_stem), by).await?;
        }
        let ids: Vec<(String, String)> =
            moved.iter().map(|(was, is)| (id_of(&library, was), id_of(&library, is))).collect();
        let source = Source::actor(by.actor()).taking(library.reads.as_deref());
        let said = ids
            .iter()
            .zip(&moved)
            .map(|((was, is), (from, to))| {
                let data = json!({
                    "record": is, "was": was, "title": title_of(&record), "project": project,
                    "library": library.name, "from": file_of(&library, from), "file": file_of(&library, to),
                    "by": by.actor(),
                });
                Say::new("document.moved", (source.clone(), data))
            })
            .collect();
        self.studio.collections.carry(&library, ids.clone(), said).await?;
        let files: BTreeMap<String, String> =
            moved.iter().map(|(was, is)| (file_of(&library, was), file_of(&library, is))).collect();
        self.relinked(&library, &ids, &files, by).await?;
        let (_, now) = self.studio.collections.record(&id_of(&library, &to)).await?;
        Ok(crate::shelf::shown(&library, &now, true))
    }

    /// Writes every link to what moved (`ids`, each was and is; `files`, where each file was and is from the top of
    /// its project) to where it is now: by id in every page and document whoever moved it may change, by where it is
    /// in each document of its project; and each link of what moved by where it leads, from where it is now.
    async fn relinked(
        &self,
        library: &Collection,
        ids: &[(String, String)],
        files: &BTreeMap<String, String>,
        by: &Principal,
    ) -> Result<()> {
        let mut tables: Vec<Collection> = self
            .studio
            .collections
            .get(kernel::place::FACTORY, kernel::topics::TOPICS)
            .await
            .into_iter()
            .collect();
        tables.extend(self.libraries(by).await?);
        for table in tables {
            let same = table.store == Store::Documents && table.project == library.project;
            for (id, _, cells) in self.studio.collections.cells(&table, &["body", "summary"]).await? {
                // Where this document is, and was before the move, from the top of its project.
                let place = if table.store == Store::Documents { path_of(&table, &id) } else { None };
                let at = place.map(|place| file_of(&table, &place));
                let was =
                    at.as_ref().map(|at| files.iter().find(|(_, is)| *is == at).map_or(at, |(was, _)| was));
                let mut fields = Map::new();
                for field in ["body", "summary"] {
                    let Some(text) = cells.get(field).and_then(Value::as_str) else { continue };
                    let mut now = by_id(text, ids);
                    if same && let (Some(at), Some(was)) = (&at, &was) {
                        now = by_place(&now, (was, at), files);
                    }
                    if now != text {
                        fields.insert(field.to_string(), json!(now));
                    }
                }
                if fields.is_empty() || table.may_change(by).is_err() {
                    continue;
                }
                if let studio::records::Checking::Change(checked) =
                    self.studio.records.checked(&id, fields, by).await?
                {
                    self.studio.records.write(*checked, by, None).await?;
                }
            }
        }
        Ok(())
    }
}

fn title_of(record: &Record) -> String {
    record.data.get("title").and_then(Value::as_str).unwrap_or(&record.id).to_string()
}

/// A document's place without its ending: the folder called what it is.
fn stem_of(path: &str) -> &str {
    path.strip_suffix(studio::documents::ENDING).unwrap_or(path)
}

/// `text` with each link to a page by id that moved (`topic:<was>`, or one of its replies) leading to its new id.
fn by_id(text: &str, ids: &[(String, String)]) -> String {
    let mut now = text.to_string();
    for (was, is) in ids {
        let (was, is) = (kernel::topics::address_of(was, None), kernel::topics::address_of(is, None));
        for end in [")", "#", " "] {
            now = now.replace(&format!("]({was}{end}"), &format!("]({is}{end}"));
        }
    }
    now
}

/// `text`, the words of the document now at `at` that was at `was` (each from the top of its project), with each link
/// by where it leads written from where it is now to where that is now (`files`: each file that moved, was and is).
fn by_place(text: &str, (was, at): (&String, &String), files: &BTreeMap<String, String>) -> String {
    let mut now = text.to_string();
    for dest in studio::pages::links(text) {
        let end = dest.find(['#', '?']).unwrap_or(dest.len());
        let (link, rest) = dest.split_at(end);
        let Some(led) = joined(folder_of(was), link) else { continue };
        let moved = files
            .iter()
            .find_map(|(from, to)| match led.strip_prefix(from.as_str()) {
                Some("") => Some(to.clone()),
                Some(more) if more.starts_with('/') => Some(format!("{to}{more}")),
                _ => None,
            })
            .or_else(|| {
                // A file in the folder called what a moved document is, which went with it.
                files.iter().find_map(|(from, to)| {
                    let (from, to) = (stem_of(from), stem_of(to));
                    led.strip_prefix(&format!("{from}/")).map(|more| format!("{to}/{more}"))
                })
            })
            .unwrap_or_else(|| led.clone());
        // A link of a document that stayed, to a file that stayed, is as it was written.
        if was == at && moved == led {
            continue;
        }
        let written = format!("{}{rest}", relative(folder_of(at), &moved));
        if written != dest {
            for close in [")", " "] {
                now = now.replace(&format!("]({dest}{close}"), &format!("]({written}{close}"));
            }
        }
    }
    now
}

/// The folder a file is in (`a/b.md` is in `a`).
fn folder_of(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(dir, _)| dir)
}

/// Where a link written in a file of the folder `dir` leads, from the top of the project: nothing for an address
/// elsewhere, one from the top of a site (`/…`), or one that goes above the project.
fn joined(dir: &str, link: &str) -> Option<String> {
    if link.is_empty() || link.starts_with('/') || link.contains(':') {
        return None;
    }
    let mut parts: Vec<&str> = dir.split('/').filter(|part| !part.is_empty()).collect();
    for part in link.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            part => parts.push(part),
        }
    }
    Some(parts.join("/"))
}

/// How a file of the folder `dir` links to `to` (both from the top of the project): `../guides/install.md`.
fn relative(dir: &str, to: &str) -> String {
    let from: Vec<&str> = dir.split('/').filter(|part| !part.is_empty()).collect();
    let to: Vec<&str> = to.split('/').collect();
    let common = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    let mut parts: Vec<&str> = vec![".."; from.len() - common];
    parts.extend(&to[common..]);
    parts.join("/")
}
