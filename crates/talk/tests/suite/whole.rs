//! Somebody's whole box, in the inbox and on the bell: what a test of the
//! machinery that every line shares reads, whichever of the two a line is
//! on (a person's line of something that names them, or of what they
//! follow, is on the bell; what waits on them is in the inbox).

use kernel::Principal;
use talk::Channels;
use talk::inbox::{Inbox, Line};
use talk::inboxed::Shown;

/// How many lines wait unread in `by`'s box, in the inbox and on the bell.
pub(crate) async fn waiting(inbox: &Inbox, by: &Principal) -> u64 {
    inbox.unread(by).await.unwrap() + inbox.notices_unread(by).await.unwrap()
}

/// Every line of `by`'s box they are shown (put away too with `all`), the
/// latest told first, and of those told at once the one told last (a line's id says when it was made).
pub(crate) async fn whole(inbox: &Inbox, by: &Principal, all: bool) -> Vec<Line> {
    let mut lines = inbox.notices(by, None, talk::bell::WINDOW, all).await.unwrap().0;
    lines.extend(inbox.list(by, all).await.unwrap());
    lines.sort_by(|a, b| (b.raised, &b.id).cmp(&(a.raised, &a.id)));
    lines
}

/// The same, as `by` is shown each, and how many wait unread.
pub(crate) async fn shown(channels: &Channels, by: &Principal, all: bool) -> (Vec<Shown>, u64) {
    let (mut lines, unread, _) = channels.notices_of(by, None, talk::bell::WINDOW, all).await.unwrap();
    let (boxed, waits) = channels.inbox_of(by, all).await.unwrap();
    lines.extend(boxed);
    lines.sort_by(|a, b| (b.line.raised, &b.line.id).cmp(&(a.line.raised, &a.line.id)));
    (lines, unread + waits)
}
