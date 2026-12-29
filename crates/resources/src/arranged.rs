//! A workspace's tree, kept and changed (card 865, G3; design §6). Kept in the factory's small durable state
//! (`workspaces::TREE`, by the workspace's id), read with `Journal::kv_get` and changed inside a write, as a group's
//! outline is (`outline`): the tree as it is read in the write that changes it, the operation applied to that, and
//! `workspace.arranged` said there (`events`). A change that comes to what is kept writes and says nothing.
//!
//! **Read as the reader may see it**: the workspace is asked first (`Workspaces::asked`), before anything is read or
//! written, and is not there for whoever is not shown it (decision 0012, D8). Each node is asked of G1's checks
//! (`resolved`) as its address; what the reader may not follow is left out of what they are handed and kept, and naming
//! it in an operation is refused in the words said of nothing there. Every folder is left in for whoever opens the
//! workspace; whoever is only shown it, because they open a project of it, is handed none in which they may see
//! nothing. A link whose resource is gone for good (not there for anybody, and not in the Trash) is told, by its key,
//! to whoever opens the workspace and may arrange its tree, who may unlink it, though nobody can follow it.
//!
//! **Arranged by its people**, and by whoever opens everything: whoever is only shown the workspace is refused plainly
//! (`Workspaces::asked_to_change`), whatever the operation, before it is read.

use std::collections::HashSet;

use kernel::place::FACTORY;
use kernel::topics::TOPICS;
use kernel::{Error, ErrorKind, Principal, Result, Source};
use serde_json::{Value, json};
use studio::trash::rows;
use studio::workspaces::{TREE, Workspace};

use crate::Handles;
use crate::addresses::Address;
use crate::events::ARRANGED;
use crate::resolved::resolve;
use crate::tree::{Applied, Op, Tree, apply, checked, drawn, link_of, without_empty};

/// What reading a tree takes, and changing one: what placing a project in a workspace takes.
pub const READ: &str = "projects:read";
pub const WRITE: &str = "projects:write";

/// The address a tree's key names: a link's, or an implied node's own.
fn address_of(key: &str) -> Option<Address> {
    Address::parse(link_of(key).unwrap_or(key)).ok()
}

impl Handles {
    /// The implied nodes of the workspace `found`, as whoever asks is shown it, in the order the panel draws them: its
    /// groups, its own pages, its own channels.
    async fn implied(&self, found: &Workspace) -> Result<Vec<String>> {
        // Its groups as the panel lists them, as they were made.
        let mut implied: Vec<String> = self
            .studio
            .projects
            .list()
            .await?
            .into_iter()
            .filter(|project| found.projects.contains(&project.id))
            .map(|project| format!("project:{}", project.id))
            .collect();
        if let Ok(table) = self.studio.collections.get(FACTORY, TOPICS).await {
            for page in self.studio.collections.records(&table).await? {
                // A wiki of the workspace's own: a page under no other, and of no group.
                let topic = studio::models::Topic::read(&page.data);
                let own = topic.workspace.as_deref() == Some(found.id.as_str());
                let of_none = topic.project.as_deref().is_none_or(str::is_empty);
                let top = topic.parent.as_deref().is_none_or(str::is_empty);
                // A branch of a page stands beside it in no tree (card 1221, P7).
                let branch = topic.branch_of.as_deref().is_some_and(|of| !of.is_empty());
                if own && of_none && top && !branch {
                    implied.push(format!("page:{}", page.id));
                }
            }
        }
        implied.extend(found.channels.iter().map(|id| format!("channel:{id}")));
        Ok(implied)
    }

    /// The keys among `keys` that name a channel drawn in no tree, by itself or by a link to it: an archived one (card
    /// 1456: 83 archived conversations, and an archived channel, filled the owner's panel), and a conversation (card
    /// 1482). An archived channel is listed where archived things are asked for (the Archived part of the channels and
    /// of the inbox), and is back where it stood once it is given back; a conversation is the inbox's, listed there by
    /// its subject. Both are found by search and by their address. Asked once, of the channels `by` reads: one they
    /// read none of is none of theirs to draw either.
    async fn drawn_nowhere(&self, keys: &[String], by: &Principal) -> HashSet<String> {
        let of_channel = |key: &str| link_of(key).unwrap_or(key).starts_with("channel:");
        if !keys.iter().any(|key| of_channel(key)) {
            return HashSet::new();
        }
        let read = self.studio.channels.readable(by).await.unwrap_or_default();
        let gone: HashSet<String> = read
            .into_iter()
            .filter(|channel| channel.archived.is_some() || channel.conversation)
            .map(|channel| format!("channel:{}", channel.id))
            .collect();
        keys.iter().filter(|key| gone.contains(link_of(key).unwrap_or(key))).cloned().collect()
    }

    /// Whether `by` may follow what `key` names.
    async fn follows(&self, key: &str, by: &Principal) -> bool {
        match address_of(key) {
            Some(address) => resolve(self, &address, by).await.is_ok(),
            None => false,
        }
    }

    /// The tree of `workspace` as `by` may see it, the implied nodes in place, and, to whoever opens it and may arrange
    /// it, its links gone for good.
    pub async fn tree(&self, workspace: &str, by: &Principal) -> Result<Value> {
        by.require(READ)?;
        let found = self.studio.workspaces.asked(workspace, by).await?;
        let opened = by.opens.workspace_opened(&found.id);
        let kept = self.kept(&found.id).await?;
        let implied = self.implied(&found).await?;
        let keys: Vec<String> = kept.things().into_iter().chain(implied.iter().cloned()).collect();
        let nowhere = self.drawn_nowhere(&keys, by).await;
        let mut may = HashSet::new();
        for key in keys {
            if !nowhere.contains(&key) && self.follows(&key, by).await {
                may.insert(key);
            }
        }
        let shown = kept.kept_to(&|key| may.contains(key));
        let seen: Vec<String> = implied.into_iter().filter(|key| may.contains(key)).collect();
        // Of what is not there any more nobody can say whether whoever is only shown the workspace might have seen it.
        let (items, gone) = match opened {
            true if by.can(WRITE) => (drawn(&shown, &seen), self.gone_for_good(&kept).await?),
            true => (drawn(&shown, &seen), Vec::new()),
            false => (without_empty(drawn(&shown, &seen)), Vec::new()),
        };
        Ok(json!({
            "workspace": found.id,
            "nth": kept.nth,
            "items": items.iter().map(crate::tree::Node::to_value).collect::<Vec<_>>(),
            "gone": gone,
        }))
    }

    /// The tree as it is kept, empty where nobody arranged the workspace.
    async fn kept(&self, workspace: &str) -> Result<Tree> {
        match self.journal.kv_get(TREE, workspace).await? {
            None => Ok(Tree { nth: 0, next: 1, items: Vec::new() }),
            Some(kept) => checked(&kept).map_err(|wrong| {
                Error::internal(format!("the tree of `{workspace}` is kept wrong: {wrong}"))
            }),
        }
    }

    /// One operation of `workspace`'s tree by `by`, made against the implied nodes the page drew (`seen`): written with
    /// what is said in one write, and the tree answered as they may see it, with what the operation answers (`done`).
    pub async fn arrange(
        &self,
        workspace: &str,
        op: &Value,
        seen: &[String],
        by: &Principal,
    ) -> Result<Value> {
        by.require(WRITE)?;
        // Before the operation is read, whose own refusals would tell a workspace that is there from one that is not,
        // and a folder somebody only shown the workspace guessed from one there is not.
        let id = self.studio.workspaces.asked_to_change(workspace, by).await?.id;
        let op = Op::read(op).map_err(Error::invalid)?;
        // An address that is none is said to be none, before anything is asked of what it names.
        if let Op::Link { address, .. } = &op {
            Address::parse(address)?;
        }
        // Whatever it names is held to what they may follow, as anything they read here is.
        let mut named: Vec<String> = seen.to_vec();
        match &op {
            Op::Move { nodes, at } => named.extend(nodes.iter().cloned().chain(at.before.clone())),
            Op::Link { address, at } => {
                named.extend(std::iter::once(format!("link:{address}")).chain(at.before.clone()))
            }
            Op::Folder { at, .. } => named.extend(at.before.clone()),
            // One that is gone for good can be followed by nobody, and is told to whoever may arrange the tree.
            Op::Unlink { link } => {
                if !self.gone_for_good(&self.kept(&id).await?).await?.contains(link) {
                    named.push(link.clone());
                }
            }
            Op::Name { .. } => {}
        }
        for key in named.iter().filter(|key| !crate::tree::is_folder(key)) {
            if !self.follows(key, by).await {
                let said = link_of(key).unwrap_or(key);
                return Err(Error::not_found(format!("there is nothing at `{said}`")));
            }
        }
        let (key, actor, seen) = (id.clone(), by.actor(), seen.to_vec());
        let (came, _) = self
            .journal
            .write(move |writing| {
                let kept = match writing.kept(TREE, &key)? {
                    None => None,
                    Some(kept) => match checked(&kept) {
                        Ok(kept) => Some(kept),
                        Err(wrong) => return Ok(Err(wrong)),
                    },
                };
                let Applied { tree, changed, done } = match apply(kept.as_ref(), &seen, &op) {
                    Ok(applied) => applied,
                    Err(refused) => return Ok(Err(refused)),
                };
                if !changed {
                    return Ok(Ok(done));
                }
                let nth = kept.map_or(0, |kept| kept.nth) + 1;
                writing.keep(TREE, &key, &Tree { nth, ..tree }.to_value())?;
                writing.say(
                    ARRANGED,
                    Source::actor(actor.clone()),
                    json!({ "workspace": key, "nth": nth, "by": actor }),
                )?;
                Ok(Ok(done))
            })
            .await?;
        let done = came.map_err(Error::invalid)?;
        let mut answer = self.tree(&id, by).await?;
        answer["done"] = done;
        Ok(answer)
    }

    /// The keys of `tree`'s links whose resource is gone for good: not there for anybody, and not in the Trash.
    async fn gone_for_good(&self, tree: &Tree) -> Result<Vec<String>> {
        let mut gone = Vec::new();
        let mut trashed: Option<HashSet<String>> = None;
        for key in tree.things().into_iter().filter(|key| link_of(key).is_some()) {
            let Some(address) = address_of(&key) else { continue };
            match resolve(self, &address, &Principal::system()).await {
                Err(error) if error.kind == ErrorKind::NotFound => {}
                _ => continue,
            }
            if trashed.is_none() {
                trashed = Some(self.in_the_trash().await?);
            }
            let ids = match &address {
                Address::Page(id) | Address::Channel(id) => vec![id.clone()],
                Address::Record { group, id, .. } => vec![group.clone(), id.clone()],
                Address::Table { group, name } | Address::Library { group, name } => {
                    vec![group.clone(), name.clone()]
                }
                Address::Repository(group) | Address::Project(group) => vec![group.clone()],
                Address::Agent(_) | Address::Process(_) | Address::Type(_) => Vec::new(),
            };
            if !ids.iter().any(|id| trashed.as_ref().is_some_and(|trashed| trashed.contains(id))) {
                gone.push(key);
            }
        }
        Ok(gone)
    }

    /// What everything in the Trash is known by, with what went in with it.
    async fn in_the_trash(&self) -> Result<HashSet<String>> {
        let mut trashed = HashSet::new();
        for journal in self.journal.every_records() {
            for entry in rows(&journal, None).await? {
                if entry.with > 0 {
                    for whole in rows(&journal, Some(entry.id.clone())).await? {
                        let with = whole.kept["with"].as_array().cloned().unwrap_or_default();
                        trashed.extend(with.iter().filter_map(|one| one["id"].as_str().map(str::to_string)));
                    }
                }
                trashed.insert(entry.thing);
            }
        }
        Ok(trashed)
    }
}
