//! What changing a collection's records asks of the other tables of its
//! project: whether a record of one that steers another may be written
//! (`steered`), and whether a row is the one an agent is brought up by.
//! What a behaviour says a collection is, and what reading and changing
//! one takes of whoever does it, is `typed::declared`, offered here under
//! the names it had.

use kernel::{Error, Principal, Result};
use serde_json::{Map, Value, json};

pub use ::typed::declared::*;

use crate::collections::Collection;

pub(crate) type CheckMode = Box<dyn Fn(&str, &str) -> Result<()> + Send + Sync>;

impl crate::Collections {
    /// Ask the keeper of installed packages which modes a program accepts.
    pub fn check_modes_with(&self, check: impl Fn(&str, &str) -> Result<()> + Send + Sync + 'static) {
        let _ = self.mode.set(Box::new(check));
    }

    /// Checks that need the rest of the factory, for both individual
    /// writes and rows applied together from a settings file.
    pub(crate) async fn check_row(
        &self,
        collection: &Collection,
        data: &Map<String, Value>,
        was: Option<&Map<String, Value>>,
        by: &Principal,
    ) -> Result<()> {
        self.steered(collection, by).await?;
        self.may_name(collection, data, was, by).await?;
        if let Some((adapter, mode)) = crate::models::fleet_mode(collection, data, was)
            && let Some(check) = self.mode.get()
        {
            check(adapter, mode)?;
        }
        Ok(())
    }
}

impl crate::Records {
    /// These records, for rows given as they ship: which modes a program accepts is not asked. A new project whose
    /// usual program has no mode a row names is better off with the row, to be changed, than with none, and the
    /// fleet says which it could not bring up.
    pub fn as_shipped(&self) -> crate::Records {
        let mut records = self.clone();
        records.collections.mode = Default::default();
        records
    }
}

impl crate::Collections {
    /// Refuses unless `by` could write each record of the collection this
    /// one steers, as each stands: what its cells say giving them their
    /// values takes, and each scope a list of its own gives. Asked
    /// wherever a record of a collection that steers another is added or
    /// changed. What is done with what those records give goes by what a
    /// record here says, with the authority of whatever reads the two; so
    /// a record here is written by somebody who could have written those,
    /// and is no way round what they hold. A collection that is not there
    /// has no records to steer.
    pub async fn steered(&self, collection: &Collection, by: &Principal) -> Result<()> {
        let Some(name) = &collection.steers else { return Ok(()) };
        let Some(steered) = self.find(&collection.project, name).await? else { return Ok(()) };
        for record in self.records(&steered).await? {
            let said = record
                .data
                .iter()
                .filter(|(_, value)| !value.is_null() && *value != &json!("") && *value != &json!([]))
                .map(|(name, value)| (name.as_str(), value, Some(value)));
            crate::fields::may_set(&steered, &record.data, said, by).map_err(|refused| {
                Error::denied(format!(
                    "a record of `{}` steers the records of `{name}`, and is added or changed only by whoever \
                     could write each of those as it stands. Of {}: {}",
                    collection.name, record.id, refused.message
                ))
            })?;
        }
        Ok(())
    }

    /// Whether a row of `name`, of `project`, steers something, or is
    /// steered (`steers`): what runs takes its direction from such a row,
    /// so a write of one is answered once what hears it has taken it. A
    /// collection that is not there steers nothing.
    pub async fn steering(&self, project: &str, name: &str) -> Result<bool> {
        let name = kernel::text::slug(name);
        let every = self.list(Some(project)).await?;
        let steers = |collection: &Collection| collection.name == name && collection.steers.is_some();
        let steered = |collection: &Collection| collection.steers.as_deref() == Some(name.as_str());
        Ok(every.iter().any(|collection| steers(collection) || steered(collection)))
    }
}

impl crate::Collections {
    /// Says what answers whether a record is an agent's own row. Said
    /// once, as the daemon starts; with nothing said no row is anybody's.
    pub fn own_rows_with(&self, own: OwnRow) {
        let _ = self.own.set(own);
    }

    /// Refuses an agent changing or taking away the row of a table whose
    /// rows give agents what they hold (a field that `takes: each`) that
    /// brings it up: what an agent holds and may reach is set by others,
    /// and never by itself, even within what it holds.
    pub async fn not_its_own(&self, collection: &Collection, id: &str, by: &Principal) -> Result<()> {
        let gives = collection.fields.iter().any(|field| field.takes_each);
        let Some(own) = self.own.get().filter(|_| gives && by.kind == kernel::PrincipalKind::Agent) else {
            return Ok(());
        };
        if !own(by.id.clone(), id.to_string()).await {
            return Ok(());
        }
        Err(Error::denied(format!(
            "{id} is the row `{}` is brought up by, and an agent never changes its own slot, even within what \
             it holds: what it may ask and reach is set by a person, or by an agent that holds what it gives. \
             Ask somebody who may change agents",
            by.id
        )))
    }
}
