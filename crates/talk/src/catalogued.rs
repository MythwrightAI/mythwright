//! A form of the command line's catalogue said to the factory's bot in a channel (card 1636): its request made
//! where the command line's is (`catalogue`), held to the channel, sent through the daemon's own routes as whoever
//! said it, held to the least of what they hold, what the form reaches and the bot's ceiling (`bidden::answer`), and
//! what came of it said as the form says it for every reader of the channel. Nothing here knows what one form is.

use kernel::Principal;

use crate::bidden::Routes;
use crate::taken::Said;

/// Does `command` with what was `said`, as `who`, in `place`: what is said back, or what is said of why it was not.
pub(crate) async fn run(
    command: &catalogue::Command,
    said: &Said,
    routes: &dyn Routes,
    who: &Principal,
    place: &catalogue::Place<'_>,
) -> Result<String, String> {
    let Some(channel) = command.channel.as_ref() else {
        return Err(format!("`{}` is said in a terminal, and not in a channel.", command.key));
    };
    let request = (channel.request)(said, place)?;
    match routes.request(who, request).await {
        Ok(answer) => Ok((channel.answered)(said, &answer)),
        Err(refused) => Err((channel.refused)(said, &refused)),
    }
}
