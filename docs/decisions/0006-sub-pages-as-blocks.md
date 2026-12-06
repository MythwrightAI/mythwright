# 0006: A page's sub-pages are blocks of its body, kept in step after the write

## Status

accepted

## Date

2026-12-05

## Context

Card 905 (free nesting §3.3 and §3.4, and its design of page blocks, reviewed on `review/free-nesting`) asked that a
page's sub-pages stand in its body as blocks, as Notion has them, and that a table can stand on a page. A page's body is
one Markdown text in its row, written by many doors (the page's live room, `record set`, a blueprint's step, an
agent), and a row is written whole, `position` among its cells. The council (`@design`) approved B1 and B2 in their
second round, 6 of 10; the seats that rejected asked that a reorder among siblings and a page given back from the Trash
reach whatever keeps the blocks, and that what was done once be carried by a copy of the factory.

## Decision

- A sub-page's block is a paragraph at the top of the body that is nothing but a link to the page
  (`[words](topic:<id>)`), read by one function with a table of cases shared with the client (`kernel::topics::held`,
  `ui/src/heldcases.json`). It is drawn by the page's title as it is now. A table block is a fenced `table` block
  naming the table's part row (`kernel::topics::tabled`), never the table's name.
- The write that changes a page (any door, in its own transaction) only marks what changed in the factory's small
  state (`pages.placing`, by the parent). A keeper (`topics::placing`) takes each mark up after, holding the arranging
  turn and the turn of the page and of every sub-page, and in one write of its own puts blocks in or takes them out,
  writes every sub-page's `position` to the order drawn (blocks first, in body order, then the pages with none) and its
  `unplaced` mark, and forgets the mark.
- What a row does not say is told to the hook by the door while the write is in flight: a move among siblings
  (`move_to`), the keeper's own write, and which blocks an editor took out (`took_out`). Restoring from the Trash hands
  the keeper's hook the write (`Written::given_back` takes `Writing`).
- A save that only adds, removes or moves blocks never conflicts with another write; where both moved one block, the
  save's place stands.
- Every page is given its blocks once, as B1 lands, and that is kept (`pages.blocked`), carried by a copy with
  `pages.placing`.

## Reasons

- A row is written whole, so a cell set on a sub-page beside its own save without its turn could be lost; a hook runs
  inside a write and can take no turn. Marking in the write and doing after, under the turns, loses nothing at a stop.
- Order kept from the body each time never drifts, whatever door wrote the body.
- A block that names a row, not a table, puts no table's name in a page anybody may read.

## Alternatives considered

- **The hook writes the sub-pages' rows itself.** A sub-page's own save, in flight, would write its whole row over it.
- **A door in `studio` that writes a body and the sub-pages' rows together.** Every door that writes a body would have
  to go through it; an agent's whole text and a blueprint's step do not.
- **Order kept in its own list beside the body.** Two truths to keep in step; the body is what people and agents edit.
- **Blocks put back for every page without one at each start.** It would undo every block a person took out.

## Consequences

- The keeper writes bodies; an open room takes its body as any other door's (`topicdoc.tsx`).
- A move before a page with no block leaves the moved page with none, among those with none.
- A part's row is no page's sub-page until its project's tree is drawn (B45): no block names one, and the root's body
  is not written.
- A table block draws "a table kept from you" to whoever may not read the table, and names nothing.

## Where it lives

`crates/kernel/src/topics/held.rs`, `crates/kernel/src/topics/tabled.rs`, `crates/topics/src/placed.rs`,
`crates/topics/src/placing.rs`, `crates/topics/src/parted.rs`, `crates/studio/src/factory.rs` (`given_back`),
`crates/folders/src/studio_copy.rs` (`KEPT`), `ui/src/pageblocks.ts`, `ui/src/tabled.ts`, `ui/src/views/pageblock.tsx`,
`crates/api/tests/suite/pageblocks.rs`.
