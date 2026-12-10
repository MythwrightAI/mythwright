# 0029: The factory's own emoji are rows of its own, with their pictures, and are written by name

## Status

proposed

## Date

2026-12-09

## Context

On 2026-12-09 the owner asked, of the emoji picker, "can we make it so people can add their own emojis?" (card
1253). The picker offered the 332 built-in emoji of `ui/src/emoji.ts`; decision 0028 had settled that a reaction is
one emoji written as the characters themselves, and refused a shortcode. An emoji people add has no characters: it is
a name and a picture, and it has to go wherever an emoji goes (a message, a reply, a comment, a page's text, a
reaction), be added and removed by people with a scope of its own, go through the Trash, and read as something
sensible to whoever cannot see it.

## Decision

- **Kept by the factory, for everybody**: a row each of `emoji` in the factory's own database (`emojis`), as the
  themes offered to everybody and the workspaces are, whatever project anybody is in. The row holds the name, the
  picture itself (at most 256 KB: a PNG, a GIF, a WebP or an SVG, told by its bytes), what it is, and who added it and
  when.
- **Written by name.** Where people write, one is `:name:`, kept as those characters; the client draws it as its
  picture where the reader sees the factory's emoji, and anybody else reads the name. A reaction may be one of them
  too, kept as `:name:` (`kernel::emoji::reacted`): this widens 0028's first point, which still holds for every
  emoji that has characters. Put on while the factory has it, asked in the write that puts it on a message.
- **Who.** `emoji:read` sees them and their pictures; `emoji:write` adds one, and removes one's own; removing
  another's takes `admin` too. A member holds both; an agent neither until given them; a published site's reader
  neither.
- **Removed into the Trash** (`Kind::Emoji`): the row stays, marked with its Trash row in one write, its name held
  until it is given back or deleted for good. Each addition, removal and return is an event heard by `emoji:read`.

## Reasons

- Kept by the factory, one emoji means the same everywhere, as the built-in ones do; kept by a project, a message
  of a workspace's channel would draw another emoji than a card's comment.
- Its picture in its row makes the name, the picture and the event one write, and the Trash, a copy of the factory
  and a move of it carry it with no file to keep in step. An emoji is small; an attachment, kept as a file, is not.
- Written by name, nothing that was written changes when one is removed or given back: what was said stays as it
  was said, and is drawn as the factory stands now. Whoever may not see the factory's emoji still reads what was
  meant.
- Its own scope keeps adding one apart from writing messages: a key that posts need not add emoji, and an agent adds
  none unless somebody chose that it may.

## Alternatives considered

- **Pictures as files beside the rows, as attachments are.** Two places to keep in step for the Trash and for a copy,
  for things a few kilobytes large.
- **Emoji written as a private character or an id in the text.** What was written would say nothing to anybody who
  reads it outside the client (`mw read`, an agent, a published page), and a removed one would leave a box.
- **Emoji kept by a workspace.** People in two workspaces would have two sets, and a conversation, which is no
  workspace's, none.
- **Refusing every word a built-in emoji is found by as a name.** About a thousand words, `ok`, `done` and `new`
  among them; only each built-in's own name (its shortcode) is refused, and the composer keeps a typed name of the
  factory's own as it is rather than taking another word's emoji.

## Consequences

- A table step is added (`emoji`); a copy of the factory carries it (`folders::studio_copy`).
- The client reads the list once and again as it is told of a change (`ownemoji.ts`); a picture is fetched by the
  page's own address (`served::carried`), cached a day by the browser, by name and when it was added.
- A reaction of a removed emoji stays on what it was put on, read as its name, and is taken back as any is.
- What a published site draws of `:name:` is its words: whoever reads a site holds no `emoji:read`.

## Where it lives

- `crates/emojis` (the rows, the pictures' kinds, the built-in names read from `ui/src/emoji.ts`, the events),
  `crates/kernel/src/emoji.rs` (`own_name`, `reacted`, `own_of`), `kernel::trash::Kind::Emoji` and the `trash` crate,
  the `emoji:read` and `emoji:write` scopes (`kernel::principal`).
- The routes in `crates/channelled/src/emojied.rs`; `mw emoji` (`crates/commanded/src/emojied.rs`).
- `ui/src/ownemoji.ts`, `ui/src/views/ownemoji.tsx`, `ui/src/views/emojipicker.tsx`.
- The API suite's `ownemoji.rs`, the command line's `ownemoji.rs`, the client check `ownemoji.mjs`.
