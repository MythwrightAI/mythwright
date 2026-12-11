//! A page's branches (card 1221, the page builder's P7; spec 1246 q8): concepts of a page kept as pages beside it,
//! made from the page or from another of its branches, and one chosen, its text and settings made the page's
//! (`kernel::topics::branch` says what each is).
//!
//! A branch is a row of the topics' table as any page is, so its words are written together in a room of its own
//! (`live`, by its id), its revisions are its own, and it goes to the Trash and comes back as a page does; it goes
//! with its page, and comes back with it. What it is a branch of and its name are the keeper's alone (`own` fields of
//! the model), so no other door makes a page a branch or a branch a page. It is in no tree, listed with no page, found
//! by no title and indexed for no search (`branch::apart`); it is of its page's place, read by whoever reads the page.
//!
//! **Choosing** one is one write of the page, holding its turn, of what the branch says of `branch::CARRIED`, as one
//! revision of the page that names the branch (`revised::choosing`), said as `topic.revised` and `topic.chosen`; the
//! page's room hears the text as any save's. The other branches are kept, or each sent to the Trash, as asked.

use kernel::topics::TOPICS;
use kernel::topics::branch::{self, MOST, OF};
use kernel::{Error, Principal, Result, Source};
use serde_json::{Map, Value, json};
use studio::collections::Say;
use studio::models::Topic;
use studio::records::Checking;
use studio::{Collection, Record};

use crate::{FACTORY, Topics, live, revised, shown};

impl Topics {
    /// A page's branches, and of a branch the page it is of and its name: what a page is read with.
    pub(crate) async fn branches_beside(&self, record: &Record) -> Result<(Vec<Value>, Value)> {
        if record.project != FACTORY {
            return Ok((Vec::new(), Value::Null));
        }
        if let Some(page) = branch::of(&record.data) {
            let title = match self.studio.collections.record(page).await {
                Ok((_, page)) => Topic::read(&page.data).title,
                Err(_) => String::new(),
            };
            let name = branch::name_of(&record.data).unwrap_or_default();
            return Ok((Vec::new(), json!({ "page": { "id": page, "title": title }, "name": name })));
        }
        let table = self.studio.collections.get(FACTORY, TOPICS).await?;
        Ok((self.branches_of(&table, &record.id).await?, Value::Null))
    }

    /// The branches of the page `page`, in the order they were made, each as `branch::listed` hands it.
    async fn branches_of(&self, table: &Collection, page: &str) -> Result<Vec<Value>> {
        let cells = self.studio.collections.cells(table, &[OF, branch::NAME, "title"]).await?;
        Ok(cells
            .iter()
            .filter(|(_, _, cells)| branch::of(cells) == Some(page))
            .map(|(id, _, cells)| branch::listed(id, cells))
            .collect())
    }

    /// The page `named` names, or the page of the branch it names: a page of a wiki, never a part's row nor a library's.
    async fn branched_page(&self, named: &str, by: &Principal) -> Result<(Collection, Record)> {
        if let Some(shelved) = self.shelved(named, by).await? {
            return Err(shelved.refused("branched: a page of a wiki is, a page beside it"));
        }
        let found = self.find(named, by).await?;
        let found = match branch::of(&found.data) {
            Some(page) => self.find(page, by).await?,
            None => found,
        };
        crate::not_a_part(&found)?;
        let table = self.studio.collections.get(FACTORY, TOPICS).await?;
        Ok((table, found))
    }

    /// The branch of `page` that `named` names, by its id or its name.
    async fn branch_named(&self, table: &Collection, page: &Record, named: &str) -> Result<Record> {
        let branches = self.branches_of(table, &page.id).await?;
        let found = branches.iter().find(|one| one["id"] == named).or_else(|| {
            branches.iter().find(|one| branch::same_name(one["name"].as_str().unwrap_or_default(), named))
        });
        let Some(found) = found else {
            let title = Topic::read(&page.data).title;
            return Err(Error::not_found(format!(
                "`{title}` has no branch `{named}`: `{} page branch {} list` lists its branches",
                brand::CLI,
                page.id
            )));
        };
        let id = found["id"].as_str().unwrap_or_default();
        Ok(self.studio.collections.record(id).await?.1)
    }

    /// `{ "page", "branches" }`: the page `named` names (or the page of the branch it names) and its branches.
    pub async fn branches(&self, named: &str, by: &Principal) -> Result<Value> {
        by.require("records:read")?;
        let (table, page) = self.branched_page(named, by).await?;
        let branches = self.branches_of(&table, &page.id).await?;
        Ok(json!({ "page": shown(&page), "branches": branches }))
    }

    /// Makes a branch of the page `named` names, called `name`, a copy of what the page says (or the branch `from`
    /// names) of `branch::CARRIED`: a page beside it, of its place, under no page. Said as `record.created` of the
    /// branch and `topic.branched` of the page, in the write that makes it. `{ "page", "branch" }`.
    pub async fn branch(&self, named: &str, name: &str, from: Option<&str>, by: &Principal) -> Result<Value> {
        by.require("records:write")?;
        let name = branch::named(name).map_err(Error::invalid)?;
        let (table, page) = self.branched_page(named, by).await?;
        table.may_change(by)?;
        let title = Topic::read(&page.data).title;
        let _turn = self.studio.collections.changing(&page.id).await;
        let branches = self.branches_of(&table, &page.id).await?;
        if branches.iter().any(|one| branch::same_name(one["name"].as_str().unwrap_or_default(), &name)) {
            return Err(Error::conflict(format!(
                "`{title}` has a branch called `{name}` already: name this one otherwise, or open that one"
            )));
        }
        if branches.len() >= MOST {
            return Err(Error::invalid(format!(
                "`{title}` has {MOST} branches, the most a page has: choose one, or send one to the Trash, first"
            )));
        }
        let source = match from.filter(|from| !from.is_empty()) {
            Some(from) => Some(self.branch_named(&table, &page, from).await?),
            None => None,
        };
        let copied = source.as_ref().unwrap_or(&page);
        let mut data: Map<String, Value> = branch::carried(&copied.data);
        // Its title, icon and place are its page's, under no page; with no discussion, and nobody following it.
        data.insert("title".into(), json!(title));
        if let Some(icon) = page.data.get(kernel::topics::ICON) {
            data.insert(kernel::topics::ICON.into(), icon.clone());
        }
        data.insert("workspace".into(), page.data.get("workspace").cloned().unwrap_or(Value::Null));
        data.insert("project".into(), page.data.get("project").cloned().unwrap_or(Value::Null));
        data.insert(kernel::topics::PARENT.into(), Value::Null);
        data.insert(kernel::topics::DISCUSSION.into(), json!(false));
        data.insert(OF.into(), json!(page.id));
        data.insert(branch::NAME.into(), json!(name));
        let collections = &self.studio.collections;
        let last = collections.last_position(&table).await?;
        let source_said = Source::actor(by.actor()).taking(table.reads.as_deref());
        let mut about = revised::about(&page.id, &page.data);
        about["by"] = json!(by.actor());
        about["name"] = json!(name);
        about["from"] = json!(source.as_ref().map_or(page.id.as_str(), |one| one.id.as_str()));
        let said = |record: &Record| {
            about["branch"] = json!(record.id);
            vec![
                Say::new("record.created", (source_said.clone(), studio::Records::about(record))),
                Say::new("topic.branched", (source_said.clone(), about)),
            ]
        };
        let made = collections.add_saying(&table, data, last + 1.0, by, said).await?;
        Ok(json!({ "page": shown(&page), "branch": shown(&made) }))
    }

    /// Makes the branch `chosen` names (its id or name) the page's: what it says of `branch::CARRIED` written onto the
    /// page `named` names, in one write that is one revision of the page naming the branch. Each other branch is sent
    /// to the Trash where `trash_others` says so, and kept otherwise. `{ "page", "chosen", "changed", "trashed" }`.
    pub async fn choose(
        &self,
        rooms: &live::Rooms,
        named: &str,
        chosen: &str,
        trash_others: bool,
        by: &Principal,
    ) -> Result<Value> {
        by.require("records:write")?;
        let (table, page) = self.branched_page(named, by).await?;
        table.may_change(by)?;
        let branch = self.branch_named(&table, &page, chosen).await?;
        let name = branch::name_of(&branch.data).unwrap_or_default().to_string();
        let changed = {
            let _turn = self.studio.collections.changing(&page.id).await;
            let (_, now) = self.studio.collections.record(&page.id).await?;
            let fields = branch::carried(&branch.data);
            let says = fields.clone();
            match self.studio.records.checked(&page.id, fields, by).await? {
                Checking::Same(_) => false,
                Checking::Change(checked) => {
                    let _asked = revised::choosing(
                        self.journal.factory(),
                        &page.id,
                        (branch.id.clone(), name.clone()),
                        &says,
                    );
                    self.studio.records.write(*checked, by, None).await?;
                    // Whoever has the page open is given its text as a save's is: the branch's now.
                    let (_, kept) = self.studio.collections.record(&page.id).await?;
                    let read = kept.data.get("body").and_then(Value::as_str).unwrap_or_default();
                    if now.data.get("body").and_then(Value::as_str).unwrap_or_default() != read {
                        rooms.wrote(&page.id, "body", None, read);
                    }
                    true
                }
            }
        };
        let mut trashed = Vec::new();
        if trash_others {
            for other in self.branches_of(&table, &page.id).await? {
                let id = other["id"].as_str().unwrap_or_default();
                if id != branch.id {
                    self.studio.records.remove(id, by, None).await?;
                    trashed.push(other);
                }
            }
        }
        let (_, page) = self.studio.collections.record(&page.id).await?;
        Ok(json!({
            "page": shown(&page),
            "chosen": branch::listed(&branch.id, &branch.data),
            "changed": changed,
            "trashed": trashed,
        }))
    }
}

/// Whether a row given back from the Trash is a branch whose page is not there (gone for good, or still in the Trash):
/// it comes back a page of its own, called its page's title and its name, so that it is not kept where nothing reads it.
pub(crate) fn orphaned(record: &mut Record, page_there: bool) -> bool {
    if page_there || branch::of(&record.data).is_none() {
        return false;
    }
    let title = Topic::read(&record.data).title;
    let name = branch::name_of(&record.data).unwrap_or_default().to_string();
    record.data.insert("title".into(), json!(format!("{title} ({name})")));
    record.data.remove(OF);
    record.data.remove(branch::NAME);
    true
}
