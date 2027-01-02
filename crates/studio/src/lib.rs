//! What people and agents work in.
//!
//! Accounts and credentials, projects and their files, channels, the board,
//! the records of whatever else a behaviour declared, and search. Each is a small service over the journal: what it stores is
//! its own, what it does is an event, and what a behaviour may do with it is
//! an action registered here.

mod across;
pub mod added;
mod alongside;
mod arrivals;
mod asfiles;
// Whose each row kept here is came out of this crate as plain lines (`windowed::apart`), and is offered under the
// name it had here.
pub use ::windowed::apart;
pub mod assigned;
pub mod attaching;
pub mod automated;
pub mod batch;
mod became;
pub mod board;
mod byhand;
pub mod cards;
pub mod change;
mod closed;
pub mod collections;
mod column;
mod commented;
mod counted;
mod declared;
pub use declared::{confirms, declared, guarded_rows, watcher_rules};
pub mod defaults;
mod depended;
pub mod documents;
pub mod done;
mod earlier;
pub mod events;
pub mod expired;
pub mod factory;
mod fields;
pub mod fieldsaid;
pub mod first;
pub mod forgotten;
pub mod grown;
mod held;
mod historied;
pub mod history;
pub mod icons;
mod indexed;
pub mod indexes;
mod keeping;
pub mod laid;
mod left;
pub mod mockups;
mod moded;
pub mod named;
mod opened;
// How a page is made came out of this crate with the library written
// out as pages and a document and a mockup as files (`pages`), and is
// offered under the name it had here.
pub use ::pages::made as pages;
pub use commented::Talker;
pub mod posted;
pub mod pressed;
pub mod records;
mod replied;
pub mod retired;
pub mod roomed;
pub use replied::PARENT;
mod reworded;
// A table read as what its rows come to is `typed`'s (card 1134), offered under the name it had.
pub use ::typed::rows;
pub mod said;
// Projects and their files came out of this crate (`projects`), and so
// did the search index (`search`) and the workspaces (`workspaces`): each
// is offered under the name it had here.
pub use ::projects;
pub use ::search;
mod service;
pub mod site;
mod through;
mod titled;
mod together;
pub mod trash;
pub use ::typed::typedrule;
mod unsaid;
pub mod whereto;
pub mod whole;
pub mod whosenamed;
pub mod window;
pub mod withheld;
pub use ::workspaces;
// What a table is, what its records are made of and the models this
// program reads came out of this crate as plain values (`typed`), and are
// offered under the names they had here.
pub use ::typed::views;
pub use ::typed::{chosen, kept, models, shown, whose};

use std::path::PathBuf;
use std::sync::Arc;

use journal::{Db, Journal};
use kernel::{Principal, Result};
use runner::Engine;

pub use attaching::Attached;
pub use board::{Approval, Board, Changes, Doing, Item, Membered};
pub use collections::{Collection, Collections, FieldsKept, Record, Store, View};
pub use identity::{Account, Came, Credential, CredentialKind, Identity, SignedIn};
pub use models::Card;
pub use projects::{Change, Entry, Holdings, Project, Projects};
pub use records::{Checked, Checking, Records};
pub use search::{Hit, Progress, Search};
pub use trash::Trashed;
pub use workspaces::{Belongs, Settled, Workspace, Workspaces};

// Who is who came out of this crate (`people`), and where people and
// agents talk (`talk`): each is still offered under the names it had here.
pub use people::{
    Appearance, Arranged, Clocked, Drafted, Keymaps, Noted, Themes, appearance, arranged, clocked, drafted,
    enrolled, granted, groups, handle, identity, invited, keymap, membered, noted, themes,
};
pub use talk::{
    Attachment, Attachments, Channel, Channels, Member, Message, Place, Posted, Reader, SaidBy, Speaker,
};
pub use talk::{
    Conversing, Inbox, answered, archived, attachments, bots, channels, commanded, conversed, discussed,
    docs, door, inbox, inboxed, limited, managed, pins, reacted, renamed, speaker, taken, telling,
};

#[derive(Clone)]
pub struct Studio {
    pub identity: Identity,
    pub themes: Themes,
    pub arranged: Arranged,
    pub drafted: Drafted,
    pub clocked: Clocked,
    pub appearance: Appearance,
    pub keymaps: Keymaps,
    /// The grants people give agents to say things for them (decision 0029).
    pub grants: people::Grants,
    /// The private notes each keeps on members, read by their writer alone (`people::noted`).
    pub noted: Noted,
    pub projects: Projects,
    pub channels: Channels,
    pub collections: Collections,
    pub board: Board,
    pub records: Records,
    pub search: Search,
    pub workspaces: Workspaces,
    /// The factory's own emoji, kept for everybody (`emojis`).
    pub emojis: emojis::Emojis,
    journal: Journal,
    /// What keeps the histories of records ([`Collections::keep_history`]).
    keeper: Arc<tokio::task::AbortHandle>,
    history_through: tokio::sync::watch::Receiver<journal::Places>,
    /// The records, held here for what answers for a line of something
    /// said on one, which the channels' inbox holds only weakly
    /// ([`named::OnRecords`]): held there, the journal held them back.
    _records: Arc<Collections>,
}

/// What keeps the histories while the studio is being opened: ended where
/// it is not, by an error after it was begun or by the opening being
/// dropped, since nobody has a studio then to halt.
struct Keeping(Option<tokio::task::AbortHandle>);

impl Drop for Keeping {
    fn drop(&mut self) {
        if let Some(keeper) = &self.0 {
            keeper.abort();
        }
    }
}

impl Studio {
    /// `search_db` is a database of its own, so indexing has its own thread.
    /// `projects_root` is where new projects are created, and `attached` is
    /// where what is attached to messages is kept.
    pub async fn open(
        journal: Journal,
        search_db: Db,
        projects_root: impl Into<PathBuf>,
        attached: impl Into<PathBuf>,
    ) -> Result<Studio> {
        let identity = Identity::open(journal.clone()).await?;
        let themes = Themes::open(journal.clone()).await?;
        let arranged = Arranged::open(journal.clone()).await?;
        let drafted = Drafted::open(journal.clone()).await?;
        let clocked = Clocked::open(journal.clone()).await?;
        let appearance = Appearance::open(journal.clone()).await?;
        let keymaps = Keymaps::open(journal.clone()).await?;
        let grants = people::Grants::open(journal.clone()).await?;
        let noted = Noted::open(journal.clone()).await?;
        let projects = Projects::open(journal.clone(), projects_root).await?;
        // A project's tables, and what a scan last saw of its files, are
        // kept in its own journal where that keeps them, and such a
        // journal is made with the tables for them: said here, before
        // any project can be added.
        apart::makes(&journal).await?;
        let attached: PathBuf = attached.into();
        let attachments = Attachments::open(journal.clone(), attached.clone()).await?;
        let channels = Channels::open(journal.clone(), attachments).await?;
        // Who a word after an `@` names among the accounts, for what a
        // message puts in the box of somebody it names.
        channels.names_with(Arc::new(identity.naming()));
        channels.inbox.holds_with(Arc::new(people::held));
        // A person invited to register from a channel is added to it, or asked, as their account is made.
        identity.arriving_with(Arc::new(arrivals::Arrivals(channels.arrivals())));
        // A project's new channel is put where each person keeps its siblings in their own arrangement.
        channels.arranges_with(Arc::new(people::arranged::followed));
        let collections = Collections::open(journal.clone(), projects.clone()).await?;
        let _ = collections.attached.set(attached);
        // From here on, what happens to a record that its collection counts as its history is written down.
        let held = Arc::new(collections.clone());
        let on_records =
            named::OnRecords { collections: Arc::downgrade(&held), declared: collections.declared.clone() };
        channels.inbox.records_with(Arc::new(on_records));
        let (progress, history_through) = tokio::sync::watch::channel(journal::Places::default());
        let mut keeping =
            Keeping(Some(collections.keep_history(identity.clone(), channels.clone(), progress)));
        let board = Board::open(journal.clone(), collections.clone()).await?;
        let _ = board.holders.set(identity.clone());
        // Which cards a column holds, by its index, for a told line's part to keep.
        let reading = board.reading();
        channels.columns_with(Arc::new(move |project, column| {
            let board = reading.clone();
            Box::pin(async move {
                Ok(board.column(&project, &column).await?.into_iter().map(|card| card.id).collect())
            })
        }));
        let records = Records::new(journal.clone(), collections.clone(), identity.clone());
        let indexed = Arc::new(indexed::Indexed { projects: projects.clone(), board: board.clone() });
        let search = Search::open(search_db, journal.clone(), channels.clone(), indexed).await?;
        let workspaces =
            Workspaces::open(journal.clone(), channels.clone(), identity.membered().clone()).await?;
        // From here on a project is made with its place and who opens it, and is forgotten
        // with where its channels go.
        projects
            .placed()
            .makes_with(Arc::new(::workspaces::members::place_new_with(identity.membered().clone())));
        projects
            .placed()
            .forgets_with(Arc::new(::workspaces::members::forget_with(identity.membered().clone())));
        // And given back from the Trash to whoever opened it, with the channels its forgetting made the
        // workspace's own (card 1483).
        projects
            .placed()
            .gives_back_with(Arc::new(::workspaces::members::place_back_with(identity.membered().clone())));
        projects.placed().restores_with(Arc::new(::workspaces::restore_channels));
        let emojis = emojis::Emojis::open(journal.clone()).await?;
        // The last that can fail is behind it: the studio's own to end from here.
        let keeper = Arc::new(keeping.0.take().expect("taken once, here"));
        Ok(Studio {
            identity,
            themes,
            arranged,
            drafted,
            clocked,
            appearance,
            keymaps,
            grants,
            noted,
            projects,
            channels,
            collections,
            board,
            records,
            search,
            workspaces,
            emojis,
            journal,
            keeper,
            history_through,
            _records: held,
        })
    }

    /// Ends what the studio keeps doing by itself, the histories of
    /// records, as whatever opened it is let go of: it holds what it
    /// follows, so it would otherwise outlive the studio.
    pub fn halt(&self) {
        self.keeper.abort();
    }

    /// Brings about that the factory has a workspace and that every
    /// project is in one ([`Workspaces::settle`]): the first workspace is
    /// called after the factory's owner, and where nobody owns it yet
    /// none is made. Asked as the owner registers and as a daemon starts.
    pub async fn settle(&self) -> Result<Settled> {
        let accounts = self.identity.accounts().await?;
        let owner = accounts.iter().find(|account| account.role == "owner");
        self.workspaces.settle(owner.map(|owner| owner.name.as_str())).await
    }

    /// Tells the engine where projects live, so steps run in the right place.
    pub fn attach(&self, engine: &Engine) {
        let projects = self.projects.clone();
        engine.set_workdirs(Arc::new(move |project| project.and_then(|id| projects.dir_of(id))));
        // And what a step does there holds a use of it, so that it is not moved from under the step.
        let held = self.projects.clone();
        engine.set_workdir_uses(Arc::new(move |project, what, brief| {
            let (projects, project) = (held.clone(), project.to_string());
            Box::pin(async move {
                let used = match brief {
                    true => projects.briefly(&project, what).await,
                    false => projects.using(&project, what).await,
                };
                Box::new(used) as runner::WorkdirUse
            })
        }));
        self.collections.said_by.attach(engine);
        engine.set_whose_named(whosenamed::answers(self.collections.clone()));
    }

    /// Looks for file changes whenever a run that belongs to a project ends.
    /// A run is when files change behind our back (a build, an agent), so
    /// that is when to look; nothing is watched or polled in between.
    pub fn watch_runs(&self, engine: &Engine) -> tokio::task::JoinHandle<()> {
        // A run is its project's, and is said to have ended in its
        // project's journal: every journal is followed.
        self.watch_runs_from(engine, self.journal.follow_every(self.journal.now(), "run.finished"))
    }

    /// The same, from what `follow` has got to.
    ///
    /// That a run ended is passed on as it is said and kept only where a
    /// text hears it (`runner::owed`), so where the follower falls too
    /// far behind what is said and goes back to the journal, what ended
    /// meanwhile is not there: every project is looked at instead, which
    /// finds whatever any run wrote before the look.
    pub fn watch_runs_from(
        &self,
        engine: &Engine,
        mut follow: journal::FollowEvery,
    ) -> tokio::task::JoinHandle<()> {
        let (studio, engine) = (self.clone(), engine.clone());
        tokio::spawn(async move {
            while let Ok(heard) = follow.next_or_behind().await {
                let Some(event) = heard else {
                    for project in studio.projects.list().await.unwrap_or_default() {
                        let _ = studio.projects.scan(&project.id).await;
                    }
                    continue;
                };
                let Some(instance) = &event.source.instance else { continue };
                if let Ok(info) = engine.process(instance).await
                    && let Some(project) = info.project
                {
                    let _ = studio.projects.scan(&project).await;
                }
            }
        })
    }

    /// What `who`'s side panel may head channels with beside their groups:
    /// the names of the projects that have a channel listed for them. One
    /// with none but channels kept from them is as one with none at all,
    /// so its name is free to them and answered as any free name is:
    /// nobody learns from a refusal that something kept from them is there.
    pub async fn headings(&self, who: &Principal) -> Result<Vec<String>> {
        if who.require("projects:read").is_err() || who.require("channels:read").is_err() {
            return Ok(Vec::new());
        }
        let listed = self.channels.readable(who).await?;
        let of = |project: &str| {
            listed.iter().any(|one| {
                one.project.as_deref() == Some(project) && one.archived.is_none() && !one.conversation
            })
        };
        let projects = self.projects.list().await?.into_iter();
        Ok(projects.filter(|project| of(&project.id)).map(|project| project.name).collect())
    }
}
