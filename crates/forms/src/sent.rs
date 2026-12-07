//! What you sent (card 1028, F9): a sender's own sends of a form, read from the `form.sent` events said to them alone
//! in each send's write, never from the table's rows. So it shows only what they sent, as they sent it, and nothing
//! of a table they may not read: a row changed or removed since is not seen here, and nobody's sends but the
//! asker's are, whoever asks (the factory's owner and whoever may change the table among them, who may read the rows
//! and are not told anybody's `form.sent`). It is asked through the form's own door (`let_in`, and a broken form a
//! miss to whoever may not change the table, as reading it is), and every miss is the form's one sentence.
//!
//! It goes as far back as the project's journal keeps its events: what a prune took is not here.

use journal::EventQuery;
use kernel::{Principal, Result};
use serde_json::{Value, json};
use studio::Studio;

use crate::{let_in, not_here};

/// The most sends one answer holds; `more` says where there are older ones, read from `before`.
pub const MOST: usize = 50;
/// How many of a project's `form.sent` events are read at once while looking for the asker's.
const PAGE: usize = 500;

/// `who`'s own sends of the form `id` of `project`'s `table`, newest first: each its place (`seq`), when (`at`) and
/// what was answered (`answers`), at most [`MOST`] of them before the place `before` where one is said, and `more`
/// where there are older ones.
pub async fn sent(
    studio: &Studio,
    (project, table, id): (&str, &str, &str),
    who: &Principal,
    before: Option<u64>,
) -> Result<Value> {
    let (table, form, changes) = let_in(studio, (project, table, id), who).await?;
    if !changes && form.check(&table).is_err() {
        return Err(not_here(id));
    }
    let journal = studio.collections.journal_of(&table.project);
    let actor = who.actor();
    // Theirs alone: said by them, of this project's form by its id, which is its project's alone (C2) and stays as its
    // table is renamed; and as the stream would hand it to them, which the one question answers (`may_tell`: a
    // `form.sent` is kept to its sender), so that nothing here is told that is not told there.
    let theirs = |event: &kernel::Event| {
        event.source.actor.as_deref() == Some(actor.as_str())
            && event.data["project"] == json!(table.project)
            && event.data["form"] == json!(id)
            && journal.may_tell(who, event)
    };
    let mut found = Vec::new();
    let mut at = before.unwrap_or(0);
    loop {
        let query = EventQuery {
            topics: "form.sent".into(),
            before: at,
            limit: PAGE,
            newest_first: true,
            ..Default::default()
        };
        let page = journal.read(query).await?;
        found.extend(page.iter().filter(|event| theirs(event)).map(
            |event| json!({ "seq": event.seq, "at": event.data["at"], "answers": event.data["answers"] }),
        ));
        match page.last() {
            Some(last) if page.len() == PAGE && found.len() <= MOST && last.seq > 1 => at = last.seq,
            _ => break,
        }
    }
    let more = found.len() > MOST;
    found.truncate(MOST);
    Ok(json!({ "sent": found, "more": more }))
}
