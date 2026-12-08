# 0022: A row's page is a field of the row, kept in the journal beside its other fields

## Status

proposed

## Date

2026-12-08

## Context

Card mythwright-1114. The owner, 2026-12-07, of a row of their table `nephilim` ('Nephilim Anthology Ideas'): "this
should open as a new doc like in notion so I can write content inside the page of the entry". A library's rows were
pages already (its documents, files, card 872's side peek); a board's card has its `body`; a page of a wiki its
`body`. Any other table's row opened as a form of its fields and had nowhere to write. In Notion every row of a
database is a page: its properties at the top, and a page of blocks under them.

The first question was where the writing is kept: in the row, as a field of it, or as a document of its own per row,
as a library keeps its documents (a Markdown file each).

## Decision

- Every row of a table the factory's journal keeps (`store: local`) has a page, kept in the row's data as a document
  field no table declares, `page` (`typed::paged`, `Collection::page_field`). It is checked as a `document` field is
  (Markdown, at most `kernel::topics::MOST_DOCUMENT`), never required, and set aside from every view and window: a
  window says only that a row's page says something (`paged`), and the row read alone carries it.
- A board's card, a page of a wiki, a library's document and a mockup are pages already (`Paged::Own`), as is a table
  that declares a field called `page` itself. A table whose rows are kept outside the factory (files, a store service)
  has nowhere to keep one, and a write of one is refused in a sentence that says so (`Paged::Outside`). A table whose
  rows only what keeps it writes (a pipeline's, `typed::kept`) has its pages read, and written only by what keeps it,
  as its other fields are (`Paged::Kept`). `page` is not reserved as a column's name:
  people call columns Page (a flashcard's page of a wiki), and a column of that name stands.
- It is written in place and together exactly as a page of a wiki's body is, through the same doors by the row's id
  (`PATCH /api/pages/{id}`, `/api/pages/{id}/live`, `…/live/steps`, `…/live/here`; `topics::rowpage`): a save is a
  change of the row (`Records::checked` and `write`), put together a line at a time with what was written elsewhere
  meanwhile, and the room's steps are passed on as `topic.live.steps` with `field: page`. Every other door that writes
  a row's fields (`PATCH /api/records/{id}`, `mw record set`, a blueprint's `record.update`, a pipeline) writes it too.
- The client draws it under the row's properties wherever the row opens: in the drawer beside its table (a side
  peek) and as a page of its own in a tab (`{ kind: 'row' }`, at `/<project>/<table>/<id>`), opened by the drawer's
  Open in new tab and by Ctrl or Cmd on the row's Open.

## Reasons

- A field of the row inherits everything a row already has, at no cost of its own: kept in the journal and in the
  write of its event (one write, `Journal::write`), its history the row's (`changed its page`) with its earlier text
  a press away (`record_earlier`), found by search as the row's words are (`served::indexed`), into the Trash and back
  with the row, carried by a copy and a move with the row, and read and written by exactly who may read and write the
  row (a private table's page is as private as its rows, a pipeline's table's read only). Nothing new had to be made
  to keep any of those in step.
- It is how pages of a wiki already keep their body: a `document` field of a row of the pages table, written in place
  and together by `Topics::save` and its rooms. The row's page goes through those very doors, so it is written in the
  same editor, with the same saving, merging and rooms.
- One table view (the owner's rule: every list of rows is one table) holds: rows stay rows of their table, and a row's
  page is never a second thing listed somewhere else.

## Alternatives considered

- **A document per row, as a library keeps its documents (a Markdown file each, in a folder named after the table).**
  It would make two truths of one row: its fields in the journal, its text in a file. A file is written outside the
  journal's transaction, so the row's history, its earlier text, the Trash, a copy and a private table's privacy would
  each have to be kept in step by hand, as libraries do today with `studio::alongside` and git. Libraries keep files
  because their documents are what agents and people write in a repository; a table's row is not.
- **A page of the wiki per row (a row of the pages table, linked from the row).** It would get pages' revisions and
  discussions, but the page would be readable by whoever may read pages, not the row; deleting a row would have to
  delete a page; and the row's history would not say its page changed.
- **A field declared on every table, shown as a column.** Notion's page content is no property, and declaring it again
  on every table made by a blueprint would change tables people did not change; a field no table declares, offered
  as the stamps are (`created`, `edited`), keeps every declaration as it is.

## Consequences

- A table with a column called `page` (declared, or added by somebody, before or after) keeps it as its own, and its
  rows have no page beside it; a column added so after pages were written shows what each said as its value, and
  nothing is lost.
- A row's page has no revisions of its own as a wiki's page has (a sitting a revision): its history is the row's, each
  save a line, folded by the client a sitting at a time as any long field's are (card 853).
- A row's page has no sub-pages, visuals or comments on its words yet: those are a wiki page's (`topics`).
- The row's other fields stay in its form with Save, as they were: properties changed in place (as a peeked document's
  are, `PeekProps`) is the next step, for every kind a form changes (people, groups, buttons).
- No table step: the page is a key of the row's data, as every field is.

## Where it lives

`crates/typed/src/paged.rs`, `crates/typed/src/fields.rs` (`known`, `check`), `crates/kernel/src/added.rs`,
`crates/studio/src/window.rs`, `crates/studio/src/earlier.rs`, `crates/served/src/indexed.rs`,
`crates/topics/src/rowpage.rs`, `crates/api/src/routes/topics.rs`, `crates/api/tests/suite/rowpages.rs`;
`ui/src/rowpage.ts`, `ui/src/views/rowpage.tsx`, `ui/src/views/records.tsx`, `ui/src/tab.ts`, `ui/scripts/rowpage.mjs`;
`docs/working/data.md` (*A row's page*), `docs/working/client-tables.md`.
