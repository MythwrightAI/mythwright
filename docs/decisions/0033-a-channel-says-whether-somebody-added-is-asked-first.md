# 0033: A channel says whether somebody added is asked first

## Status

proposed

## Date

2026-12-12

## Context

Until card 278 a person added to a channel was in it at once, and told
nothing: they found the channel in their list. An invitation to register
named no channel, so somebody invited from a channel's Add or invite
dialog had to be added again once they had registered.

The owner, 2026-11-22: "When somebody is added or invited to a channel,
they get a line in their inbox that opens the channel. Each channel says
how its invitations go, set by whoever made it (or whoever may manage
it): (a) added straight away, and the line tells them and links to the
channel; or (b) asked first: the line offers Accept and Decline, and they
join the channel only on Accept." The inbox is the one place anybody is
told anything (0032).

## Decision

A channel keeps how its invitations go (`channels.asks_first`), set by its
managers, added straight away unless said. Added straight away, the
person is in the channel in the write that tells their inbox. Asked first,
the daemon keeps an invitation (`channel_invites`) told in their inbox,
and they join only on accepting it, in the write that says so; it waits a
week, and is withdrawn by whoever manages the channel, or by whoever made it
while they may still write there: once made it is the channel's, so one
whose maker has left the channel stands (card 1349). An agent
is brought in straight away whatever the channel says. An invitation to
register keeps the channels it names, read as the account is made, and
adds or asks as each channel says then.

## Reasons

- The owner asked for it, in the words above.
- Philosophy 0001 and 0003: how a channel takes people in is a setting its
  managers change while the factory runs, not a constant.
- Philosophy 0002: every invitation, answer and change of the setting is
  an event, and the invitations are rows that can be read and listed.
- An agent the factory starts has no inbox, and nothing an agent does
  anywhere is accepting something: asking one first would hold it out of
  the channel for ever.

## Alternatives considered

- **A setting of the factory's, for every channel.** The owner asked for
  one per channel: a private channel may want consent where an open one
  does not.
- **The invitation kept as an inbox line alone** (its state in the line).
  A line is its owner's alone and is put away at will; who is invited is
  the channel's to list and to withdraw, so it is a row of the channel's,
  with the line pointing at it.
- **Registration bringing channels in a second write after the account.**
  A stop between the two would leave the person outside with nothing owing
  it; read in the account's own write it is one or the other.

## Consequences

- Adding a person to a channel that asks first answers with an invitation
  beside the channel, not a member.
- `people` keeps what an invitation brings as words it does not read
  (`invites.brings`), and whatever keeps channels is installed to read it
  (`people::Arriving`), since `people` comes before `talk`.
- An invitation goes into the Trash with its channel, and is copied with
  the factory.

## Where it lives

`crates/talk/src/invited.rs`, `crates/people/src/arriving.rs`,
`crates/studio/src/arrivals.rs`, `crates/channelled/src/invitations.rs`,
`crates/commanded/src/invited.rs`, `ui/src/invited.ts`,
`ui/src/views/invitations.tsx`; docs/working/channels.md, *Invitations*.
