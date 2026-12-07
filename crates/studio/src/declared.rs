//! What changing a collection's records asks of the other tables of its
//! project: whether a record of one that steers another may be written
//! (`steered`), and whether a row is the one an agent is brought up by.
//! What a behaviour says a collection is, and what reading and changing
//! one takes of whoever does it, is `typed::declared`, offered here under
//! the names it had.

use kernel::{Error, Fields, Principal, Result};
use serde_json::{Value, json};

pub use ::typed::declared::*;

use crate::collections::Collection;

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

/// What answers whether a record is the row the agent named is brought
/// up by: handed the agent and the record's id. Which agents a row
/// brings up is not the studio's to know, so whoever keeps the agents
/// says it.
pub type OwnRow = std::sync::Arc<
    dyn Fn(String, String) -> std::pin::Pin<Box<dyn std::future::Future<Output = bool> + Send>> + Send + Sync,
>;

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

/// A table as `collection.ensure` is asked to declare it, by `behaviour`.
pub fn declared(args: &Fields, behaviour: &str) -> Result<crate::collections::Spec> {
    let fields = args.get("fields").cloned().unwrap_or(Value::Null);
    let views = args.get("views").cloned().unwrap_or(Value::Null);
    Ok(crate::collections::Spec::read(&fields, &views, text(args, "store").as_deref())?
        .ordered(args.get("order").unwrap_or(&Value::Null))?
        .kept_at(text(args, "at").as_deref())
        .modelled(text(args, "model").as_deref())
        .taking(text(args, "takes").as_deref())?
        .read_by(text(args, "reads").as_deref())?
        .steering(text(args, "steers").as_deref())
        .keeping_fields(text(args, "fields_kept").as_deref())?
        .sitting(text(args, "beside").as_deref(), text(args, "about").as_deref())?
        .grouped(args.get("groups").unwrap_or(&Value::Null))?
        .by_hand(args.get("by_hand").unwrap_or(&Value::Null))?
        .titled(text(args, "title").as_deref())?
        .described(text(args, "description").as_deref())?
        .with_history(args.get("history").unwrap_or(&Value::Null))?
        .anew(args.get("anew").and_then(Value::as_bool).unwrap_or(false))
        .declared_by(behaviour))
}

fn text(args: &Fields, key: &str) -> Option<String> {
    args.get(key).and_then(Value::as_str).map(str::to_string).filter(|text| !text.is_empty())
}
