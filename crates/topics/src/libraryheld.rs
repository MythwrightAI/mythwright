//! A project's library placed among the pages (card 1474; the owner, 2026-12-14: "can we make it so project libraries
//! are linkable in the pages section though?").
//!
//! A library is listed beside the wikis, after them, until somebody places it: dragged under a page in the Pages panel,
//! `page move <library> --under <page>`, or put before a page there. It is then an entry of the tree that stands for
//! the library, under that page among its pages, and listed nowhere else. Nothing of the library moves, and nothing is
//! copied: the page it is under keeps where it stands (`kernel::topics::libraries::LIBRARIES`), so that one write of
//! the tree places it, a page given back from the Trash holds it again, and a page gone for good lets it go back to
//! the libraries. Its id is its project's and its own, so a project renamed or its folder moved keeps it where it is.
//!
//! A library is placed under a page of any owner: it is its project's wherever it stands, and placing it changes no
//! owner and lets nobody in. Whoever may not read the page it is under finds it with the libraries, as before.

use std::collections::BTreeMap;

use kernel::topics::libraries::{Held, LIBRARIES, held_in, held_of};
use kernel::topics::{Line, Tree};
use kernel::{Error, Principal, Result};
use serde_json::{Value, json};
use studio::{Collection, Record};

use crate::Topics;
use crate::shelf::{Shelved, wiki_of};
use crate::tree::{ARRANGING, Change, Page, last_of, no_part_above};

/// Where a library placed among the pages stands: the page it is under, by its id, and where among the pages there.
#[derive(Clone, Debug)]
pub(crate) struct Standing {
    pub holder: String,
    pub position: f64,
}

/// Which page holds each library, of the pages each with what it says it holds, in the order the pages stand: the
/// first that says it holds a library holds it.
fn held_by(mut said: Vec<(String, f64, Vec<Held>)>) -> BTreeMap<String, Standing> {
    said.sort_by(|a, b| a.1.total_cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
    let mut held = BTreeMap::new();
    for (holder, _, libraries) in said {
        for one in libraries {
            held.entry(one.library)
                .or_insert_with(|| Standing { holder: holder.clone(), position: one.position });
        }
    }
    held
}

/// Which page holds each library, as the tree reads the pages.
pub(crate) fn holders(pages: &[Page]) -> BTreeMap<String, Standing> {
    held_by(
        pages
            .iter()
            .map(|page| (page.id.clone(), page.position, held_of(page.cells.get(LIBRARIES))))
            .collect(),
    )
}

/// Which page holds each library, of the pages a reader is listed.
pub(crate) fn listed_holders<'a>(records: impl Iterator<Item = &'a Record>) -> BTreeMap<String, Standing> {
    held_by(records.map(|record| (record.id.clone(), record.position, held_in(&record.data))).collect())
}

/// The tree's lines with each library placed among them, under the page that holds it and of that page's owner, so
/// that a page lands before one as before any page there.
pub(crate) fn with_held(lines: &mut Vec<Line>, held: &BTreeMap<String, Standing>) {
    for (library, standing) in held {
        let Some(owner) = lines.iter().find(|line| line.id == standing.holder).map(|line| line.owner.clone())
        else {
            continue;
        };
        lines.push(Line {
            id: library.clone(),
            parent: Some(standing.holder.clone()),
            position: standing.position,
            owner,
            home: None,
        });
    }
}

/// Says that `holder` holds `library` at `position` now, or holds it no longer (nothing).
pub(crate) fn hold(
    changes: &mut BTreeMap<String, Change>,
    pages: &[Page],
    holder: &str,
    library: &str,
    position: Option<f64>,
) {
    let change = changes.entry(holder.to_string()).or_default();
    let mut held = change.libraries.take().unwrap_or_else(|| {
        pages
            .iter()
            .find(|page| page.id == holder)
            .map(|page| held_of(page.cells.get(LIBRARIES)))
            .unwrap_or_default()
    });
    held.retain(|one| one.library != library);
    if let Some(position) = position {
        held.push(Held { library: library.to_string(), position });
    }
    change.libraries = Some(held);
    change.said.push(json!({ "placed": library, "holds": position.is_some(), "position": position }));
}

/// Where each page and library a landing puts lands: a page's own `position`, and a library's kept by the page it is
/// under.
pub(crate) fn stand(
    changes: &mut BTreeMap<String, Change>,
    pages: &[Page],
    held: &BTreeMap<String, Standing>,
    positions: Vec<(String, f64)>,
) {
    for (id, position) in positions {
        match held.get(&id) {
            Some(standing) => hold(changes, pages, &standing.holder, &id, Some(position)),
            None => changes.entry(id).or_default().position = Some(position),
        }
    }
}

impl Topics {
    /// The page a page moved goes before (`before`): a page of a wiki, or a library placed among the pages, by its id.
    pub(crate) async fn before_said(&self, before: &str, by: &Principal) -> Result<String> {
        match self.shelved(before, by).await? {
            Some(Shelved::Library(library)) => Ok(wiki_of(&library)),
            Some(other) => {
                Err(other.refused("carried elsewhere in the tree, nor is anything carried into it"))
            }
            None => {
                let found = self.find(before, by).await?;
                crate::tree::not_moved_part(&found)?;
                Ok(found.id)
            }
        }
    }

    /// Places `library` among the pages: under the page `under` names, before what `before` names or at the end of
    /// the pages there; or, with nothing under, back with the libraries at the end of the panel. One write of the
    /// pages it is taken from and put under, each said as `topic.library.placed`; where it is already, nothing.
    pub(crate) async fn move_library(
        &self,
        library: &Collection,
        under: Option<&str>,
        before: Option<&str>,
        by: &Principal,
    ) -> Result<Value> {
        let table = self.arranged_by(by).await?;
        let id = wiki_of(library);
        let under = match under {
            Some(under) => {
                if let Some(shelved) = self.shelved(under, by).await? {
                    return Err(shelved
                        .refused("where a library is placed: a library is placed under a page of a wiki"));
                }
                let found = self.find(under, by).await?;
                no_part_above(&found)?;
                Some(found.id)
            }
            None => None,
        };
        let before = match (&under, before) {
            (Some(_), Some(before)) => Some(self.before_said(before, by).await?),
            _ => None,
        };
        let _turn = self.studio.collections.changing(ARRANGING).await;
        let (pages, mut lines) = self.pages(&table).await?;
        let held = holders(&pages);
        let was = held.get(&id).cloned();
        let mut changes: BTreeMap<String, Change> = BTreeMap::new();
        let Some(under) = under else {
            // Back with the libraries, where it is listed by its project.
            let Some(was) = was else { return self.library_line(library, None, by).await };
            hold(&mut changes, &pages, &was.holder, &id, None);
            self.write(&table, changes, Vec::new(), by).await?;
            return self.library_line(library, None, by).await;
        };
        with_held(&mut lines, &held);
        // Its line is of the owner of the page it goes under, whose it becomes nothing of.
        let owner = lines.iter().find(|line| line.id == under).and_then(|line| line.owner.clone());
        let end = last_of(&lines) + 1.0;
        match lines.iter_mut().find(|line| line.id == id) {
            Some(line) => line.owner = owner,
            None => lines.push(Line { id: id.clone(), parent: None, position: end, owner, home: None }),
        }
        let tree = Tree::read(&lines);
        let landed = kernel::topics::landing(&tree, &id, Some(&under), before.as_deref())
            .map_err(|refused| self.refused(refused, &pages, (&id, Some(&under), before.as_deref())))?;
        if landed.stays {
            return self.library_line(library, was, by).await;
        }
        let mut to = None;
        let others: Vec<(String, f64)> = landed
            .positions
            .into_iter()
            .filter(|(one, position)| match *one == id {
                true => {
                    to = Some(*position);
                    false
                }
                false => true,
            })
            .collect();
        stand(&mut changes, &pages, &held, others);
        let position = to.ok_or_else(|| Error::invalid(format!("`{id}` found no place under `{under}`")))?;
        if let Some(was) = &was
            && was.holder != under
        {
            hold(&mut changes, &pages, &was.holder, &id, None);
        }
        hold(&mut changes, &pages, &under, &id, Some(position));
        self.write(&table, changes, Vec::new(), by).await?;
        self.library_line(library, Some(Standing { holder: under, position }), by).await
    }

    /// A library as the pages list it, where it stands among them: under the page that holds it, or with the
    /// libraries.
    async fn library_line(
        &self,
        library: &Collection,
        standing: Option<Standing>,
        by: &Principal,
    ) -> Result<Value> {
        let mut line = self.library_page(library, by).await?;
        if let Some(standing) = standing {
            line["data"]["parent"] = json!(standing.holder);
            line["position"] = json!(standing.position);
        }
        Ok(line)
    }
}

/// Each library of `pages` (as the pages are listed) placed among them: under the page that holds it, where it stands
/// there, and no longer with the libraries.
pub(crate) fn place_listed(pages: &mut [Value], held: &BTreeMap<String, Standing>) {
    for page in pages.iter_mut().filter(|page| page["data"]["kind"] == "library") {
        let Some(standing) = page["id"].as_str().and_then(|id| held.get(id)) else { continue };
        page["data"]["parent"] = json!(standing.holder);
        page["position"] = json!(standing.position);
    }
}
