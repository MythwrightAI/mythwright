//! Who writes a row of a table kept by what keeps it (`typed::kept`): a
//! step of the instance that declared it, of one it started, of another of
//! the same blueprint, or of one that ships; the factory's own doing; and
//! somebody mending one by hand. Every way a row is written asks this.

use kernel::{Principal, PrincipalKind, Result};
use typed::kept::Writing;

use crate::board::Through;
use crate::collections::{Collection, Collections};

impl Collections {
    /// Refuses `doing` (`added`, `changed`, `taken away`) a row of
    /// `table` but by what keeps it, or a mending by somebody who may;
    /// says whether it is one, which its event then says.
    pub(crate) async fn kept_from(
        &self,
        table: &Collection,
        by: &Principal,
        through: Option<&Through>,
        (writing, doing): (Writing, &str),
    ) -> Result<bool> {
        match writing {
            _ if table.shown.written_by_hand() => return Ok(false),
            Writing::Keeping => return Ok(false),
            Writing::Mending => return typed::kept::may_mend(table, by).map(|()| true),
            Writing::Asked => {}
        }
        let owner = table.owner.as_deref().filter(|owner| !owner.is_empty());
        let step = through.and_then(|through| Some((through, through.source.instance.as_deref()?)));
        if through.is_none() && by.kind == PrincipalKind::System
            || step.is_some_and(|(through, instance)| {
                through.behaviour.starts_with(typed::kept::SHIPPED) || Some(instance) == owner
            })
        {
            return Ok(false);
        }
        let keeper = match owner {
            Some(owner) => self.said_by.behaviour(owner, &self.factory().every()).await,
            None => None,
        };
        if let (Some((through, instance)), Some(owner)) = (step, owner)
            && (keeper.as_deref() == Some(through.behaviour.as_str())
                || self.said_by.within(instance, owner).await)
        {
            return Ok(false);
        }
        let asked = through.map(|through| through.behaviour.as_str());
        Err(typed::kept::refused(table, keeper.as_deref(), asked, doing))
    }
}
