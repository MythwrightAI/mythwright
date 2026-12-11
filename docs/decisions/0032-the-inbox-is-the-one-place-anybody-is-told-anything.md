# 0032: The inbox is the one place anybody is told anything

## Status

accepted

## Date

2026-12-11

## Context

Card 741 split a person's box in two: the inbox, for what waits on them
(an approval, a review asked, a question put to them), and the bell, for
news ("simple messages like 'new card added to mythwright board'"), with
nothing in both. A line was put on one shelf or the other as it was told
(`inbox.bell`), each with a count of its own, a route of its own
(`/api/notices`), a command of its own (`mw notices`) and, in the client, a
place of its own: the bell at the top right, then (card 1255) a
Notifications line at the inbox's head, then (card 1293) only a command
and a key. It was recorded in `docs/working/inbox.md`, not in this ledger.

The owner, 2026-12-11, after card 1293 left notifications reachable only by
the keyboard: "just ditch notifications, just make the inbox be the primary
notification center essentially" (card 1307).

## Decision

There is one box and one count. Every notice, said from an event by a kind
of notice, is a line of the inbox of whoever the kind says is told, beside
what waits on them, read, made unread, put away and saved as any line, and
counted in the inbox's one unread count and its dot on the rail. Which
kinds reach somebody is still theirs to say, a project's or as they ship,
and is now called What you are told (System, and the Inbox's gear;
`mw inbox kinds`, `mw inbox on|off|usual`). The bell's shelf, its count,
`/api/notices`, `mw notices`, the notifications panel, Show notifications
and Alt, Shift and N are gone, with no alias. What the bell kept is carried
into the inbox by a table step, read or unread and put away as it was.

## Reasons

- The owner asked for it, in the words above.
- Two shelves meant two places to look and two counts, and once the bell
  had no place on the screen, news nobody could see without knowing a key.
- What decides whether a person is told something is the same either way
  (the kinds and their choices, whether they may read what it is of); only
  where it was listed differed, so one list loses nothing the split gave.

## Alternatives considered

- **Keep the bell, and show it again in the inbox's panel** (as cards 1255
  and 1293 did, a line over Saved). Two lists and two counts still, which
  the owner asked to be rid of.
- **Keep `/api/notices` answering from the inbox, and `mw notices` as an
  alias.** Nobody depends on them yet, and the rule until the program is
  public is to rename outright: a second door to the same lines is one more
  thing to keep and explain.
- **Drop the `bell` column.** Nothing reads it now; the step sets it to 0
  and drops its index. Dropping it would touch what a channel in the Trash
  keeps of its lines, for no gain.

## Consequences

- What the inbox lists grows by every notice a person turned on; the kinds
  of the work's news stay off as they ship (card 760), so it grows only by
  choice.
- An agent is still told no notice: what is addressed to it waits on it.
- `inbox.told`, `.read`, `.unread` and `.away` say one count, `unread`;
  nothing says `bell` or `notices` any more.
- A program from before that left lines on the bell starts on this one
  with them in the inbox (`talk::notices::INBOXED`, `contract/steps.txt`
  `inbox 8`).

## Where it lives

`crates/talk/src/inbox.rs` and `notices.rs` (`told_of`, `INBOXED`),
`crates/channelled/src/inbox.rs` (`/api/inbox/kinds`,
`/api/inbox/chosen`), `crates/commanded/src/noticed.rs` (`mw inbox kinds`,
`on`, `off`, `usual`, `kind`), `ui/src/views/inbox.tsx` (a notice drawn and
opened), `ui/src/views/noticespanel.tsx` (What you are told);
`docs/working/inbox.md`, *The inbox and what you are told*; the API suite's
`notices.rs`, the CLI suite's `noticed.rs`, `ui/scripts/notices.mjs`.
