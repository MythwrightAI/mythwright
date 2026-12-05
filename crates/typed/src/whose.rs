//! Whose a view of a table is, and who sees it.
//!
//! **A view is shared or private** (`View::visibility`). A shared one is
//! seen by everybody who may read its table: every view a behaviour
//! declares, every view from before a view could be anything else (a
//! step of the studio's tables made each of those shared), and one its
//! owner shared. A private one is seen by its owner alone (`View::owner`,
//! an actor): not by the factory's other people, whatever they hold, nor
//! by any agent. A view somebody makes starts private.
//!
//! **Names are the table's.** A view is known by its name everywhere (an
//! address, a window of rows, a draft), so no two views of a table are
//! called the same, whoever sees them. A name somebody chooses that is a
//! view they cannot see is made free (`free`), never refused, which would
//! say that the other is there.
//!
//! **Who may do what.** Saving, sharing or taking away a view takes what
//! saving one always took, changing the table, as Notion has it: somebody
//! who only reads a table keeps their changes to a view to themselves
//! (`people::drafted`) and makes none.
//!
//! None of this asks anything of a database: the studio keeps the views
//! and asks this of them, and the API hands out only what is seen
//! (`Collection::seen_by`).

use kernel::{Error, Result};

use crate::Collection;
use crate::views::{View, Visibility};

impl View {
    /// Whether `actor` sees it: a shared one whoever reads its table, a
    /// private one its owner alone.
    pub fn seen_by(&self, actor: &str) -> bool {
        match self.visibility {
            Visibility::Shared => true,
            Visibility::Private => self.owner.as_deref() == Some(actor),
        }
    }

    /// Whose alone it is: its owner, for a private one; nobody's, for a shared one.
    pub fn private_to(&self) -> Option<&str> {
        match self.visibility {
            Visibility::Shared => None,
            Visibility::Private => self.owner.as_deref(),
        }
    }
}

impl Collection {
    /// The table as `actor` is handed it: the views they see, and none of
    /// anybody else's.
    pub fn seen_by(mut self, actor: &str) -> Collection {
        self.views.retain(|view| view.seen_by(actor));
        self
    }
}

/// A name no view of `views` has (but the one at `besides`): `name`
/// where it is free, else `name 2`, `name 3` and on, in any case.
pub fn free(views: &[View], name: &str, besides: Option<usize>) -> String {
    let taken = |one: &str| {
        views
            .iter()
            .enumerate()
            .any(|(at, view)| Some(at) != besides && view.name.to_lowercase() == one.to_lowercase())
    };
    (1..)
        .map(|nth| if nth == 1 { name.to_string() } else { format!("{name} {nth}") })
        .find(|one| !taken(one))
        .unwrap_or_default()
}

/// How a view is saved, beside the view: the name it had until now, where
/// it is called something else, and whether it is to be shared.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Saving {
    pub was: Option<String>,
    pub share: bool,
}

/// Puts `view` among a table's `views` as `actor` saves it, and hands
/// back the view as it is kept. One `actor` sees of that name (of the
/// name it had, where it is renamed) is that one, and keeps its owner and
/// whether it is shared; any other is new, and theirs alone. Each takes
/// `may_change`. A name another view they
/// see has is refused; one a view they cannot see has is made free.
pub fn put(
    table: &str,
    views: &mut Vec<View>,
    mut view: View,
    saving: &Saving,
    actor: &str,
    may_change: impl Fn() -> Result<()>,
) -> Result<View> {
    may_change()?;
    let at = saving.was.as_deref().unwrap_or(&view.name).to_string();
    let found = views.iter().position(|one| one.name == at && one.seen_by(actor));
    match found.map(|found| &views[found]) {
        Some(was) => (view.visibility, view.owner) = (was.visibility, was.owner.clone()),
        None => (view.visibility, view.owner) = (Visibility::Private, Some(actor.to_string())),
    }
    // Which form it is and who may send it are the daemon's, carried over as the owner is (`forms`).
    let was = found.and_then(|found| views[found].form.as_ref());
    if let Some(form) = view.form.as_mut() {
        form.carry(was);
    }
    if saving.share {
        view.visibility = Visibility::Shared;
    }
    let other =
        |one: &(usize, &View)| Some(one.0) != found && one.1.name.to_lowercase() == view.name.to_lowercase();
    if let Some((_, seen)) = views.iter().enumerate().filter(other).find(|(_, one)| one.seen_by(actor)) {
        return Err(Error::conflict(format!(
            "`{table}` has a view called `{}` already: call this one something else",
            seen.name
        )));
    }
    view.name = free(views, &view.name, found);
    match found {
        Some(found) => views[found] = view.clone(),
        None => views.push(view.clone()),
    }
    Ok(view)
}

/// Takes the view `name` away from a table's `views` as `actor` asks, and
/// hands it back. Each takes `may_change`; a shared one is not the last
/// shared one, which everybody else would be left without; one's own
/// private one may be the last view its owner sees, who sees the table as everybody
/// does without it. One they cannot see is not there for them.
pub fn take(
    table: &str,
    views: &mut Vec<View>,
    name: &str,
    actor: &str,
    may_change: impl Fn() -> Result<()>,
) -> Result<View> {
    let at = views
        .iter()
        .position(|one| one.name == name && one.seen_by(actor))
        .ok_or_else(|| Error::not_found(format!("`{table}` has no view called `{name}`")))?;
    may_change()?;
    if views[at].visibility == Visibility::Shared {
        let shared = views
            .iter()
            .enumerate()
            .filter(|(one, view)| *one != at && view.visibility == Visibility::Shared);
        if shared.count() == 0 {
            return Err(Error::conflict(format!(
                "`{name}` is the only view of `{table}` everybody sees; save another before taking it away"
            )));
        }
    }
    Ok(views.remove(at))
}

/// A table's views as a behaviour declares it again over what somebody
/// saved: a shared view saved under a declared name stands in its place,
/// and every other saved view comes after, a private one whose name the
/// behaviour now declares under a name made free.
pub fn kept_over(declared: Vec<View>, saved: Vec<View>) -> Vec<View> {
    let mut views: Vec<View> = declared
        .into_iter()
        .map(|declared| {
            let stands = |view: &&View| view.name == declared.name && view.visibility == Visibility::Shared;
            saved.iter().find(stands).cloned().unwrap_or(declared)
        })
        .collect();
    for mut view in saved {
        if views.contains(&view) {
            continue;
        }
        view.name = free(&views, &view.name, None);
        views.push(view);
    }
    views
}
