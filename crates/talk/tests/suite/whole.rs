//! Somebody's whole box: what a test of the machinery that every line
//! shares reads. Every line is in the inbox (card 1307: the bell that was a
//! shelf of its own is gone), so this is the inbox read whole.

use kernel::Principal;
use talk::Channels;
use talk::inbox::{Inbox, Line};
use talk::inboxed::Shown;

/// How many lines wait unread in `by`'s box.
pub(crate) async fn waiting(inbox: &Inbox, by: &Principal) -> u64 {
    inbox.unread(by).await.unwrap()
}

/// Every line of `by`'s box they are shown (put away too with `all`), the
/// latest told first, and of those told at once the one told last (a line's id says when it was made).
pub(crate) async fn whole(inbox: &Inbox, by: &Principal, all: bool) -> Vec<Line> {
    let mut lines = inbox.list(by, all).await.unwrap();
    lines.sort_by(|a, b| (b.raised, &b.id).cmp(&(a.raised, &a.id)));
    lines
}

/// The same, as `by` is shown each, and how many wait unread.
pub(crate) async fn shown(channels: &Channels, by: &Principal, all: bool) -> (Vec<Shown>, u64) {
    let (mut lines, waits) = channels.inbox_of(by, all).await.unwrap();
    lines.sort_by(|a, b| (b.line.raised, &b.line.id).cmp(&(a.line.raised, &a.line.id)));
    (lines, waits)
}
