//! What of a record's fields is asked of where its collection is kept:
//! that a `record` field names a collection there is, that its writer
//! may read what it names, and that what it names is there. What a
//! field is, and whether a value fits it, is `typed::fields`, offered
//! here under the names it had.

use kernel::{Error, Result};
use rusqlite::params;
use serde_json::{Map, Value};

pub use ::typed::fields::*;

use crate::collections::{Collection, Collections, Store};

/// What giving a whole row takes, including the scopes given by an omitted list.
pub(crate) fn may_give(
    collection: &Collection,
    data: &Map<String, Value>,
    by: &kernel::Principal,
) -> Result<()> {
    let given = data.iter().filter(|(_, value)| {
        !value.is_null() && value.as_str() != Some("") && !value.as_array().is_some_and(Vec::is_empty)
    });
    may_set(collection, data, given.map(|(name, value)| (name.as_str(), value, None)), by)
}

impl Collections {
    /// Says that each collection a `record` field of `name` is to point at
    /// is there: one the project already has, or `name` itself. This is
    /// asked when the collection is declared, so that a mistake is found
    /// when its behaviour is applied and not at the first record.
    pub(crate) async fn pointing(&self, project: &str, name: &str, fields: &[Field]) -> Result<()> {
        for field in fields {
            if let Some(of) = field.points_at()
                && of != name
                && self.find(project, of).await?.is_none()
            {
                return Err(Error::invalid(format!(
                    "the field `{}` of `{name}` names records of `{of}`, and the project `{project}` has no collection called `{of}`; declare `{of}` first, in a step before this one",
                    field.name
                )));
            }
        }
        Ok(())
    }

    /// Refuses unless `by` may read each collection a record is newly
    /// named of: naming a record takes being able to read it. What a
    /// record names is shown with it and followed by whatever reads it,
    /// with that reader's authority, so somebody who may not read a table
    /// could otherwise have its records read for them by naming them; and
    /// being told whether an id is one of its records is reading it. So
    /// it is asked before [`Collections::pointed`], and answers the same
    /// whether or not there is such a record. `was` is what each changed
    /// cell held, for a record that is there: a cell that was not changed,
    /// or names only what it already named, asks nothing, so a row that
    /// names something its writer cannot read can still be changed by
    /// them in its other cells. A field of pages asks it of each page it
    /// newly names ([`Collections::may_name_page`]).
    pub async fn may_name(
        &self,
        collection: &Collection,
        data: &Map<String, Value>,
        was: Option<&Map<String, Value>>,
        by: &kernel::Principal,
    ) -> Result<()> {
        for field in &collection.fields {
            if !field.names_pages() && field.points_at().is_none() {
                continue;
            }
            let before = match was {
                None => Vec::new(),
                Some(was) => match was.get(&field.name) {
                    Some(held) => field.named(held),
                    None => continue,
                },
            };
            let now = data.get(&field.name).map(|value| field.named(value)).unwrap_or_default();
            if now.iter().all(|id| before.contains(id)) {
                continue;
            }
            let Some(of) = field.points_at() else {
                for id in now.iter().filter(|id| !before.contains(id)) {
                    self.may_name_page(&field.name, &collection.name, id, by).await?;
                }
                continue;
            };
            // A card may wait on a card of another board that whoever names it may read (card 1079).
            if field.depends && collection.name == crate::board::BOARD {
                // As a command line writes them too, between commas, which the write reads as a list after this.
                let ids =
                    now.iter().flat_map(|said| said.split(',')).map(str::trim).filter(|id| !id.is_empty());
                for id in ids.filter(|id| !before.iter().any(|was| was == id)) {
                    if !self.has(&collection.project, of, id).await? {
                        self.may_name_elsewhere((collection, field, of), id, by).await?;
                    }
                }
            }
            let Some(named) = self.find(&collection.project, of).await? else { continue };
            named.may_read(by).map_err(|refused| {
                Error::denied(format!(
                    "the `{}` of `{}` names a record of `{of}`, and naming one takes being able to read it: {}",
                    field.name, collection.name, refused.message
                ))
            })?;
            // A row held to a place they do not open is refused as one that is not there.
            if named.held_by_place(by) {
                for id in now.iter().filter(|id| !before.contains(id)) {
                    if self.row_for(&named, id, by).await?.is_none() {
                        return Err(self.not_there(collection, field, of, id).await?);
                    }
                }
            }
        }
        Ok(())
    }

    /// Refuses unless `id` is a card of a board `by` may read, or is no
    /// record at all (which [`Collections::pointed`] refuses): one they may
    /// not read is refused in the very words of one that is not there,
    /// since being told which is reading it.
    async fn may_name_elsewhere(
        &self,
        (collection, field, of): (&Collection, &Field, &str),
        id: &str,
        by: &kernel::Principal,
    ) -> Result<()> {
        let Ok((theirs, card)) = self.record(id).await else { return Ok(()) };
        let readable = by.require("board:read").is_ok()
            && theirs.name == crate::board::BOARD
            && theirs.may_read_row(id, &card.data, by).is_ok();
        match readable {
            true => Ok(()),
            false => Err(self.not_there(collection, field, of, id).await?),
        }
    }

    /// What naming `id` in `field` of `collection`, which names records of
    /// `of`, is refused with where there is no such record.
    pub(crate) async fn not_there(
        &self,
        collection: &Collection,
        field: &Field,
        of: &str,
        id: &str,
    ) -> Result<Error> {
        let store = self.find(&collection.project, of).await?.map(|named| named.store);
        Ok(Error::invalid(format!(
            "`{id}` is not a record of `{of}`, which is what the `{}` of `{}` names. Give the id of one that is there, {}, or leave it empty",
            field.name,
            collection.name,
            written(&collection.project, of, store)
        )))
    }

    /// Refuses unless `id` is a page `by` may read: a page of a wiki, or a
    /// library's document not kept from them. A page that is not there and
    /// one kept from them are refused in the same words, since being told
    /// which is reading it.
    async fn may_name_page(&self, field: &str, table: &str, id: &str, by: &kernel::Principal) -> Result<()> {
        let refused = || {
            Error::denied(format!(
                "the `{field}` of `{table}` names pages, and `{id}` is no page {} may read: name one by its id, \
                 as `mw page list` prints it",
                by.name
            ))
        };
        by.require("records:read").map_err(|_| refused())?;
        let (of, page) = self.record(id).await.map_err(|_| refused())?;
        let wiki = kernel::place::is_factory(&of.project) && of.name == kernel::topics::TOPICS;
        if !wiki && of.store != Store::Documents {
            return Err(refused());
        }
        of.may_read_row(id, &page.data, by).map_err(|_| refused())?;
        if of.store == Store::Documents {
            by.require("projects:read").map_err(|_| refused())?;
            let path = crate::documents::path_of(&of, id).ok_or_else(refused)?;
            let file = crate::documents::file_of(&of, &path);
            self.projects().may_read_path(&of.project, &file, by).await.map_err(|_| refused())?;
        }
        Ok(())
    }

    /// Says that every record `data` newly points at is there. `kept` is
    /// the id of the record being written back, for one that exists: a
    /// field that names what it already named is left as it is, because
    /// the record it named may have been taken away since, and that must
    /// not stop the one that named it from being moved or changed.
    pub async fn pointed(
        &self,
        collection: &Collection,
        data: &Map<String, Value>,
        kept: Option<&str>,
    ) -> Result<()> {
        let mut before: Option<Map<String, Value>> = None;
        for field in &collection.fields {
            let Some(of) = field.points_at() else { continue };
            for id in data.get(&field.name).map(|value| field.named(value)).unwrap_or_default() {
                if self.has(&collection.project, of, id).await? {
                    continue;
                }
                // A card of another board a card waits on, there now (`may_name_elsewhere` asked who may).
                if field.depends
                    && collection.name == crate::board::BOARD
                    && self.record(id).await.is_ok_and(|(of, _)| of.name == crate::board::BOARD)
                {
                    continue;
                }
                if let Some(kept) = kept {
                    if before.is_none() {
                        let was = self.record_of(collection, kept).await?;
                        before = Some(was.map(|one| one.data).unwrap_or_default());
                    }
                    let named = before.as_ref().and_then(|was| was.get(&field.name));
                    if named.is_some_and(|was| field.named(was).contains(&id)) {
                        continue;
                    }
                }
                return Err(self.not_there(collection, field, of, id).await?);
            }
        }
        Ok(())
    }

    /// Whether a project's collection has a record with this id.
    async fn has(&self, project: &str, name: &str, id: &str) -> Result<bool> {
        let Some(collection) = self.find(project, name).await? else { return Ok(false) };
        if collection.store != Store::Local {
            return Ok(self.records(&collection).await?.iter().any(|record| record.id == id));
        }
        let (project, name, id) = (project.to_string(), name.to_string(), id.to_string());
        self.rows(&project)
            .db()
            .call(move |connection| {
                connection
                    .prepare_cached(
                        "SELECT 1 FROM records WHERE id = ?1 AND project = ?2 AND collection = ?3",
                    )?
                    .exists(params![id, project, name])
            })
            .await
    }
}
