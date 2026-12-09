# 0028: A reaction is kept beside what it is on, and heard as that is

## Status

proposed

## Date

2026-12-09

## Context

On 2026-12-08 the owner asked for emoji everywhere people write ("lets all add emoji support for messages, whether
its a comment, channel, discussion, etc."): emoji written in a message or a comment, and reactions on one. Card 36's
survey had found no reactions anywhere. Card 1168 asked for a spec first: where reactions are kept, what an agent's
reaction means, and where the picker's emoji come from and what they cost the client. Card 1177 then builds an
agent's ⏳ while it works and 👍 when it takes something up on these reactions (decision 0026).

What people write is kept in two ways. A message of a channel, a thread or a conversation is a row of `messages`
in the factory's own database. Something said on a record (a card's comment, a record's, a page's reply and what
answers it) is an event of the record's journal, `record.commented`, and its line of the record's history, which
an edit, a redaction and a deletion rewrite in place (`topics::comments`).

## Decision

- **A reaction is one emoji**, written as the characters themselves, kept in one form whichever way it was typed
  (`kernel::emoji`): `❤` and `❤️` are one reaction. A word, a shortcode or several emoji are refused.
- **On a message, a row each**, beside the message: `message_reactions` (message, emoji, who, their name, the
  channel, when). It goes into the Trash, comes back and goes for good with its channel, and is read with the
  message wherever the message is read.
- **On a comment, a field of its line**: `reactions` on the line of the record's history, the same place an edit is
  kept, read wherever the comment is read (the history, a card's comments, a page's replies). It is changed by
  reading, changing and writing the line again in one write, under the record's turn.
- **Who.** Whoever may read it, and either may write where it is (in the channel, or say something on the record)
  or holds `react`, which lets a key react and do nothing else; the owner holds it and gives it to whom they
  choose (a member and an agent react where they write). An agent reacts as itself, credited to itself (decision 0024).
- **Heard as what it is on.** `channel.reaction` is heard as a message is: by whoever reads the channel, and of a
  kept channel by its members alone; `comment.reacted` as a comment's change is: by whoever reads records, and of a
  private table by whoever reads it. Neither says what the message or the comment says. Each is said in the write
  that keeps the reaction.
- **The emoji offered** are those `ui/src/emoji.ts` already held for a page's icon, with a few more faces and
  hands, each with the words it is found by: 332, written in the source (some 12 kB before compression).
  Nothing is fetched. A shortcode is the first of an emoji's words, spaces written `_` (`:thumbs_up:`). Any other
  emoji is still written or reacted with where it is typed or pasted.

## Reasons

- A message is a row and a comment is a line; a reaction kept where each already is goes wherever it goes, and is
  read wherever it is read, with no new place to keep in step (the Trash, a copy of the factory, a project's journal
  moved apart).
- A row a reaction on a message lets card 1177 ask which messages an agent marked with ⏳ by an index, across
  channels (`message_reactions_actor`).
- Hearing a reaction as its message or comment is heard is the rule already kept for pins, attachments taken off,
  and comment edits: nothing new for whoever reads the events to learn.
- One form for each emoji keeps a count honest whatever keyboard typed it.

## Alternatives considered

- **One table of every reaction, messages and comments together, in the factory's database.** A comment's reaction
  would be kept in another file than its comment when a project's journal is apart, and could not be one write with
  its event; the Trash and a move would each have to carry it.
- **A JSON field on the message's row.** Two reactions at once would each rewrite the whole field, and nothing could
  ask which messages one person marked without reading every message.
- **Reactions as events only, folded when read.** Every read of a channel would fold its events, which housekeeping
  may take away.
- **The full Unicode emoji list.** Some 3,700 emoji with their names would be fetched or generated from a file this
  machine does not have, and would add about ten times the size to the client; a person types or pastes any emoji
  the picker does not offer.

## Consequences

- A comment's reactions are on its history line: a comment said a moment ago, whose line the keeper of histories
  has not written yet, has its line written as it is reacted to, as an edit does.
- A reaction made with a key is named by the key's name, as what the key says is.
- A blueprint reacts to a message with the action `message.react`, as whoever it runs as. Card 1177 builds an
  agent's ⏳ and 👍 as a blueprint on it; the same action for a comment, and listing what an agent marked across
  channels and cards, are part of that card.
- The emoji offered are a curated list: an emoji added there is offered everywhere from then on.

## Where it lives

- `crates/kernel/src/emoji.rs` (one emoji, one form), `crates/talk/src/reacted.rs` and `message_reactions`
  (`crates/talk/src/schema.rs`), `crates/topics/src/reacted.rs`, the events in `crates/talk/src/events.rs` and
  `crates/topics/src/events.rs`.
- The routes in `crates/channelled/src/reacted.rs` and `crates/api/src/routes/collab.rs`; `mw react`, `unreact`
  and `reactions` (`crates/commanded/src/reacted.rs`).
- `ui/src/reactions.ts`, `ui/src/views/reactions.tsx`, `ui/src/views/emojipicker.tsx`, `ui/src/emoji.ts`.
- The API suite's `reacted.rs`, the command line's `reacted.rs`, and the client check `reactions.mjs`.
