//! A message posted under a grant (decision 0029): the message route's opt-in, and the only reader of the voucher
//! (`people::Voucher`) the layer in front of every route put on the request beside who is asking.
//!
//! The request is the agent's own, and the message is the agent's. It is let through only where the channel is the
//! grant's, the agent is a member of it (decision 0012: it says things only where it is itself), the message is words
//! alone, it names exactly the one member the grant addresses and nobody else (`talk::channels::mentions`, the rule a
//! council matches its own name by), and the grant's giver may write in that channel now, at rest, asked once here
//! and kept nowhere. Each refusal before the write is written down under the grant and not counted.
//!
//! **Counted before the message is written.** A request let through is a use of the grant, counted then in one
//! write with what is said of it (`Grants::begin_use`), and the message is written after. Whatever happens after
//! that, the use stays counted, since the message may have been made: one that fails is closed as `failed`, one cut
//! by a stop as `stopped` as the daemon starts again.

use axum::Json;
use kernel::{Error, Principal};
use serde_json::{Value, json};
use studio::channels::{Vouched, mentions};
use studio::granted::Voucher;

use crate::{ApiResult, App};
use kernel::body::text;

/// Posts `body` in `channel` as `who`, an agent, under the grant `voucher` says.
pub(crate) async fn post(
    app: &App,
    who: &Principal,
    channel: &str,
    body: &Value,
    voucher: Voucher,
) -> ApiResult<Json<Value>> {
    let grants = &app.studio.grants;
    let said = match let_through(app, who, channel, body, &voucher).await {
        Ok(said) => said,
        Err(refused) => {
            let _ = grants.refused(&voucher.grant, &refused.message).await;
            return Err(refused.into());
        }
    };
    let used = grants.begin_use(&voucher.grant).await?;
    let vouched = Vouched {
        for_actor: voucher.giver.clone(),
        for_name: voucher.giver_name.clone(),
        grant: voucher.grant.clone(),
    };
    let place =
        studio::Place { thread: text(body, "thread"), vouched: Some(&vouched), ..studio::Place::default() };
    match app.studio.channels.post_at(&voucher.channel, who, said, place).await {
        Ok(message) => {
            let _ = grants.close_use(&used, "made", Some(&message.id), None).await;
            Ok(Json(json!(message)))
        }
        Err(failed) => {
            let _ = grants.close_use(&used, "failed", None, Some(&failed.message)).await;
            Err(failed.into())
        }
    }
}

/// The words to post, where everything a grant takes holds; the refusal, in a sentence, where anything does not.
async fn let_through<'a>(
    app: &App,
    who: &Principal,
    channel: &str,
    body: &'a Value,
    voucher: &Voucher,
) -> Result<&'a str, Error> {
    let channels = &app.studio.channels;
    let reader = channels.may_write(channel, who).await?;
    let found = channels.get(&reader, channel).await?;
    if found.id != voucher.channel {
        return Err(Error::denied(format!(
            "this grant is for another channel than #{}: a message under it is posted there alone",
            found.name
        )));
    }
    if !found.members.iter().any(|member| member.actor == who.actor()) {
        return Err(Error::denied(format!(
            "{} says things under a grant only where it is a member, and is not one of #{}",
            who.name, found.name
        )));
    }
    let more: Vec<&str> = ["attachments", "reply_to", "mark", "top"]
        .into_iter()
        .filter(|field| {
            body.get(*field)
                .is_some_and(|said| !said.is_null() && *said != json!([]) && *said != json!(false))
        })
        .collect();
    if !more.is_empty() {
        return Err(Error::invalid(format!(
            "a message under a grant is words alone, and this one says `{}` too: post the words, or post as yourself",
            more.join("`, `")
        )));
    }
    let said = text(body, "body").ok_or_else(|| Error::invalid("`body` is needed: the words to say"))?;
    if mentions(said) != [voucher.naming.clone()] {
        return Err(Error::denied(format!(
            "a message under this grant addresses @{} and nobody else: name @{} once, and no other member, bot or \
             council",
            voucher.naming, voucher.naming
        )));
    }
    // The giver's authority, asked once, now, as they hold it at rest, and dropped.
    let giver = app.studio.identity.holder(&voucher.giver).await?;
    let may = match &giver {
        Some(giver) => channels.may_write(&found.id, giver).await.is_ok(),
        None => false,
    };
    if !may {
        return Err(Error::denied(format!(
            "{} may not write in #{} now, so nothing is said there for them",
            voucher.giver_name, found.name
        )));
    }
    Ok(said)
}
