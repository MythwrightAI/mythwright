//! Somebody writing in a channel just now: a person with something in the
//! box, said to everybody else there as it is, so that the line over
//! where one writes can say who is typing. Said by the page each few
//! seconds while there is something written and not sent, and kept
//! nowhere: whoever hears it forgets it a moment after it was last said,
//! or when that person's message comes. Only a person is said to be
//! typing: an agent at work is said by its turn, and never as typing.
//!
//! It is said as anything of the channel is: to whoever may read
//! channels, and of one kept to its members to its members alone; of
//! one archived, nothing, since nothing is written there.

use kernel::{Error, Principal, PrincipalKind, Result, Source};
use serde_json::json;

use crate::channels::Channels;
use crate::kept::Reader;

impl Channels {
    /// Says that `by` is writing in the channel `reader` is leave to write
    /// in, under the message `thread` where they write in its thread.
    pub async fn typing(
        &self,
        reader: &Reader,
        channel: &str,
        thread: Option<&str>,
        by: &Principal,
    ) -> Result<()> {
        reader.writing()?;
        if by.kind != PrincipalKind::User {
            return Err(Error::invalid(
                "only a person is said to be typing: an agent at work is said by its turn",
            ));
        }
        let found = self.get(reader, channel).await?;
        if found.archived.is_some() {
            return Ok(());
        }
        let mut data =
            json!({ "channel": found.id, "name": found.name, "by": by.actor(), "by_name": by.name });
        let said =
            [("thread", thread), ("title", found.title.as_deref()), ("project", found.project.as_deref())];
        for (key, said) in said {
            if let Some(said) = said.filter(|said| !said.is_empty()) {
                data[key] = json!(said);
            }
        }
        let source = Source::actor(by.actor()).taking(found.takes(&[]).as_deref());
        self.journal.emit_ephemeral("channel.typing", source, data);
        Ok(())
    }
}
