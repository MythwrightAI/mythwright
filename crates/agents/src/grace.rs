//! How long an external agent stays connected after its last event stream closes, before it is said away (card
//! 1373): a setting of its slot (`grace`, the usual `slotted::external::GRACE`), set on the row alone by whoever may
//! change agents and never by the agent itself, as `hears` is. Counted from the next stream that closes.

use kernel::{Error, Principal, Result, Source};
use serde_json::json;

use crate::Agents;
use crate::Slot;
use crate::external::EXTERNAL;

impl Agents {
    /// Says how long the external agent `name` stays connected after its last stream closes: `said` as people write a
    /// duration (`30s`; `0s` for away at once), or `usual` (`slotted::external::grace_said`). The row and
    /// `agent.slot.updated` are one write.
    pub async fn grace(&self, name: &str, said: &str, by: &Principal) -> Result<Slot> {
        by.require("agents:write")?;
        let name = kernel::text::slug(name);
        crate::own::not_its_own(&name, by)?;
        let grace = slotted::external::grace_said(said)?;
        // Held as every write of a slot is, so that none written whole from what it read before puts it back.
        let _held = self.inner.choosing.lock().await;
        let slot = self.slot(&name).await?;
        if !slot.external() {
            return Err(Error::conflict(not_external(&name)));
        }
        let updated = self.inner.journal.now_ms();
        let mut data = json!({ "slot": name, "adapter": EXTERNAL, "grace": grace });
        if let Some(project) = &slot.project {
            data["project"] = json!(project);
        }
        let (source, kept) = (Source::actor(by.actor()), grace.map(|ms| ms as i64));
        let row = name.clone();
        self.inner
            .journal
            .write(move |writing| {
                writing.transaction().execute(
                    "UPDATE slots SET grace = ?2, updated = ?3 WHERE name = ?1",
                    rusqlite::params![row, kept, updated],
                )?;
                writing.say("agent.slot.updated", source, data)?;
                Ok(())
            })
            .await?;
        let slot = Slot { grace, updated, ..slot };
        self.inner.presence.regrace(&name, slotted::external::grace_of(&slot));
        Ok(slot)
    }
}

/// Why `name`, an agent the factory starts, has no grace.
fn not_external(name: &str) -> String {
    format!(
        "`{name}` is an agent this factory starts: it is never connected, so how long it stays connected after its \
         last stream closes is said only of an external agent"
    )
}
