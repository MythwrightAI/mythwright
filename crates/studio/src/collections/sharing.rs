//! Taking back a share leaves the saved view and its drafts in place.

use kernel::{Error, Principal, Result};
use typed::views::Visibility;

use super::{Collection, Collections, may_save};

impl Collections {
    /// Only the owner can make a shared view private again.
    pub async fn unshare_view(
        &self,
        project: &str,
        name: &str,
        view: &str,
        by: &Principal,
    ) -> Result<Collection> {
        let (view, held) = (view.to_string(), by.clone());
        self.change_views(project, name, by, move |collection| {
            may_save(collection, &held)?;
            let actor = held.actor();
            let found =
                collection.views.iter_mut().find(|one| one.name == view && one.seen_by(&actor)).ok_or_else(
                    || Error::not_found(format!("`{}` has no view called `{view}`", collection.name)),
                )?;
            if found.owner.as_deref() != Some(actor.as_str()) {
                return Err(Error::denied(format!("only the owner of `{view}` can make it private")));
            }
            // Notify the previous audience so open tables drop the formerly shared view.
            let before = found.clone();
            found.visibility = Visibility::Private;
            Ok((before, Vec::new()))
        })
        .await
    }
}
