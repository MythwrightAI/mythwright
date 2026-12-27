//! Whether what came of an ask is said in the channel it was asked from,
//! by the factory's bot, as things stand when it is decided.
//!
//! An ask an agent made in a turn of its own there is kept with `own` in
//! its place, set by the route that takes it from the turn's row and by
//! nothing the agent says (`channelled::asked::place_of`). It is answered
//! there on the leave of whoever asked the agent there, as the agent's own
//! answer is, and none of the channels' scopes is asked of it: only that
//! it can act, is in the channel, opens its project, and that the channel
//! is not archived ([`talk::Channels::may_be_told`]).
//!
//! Every other ask, one from before asks kept that among them, is said
//! where it was asked only while its asker may write there.

use kernel::Result;
use kernel::approvals::Status;
use talk::Reader;

use crate::{Ask, Asks};

impl Asks {
    /// Leave to say what came of `ask` in the channel it was asked from:
    /// nothing where it is to be told in its asker's inbox.
    pub(crate) async fn may_tell_there(&self, ask: &Ask) -> Result<Option<Reader>> {
        let Some(channel) = ask.place["channel"].as_str() else { return Ok(None) };
        let asker = ask.asker();
        let now = asker.key.as_ref().map_or_else(|| asker.actor(), |key| format!("key:{key}"));
        // As what they hold now.
        let Some(holder) = self.studio.identity.holder(&now).await? else { return Ok(None) };
        let channels = &self.studio.channels;
        // One its asker took back, its command answered already: said there it would be the agent having the bot
        // speak, and giving itself a turn, as often as it asks and takes back. So that takes writing there.
        let own = ask.place["own"] == true && ask.status() != Status::Withdrawn;
        let leave = match own {
            true => channels.may_be_told(channel, &holder).await,
            false => channels.may_write(channel, &holder).await,
        };
        Ok(leave.ok())
    }
}
