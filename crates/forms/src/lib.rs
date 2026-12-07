//! Sending a form, and saying who may (card 926, F3; `docs/design/forms.md`,
//! decisions 0001 and 0002).
//!
//! **Who sends.** A person in a session: never a key, however narrowed (a
//! key's actor is its maker), nor an agent, a device or a caller (S3). They
//! are let in by the table (whoever may change it, S1) or by the form: its
//! `senders` name every member, them, or a group they are in (S2), and the
//! leave lapses with whoever last said so (`granted_by`), asked at every
//! send whether they may change the table still (S6).
//!
//! **What is written.** Only what the form asks: an answer to a field it
//! does not ask is refused, and nothing is written (the gap @design's
//! second round found: opus-3, fable-1, fable-2). The answers are checked
//! as the table checks a row's fields before anything else is asked, so a
//! refusal names only fields the form asks; the form is checked again as
//! it was saved (C1 to C6); then the row is added by the one add path every
//! row takes past its gate (`studio::Records::added`, S7), with the form
//! marked on its `record.created` and `form.sent` said to the sender alone
//! in the same write. On a private table the sender is let in to write the
//! row and never to read it (S5): no answer says a row's id or anything of
//! the table but what they sent.
//!
//! **How often** (F4, `limited`): counted, and the send kept, in the row's own write; past the limit, its own
//! sentence and when the next is taken, said only to somebody the form lets in and whose answers were taken.
//!
//! **What you sent** (F9, `sent`): a sender's own sends, read from the `form.sent` said to them alone, never from
//! the rows.
//!
//! **One sentence for every miss.** A project, table or form that is not
//! there, a form not shared, not theirs to send, broken since it was saved
//! or let in by somebody who may no longer, and anything the add path
//! refuses past the answers' own check: each is [`not_here`], one sentence
//! and one status, so a sender learns nothing of a table they may not read
//! (fable-2).

use journal::Writing;
use kernel::principal::PrincipalKind;
use kernel::{Error, Principal, Result, Source};
use serde_json::{Map, Value, json};
use studio::collections::Say;
use studio::{Collection, Studio, View};
use typed::forms::Form;

pub mod events;
pub mod limited;
pub mod read;
pub mod sent;

pub use limited::{Over, Unsent};

/// What `senders` says to let in every member of the factory.
pub const MEMBERS: &str = "members";
/// The most the answers of one send may come to, as JSON: what is said back to the sender in `form.sent` is no
/// bigger (council round 2, sonnet-5).
pub const MOST_SENT: usize = 64 * 1024;

/// The one sentence every miss is told in (S6): whether the form is there and whose it is are never told apart.
pub fn not_here(id: &str) -> Error {
    Error::not_found(format!("There is no form `{id}` here, or it is not yours to send"))
}

/// Whether `who` is a person in a session (S3): what a form is sent, and its senders said, as.
fn in_a_session(who: &Principal) -> bool {
    who.kind == PrincipalKind::User && who.key.is_none()
}

/// The table and the form shared as `id` in it, where both are there.
async fn found(studio: &Studio, project: &str, table: &str, id: &str) -> Option<(Collection, View, Form)> {
    let table = studio.collections.get(project, &kernel::text::slug(table)).await.ok()?;
    let (view, form) = typed::forms::shared(&table, id)?;
    let (view, form) = (view.clone(), form.clone());
    Some((table, view, form))
}

/// Whether the form's `senders` let `who` in (S2).
fn admitted(studio: &Studio, form: &Form, who: &Principal) -> bool {
    let actor = who.actor();
    let groups: Vec<String> =
        studio.identity.grouped().of(&actor).into_iter().map(|group| format!("group:{}", group.id)).collect();
    form.senders.iter().any(|one| one == MEMBERS || *one == actor || groups.contains(one))
}

/// Whether whoever let the senders in may change the table still (S6): one who may not, or is no longer there,
/// lets nobody in.
async fn granted(studio: &Studio, table: &Collection, form: &Form) -> bool {
    let Some(granter) = form.granted_by.as_deref() else { return false };
    match studio.identity.holder(granter).await {
        Ok(Some(held)) => table.may_change(&held).is_ok(),
        _ => false,
    }
}

/// Who is let at a form: the table and the form, and whether they may change the table (S1); anybody else the
/// form's senders let in, while whoever let them may change the table still (S2, S6). Every miss is [`not_here`].
/// Whether the form can still be sent is not asked here: a send refuses a broken form as a miss, and reading it tells
/// whoever may change the table why (F5).
pub(crate) async fn let_in(
    studio: &Studio,
    (project, table, id): (&str, &str, &str),
    who: &Principal,
) -> Result<(Collection, Form, bool)> {
    if !in_a_session(who) {
        return Err(not_here(id));
    }
    let Some((table, _, form)) = found(studio, project, table, id).await else { return Err(not_here(id)) };
    let changes = table.may_change(who).is_ok();
    if !changes && !(admitted(studio, &form, who) && granted(studio, &table, &form).await) {
        return Err(not_here(id));
    }
    Ok((table, form, changes))
}

/// Sends the form `id` of `project`'s `table` as `who`, with `answers` by each question's field: the row added,
/// answered with when and what was sent, never the row's id, and the sends left where the form's limit is each
/// person's. Past the limit, [`Unsent::Over`]; every other refusal is a sentence ([`Unsent::Refused`]).
pub async fn send(
    studio: &Studio,
    (project, table, id): (&str, &str, &str),
    answers: &Value,
    who: &Principal,
) -> std::result::Result<Value, Unsent> {
    let (table, form, _) = let_in(studio, (project, table, id), who).await?;
    if form.check(&table).is_err() {
        return Err(not_here(id).into());
    }
    let fields = answered(&form, answers)?;
    // Each answer as the table checks a field of a row, before anything else is asked: only asked fields are here,
    // so what is refused names one of them.
    typed::fields::check(&table, fields.clone())?;
    let at = studio.collections.journal_of(&table.project).now_ms();
    let sent =
        json!({ "project": table.project, "table": table.name, "form": id, "at": at, "answers": fields });
    let source = Source::actor(who.actor()).taking(Some(&kernel::principal::own(&who.actor())));
    let told = sent.clone();
    // Counted and kept in the row's own write (F4): what it counted comes back through the cell.
    let cell = limited::Cell::default();
    let (counted, of, actor, limit) = (
        cell.clone(),
        (table.project.clone(), table.name.clone(), id.to_string()),
        who.actor(),
        form.limit.clone(),
    );
    let also: studio::whole::Also = Box::new(move |writing: &mut Writing<'_>| {
        limited::count(writing, (&of.0, &of.1, &of.2), (&actor, limit.as_ref(), at), &counted)?;
        writing.say("form.sent", source, told)?;
        Ok(())
    });
    let added = studio.records.added(&table, fields.clone(), who, None, Some((id.to_string(), also)));
    let taken = added.await;
    let counted = cell.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
    if let Some(over) = counted.over {
        return Err(Unsent::Over(over));
    }
    taken.map_err(|_| not_here(id))?;
    let mut answer = json!({ "sent": true, "at": at, "answers": fields });
    if let Some(left) = counted.left {
        answer["left"] = json!(left);
    }
    Ok(answer)
}

/// The answers as a row's fields: each a field the form asks, every question it needs answered, and no more than
/// [`MOST_SENT`] in all; refused in a sentence that names only what the form asks.
fn answered(form: &Form, answers: &Value) -> Result<Map<String, Value>> {
    let asked: Vec<&str> = form.questions.iter().map(|question| question.field.as_str()).collect();
    let Some(answers) = answers.as_object() else {
        return Err(Error::invalid(format!(
            "`answers` is each question's field with what it is answered: this form asks {}",
            asked.join(", ")
        )));
    };
    if answers.keys().any(|field| form.asks(field).is_none()) {
        return Err(Error::invalid(format!(
            "this form asks {} and nothing else: answer those alone, and nothing was written",
            asked.join(", ")
        )));
    }
    let said = |value: Option<&Value>| value.is_some_and(|value| !value.is_null() && *value != json!(""));
    if let Some(question) =
        form.questions.iter().find(|question| question.required && !said(answers.get(&question.field)))
    {
        let called = if question.ask.is_empty() { &question.field } else { &question.ask };
        return Err(Error::invalid(format!("`{called}` is to be answered")));
    }
    if serde_json::to_string(answers).map_or(0, |text| text.len()) > MOST_SENT {
        return Err(Error::invalid(format!(
            "what was answered comes to more than {} KB, which is more than one send takes",
            MOST_SENT / 1024
        )));
    }
    Ok(answers
        .iter()
        .filter(|(_, value)| !value.is_null())
        .map(|(field, value)| (field.clone(), value.clone()))
        .collect())
}

/// Says who may send the form `id` of `project`'s `table`: `members`, `user:<id>` or `group:<id>` each, said by a
/// person in a session who may change the table (its reading included), who is its granter from now (S6). In the
/// write that keeps it, said as `form.senders` to whoever may read the table.
pub async fn senders(
    studio: &Studio,
    (project, table, id): (&str, &str, &str),
    senders: &[String],
    who: &Principal,
) -> Result<View> {
    if !in_a_session(who) {
        return Err(not_here(id));
    }
    let Some((found, _, _)) = found(studio, project, table, id).await else { return Err(not_here(id)) };
    if found.may_change(who).is_err() {
        return Err(not_here(id));
    }
    // C8: each names something that is there.
    let mut said: Vec<String> = Vec::new();
    for one in senders.iter().map(|one| one.trim()) {
        let there = match one.split_once(':') {
            None => one == MEMBERS,
            Some(("user", account)) => studio.identity.account(account).await.is_ok(),
            Some(("group", group)) => studio.identity.grouped().all().iter().any(|known| known.id == group),
            Some(_) => false,
        };
        if !there {
            return Err(Error::invalid(format!(
                "`{one}` is nobody who may send a form: say `{MEMBERS}`, `user:<id>` of a person, or `group:<id>` of a group"
            )));
        }
        if !said.iter().any(|kept| kept == one) {
            said.push(one.to_string());
        }
    }
    let (wanted, actor, reads) = (id.to_string(), who.actor(), found.reads.clone());
    let changed = studio.collections.change_views(project, &found.name, who, move |collection| {
        let at = collection
            .views
            .iter()
            .position(|view| view.form.as_ref().and_then(|form| form.id.as_deref()) == Some(wanted.as_str()));
        let Some(form) = at.and_then(|at| collection.views[at].form.as_mut()) else {
            return Err(not_here(&wanted));
        };
        let was = std::mem::replace(&mut form.senders, said.clone());
        form.granted_by = Some(actor.clone());
        let data = json!({
            "project": collection.project, "table": collection.name, "form": wanted,
            "senders": said, "was": was, "by": actor,
        });
        let say = Say::new("form.senders", (Source::actor(actor.clone()).taking(reads.as_deref()), data));
        Ok((collection.views[at.unwrap_or_default()].clone(), vec![say]))
    });
    let table = changed.await?;
    let view = table
        .views
        .into_iter()
        .find(|view| view.form.as_ref().and_then(|form| form.id.as_deref()) == Some(id));
    view.ok_or_else(|| not_here(id))
}

/// Adds what is said of forms to what a factory says.
pub fn register(registry: &mut runner::Registry) {
    registry.emits(events::events());
}
