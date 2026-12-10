//! Grants as the daemon reads them (decision 0029): whether one has ended,
//! worked out where it is read and latched (`people::granted`).
//!
//! What a grant says of itself (its date, its uses) is `people`'s to read;
//! what it rests on beside (its giver's account, its agent's slot, its
//! channel) is read here, where all of them are known.

use people::Grant;

use crate::state::App;

/// `grant` as it stands now: ended, and said so, where it is live and
/// something says it has ended; as it was otherwise.
pub(crate) async fn settled(app: &App, grant: Grant) -> Grant {
    if !grant.live() {
        return grant;
    }
    let why = match grant.due(app.journal.now_ms()) {
        Some(why) => Some(why.to_string()),
        None => gone(app, &grant).await,
    };
    match why {
        Some(why) => app.studio.grants.end(&grant.id, &why).await.unwrap_or(grant),
        None => grant,
    }
}

/// What a grant rested on that is gone: its giver, its agent, its channel.
async fn gone(app: &App, grant: &Grant) -> Option<String> {
    let giver = grant.giver.strip_prefix("user:").unwrap_or(&grant.giver);
    if app.studio.identity.account(giver).await.is_err() {
        return Some("its giver went".into());
    }
    if app.agents.slot(&grant.agent).await.is_err() {
        return Some("its agent went".into());
    }
    let reader = studio::Channels::daemon("whether the channel a grant is for is there");
    if app.studio.channels.get(&reader, &grant.channel).await.is_err() {
        return Some("its channel went".into());
    }
    None
}
