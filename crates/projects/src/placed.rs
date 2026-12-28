//! What is written with a project's row as it is made and as it is
//! forgotten, by what keeps where things belong.
//!
//! Every project is in a workspace from the moment it is there, and its
//! channels are somewhere from the moment it is gone, so each is the one
//! write with the project's row. Which workspace that is, is kept by
//! `workspaces`, which knows of the projects only their table: whoever
//! opens both (`studio::Studio::open`) says here how a project is placed
//! and what is done as one is forgotten, and `Projects` asks in its own
//! write.
//!
//! And what a project from before said of where it kept its own (`crate::own`),
//! and how its things are arranged in the side panel (`kernel::outline`):
//! one made anew begins with nothing said of either, and one deleted for
//! good takes both with it (also `crate::trashed::take_out`), in the write of
//! its row.

use std::sync::{Arc, OnceLock};

use crate::own::NAMESPACE;
use journal::Writing;
use kernel::Source;

/// What gives a project its place in the write that makes its row. It is
/// handed the write, the project's id, the workspace whoever adds it
/// asked for and who that is, and says in that write where it put the
/// project.
pub type Placing =
    dyn Fn(&mut Writing<'_>, &str, Option<&str>, &Source) -> rusqlite::Result<()> + Send + Sync;

/// What is done, in the write that forgets a project, with what was
/// placed by it: the project is taken out of its workspace, and its
/// channels are said to be somewhere. It is handed the write, the
/// project and who forgets it, and answers the channels it made the
/// workspace's own, by their ids: what the Trash keeps to give back.
pub type Forgetting = dyn Fn(&mut Writing<'_>, &str, &Source) -> rusqlite::Result<Vec<String>> + Send + Sync;

/// What is done, in the write that gives a project back from the Trash,
/// with the channels its forgetting made the workspace's own (card 1483):
/// each that is still there and still no project's is the project's
/// again, as it was. It is handed the write, the project, those channels
/// and who gives it back.
pub type Restoring = dyn Fn(&mut Writing<'_>, &str, &[String], &Source) -> rusqlite::Result<()> + Send + Sync;

/// The two, each said once by whatever keeps where things belong; a
/// second saying is not taken. With neither said a project is made and
/// forgotten alone.
#[derive(Clone, Default)]
pub struct Placed {
    making: Arc<OnceLock<Arc<Placing>>>,
    giving_back: Arc<OnceLock<Arc<Placing>>>,
    forgetting: Arc<OnceLock<Arc<Forgetting>>>,
    restoring: Arc<OnceLock<Arc<Restoring>>>,
}

impl crate::Projects {
    /// What is written with a project's row as it is made and as it is
    /// forgotten, for whatever keeps where things belong to say.
    pub fn placed(&self) -> &Placed {
        &self.placed
    }
}

impl Placed {
    pub fn makes_with(&self, placing: Arc<Placing>) {
        let _ = self.making.set(placing);
    }

    /// What gives a project its place as it is given back from the Trash: who opens it is as it was, where one made
    /// begins with its maker.
    pub fn gives_back_with(&self, placing: Arc<Placing>) {
        let _ = self.giving_back.set(placing);
    }

    pub fn forgets_with(&self, forgetting: Arc<Forgetting>) {
        let _ = self.forgetting.set(forgetting);
    }

    pub fn restores_with(&self, restoring: Arc<Restoring>) {
        let _ = self.restoring.set(restoring);
    }

    pub(crate) fn restoring(&self) -> Option<Arc<Restoring>> {
        self.restoring.get().cloned()
    }

    pub(crate) fn making(&self) -> Option<Arc<Placing>> {
        self.making.get().cloned()
    }

    /// How one given back is placed: as one made is, where nothing else was said.
    pub(crate) fn giving_back(&self) -> Option<Arc<Placing>> {
        self.giving_back.get().cloned().or_else(|| self.making())
    }

    pub(crate) fn forgetting(&self) -> Option<Arc<Forgetting>> {
        self.forgetting.get().cloned()
    }

    /// What is written with the row of a project made anew, and not given
    /// back from the Trash: nothing said of where it keeps its own
    /// behaviours, and its place.
    pub(crate) fn anew(
        &self,
    ) -> impl Fn(&mut Writing<'_>, &str, Option<&str>, &Source) -> rusqlite::Result<()> + Send + 'static {
        let placing = self.making();
        move |writing, project, asked, by| {
            writing.forget(NAMESPACE, project)?;
            writing.forget(kernel::outline::NAMESPACE, project)?;
            writing.forget(kernel::topics::PARTS, project)?;
            placing.as_ref().map_or(Ok(()), |placing| placing(writing, project, asked, by))
        }
    }

    /// What is written with the row of a project that is forgotten, and
    /// where it is deleted for good and not kept in the Trash, that it
    /// said nothing of where it keeps its own behaviours.
    pub(crate) fn forgotten(
        &self,
    ) -> impl Fn(&mut Writing<'_>, &str, &Source, bool) -> rusqlite::Result<Vec<String>> + Send + 'static
    {
        let forgetting = self.forgetting();
        move |writing, project, by, for_good| {
            // But where another of its id is in the Trash, which they go back with (`crate::twice`).
            if for_good && !crate::claimed::kept_under(writing.transaction(), project)? {
                writing.forget(NAMESPACE, project)?;
                writing.forget(kernel::outline::NAMESPACE, project)?;
                writing.forget(kernel::topics::PARTS, project)?;
            }
            forgetting.as_ref().map_or(Ok(Vec::new()), |forgetting| forgetting(writing, project, by))
        }
    }
}
