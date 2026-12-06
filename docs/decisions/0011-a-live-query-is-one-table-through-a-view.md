# 0011: A live query is one table through a view: a snapshot, row diffs, read-again; nothing stored per subscriber

## Status

proposed

## Date

2026-12-05

## Context

Card mythwright-947 asked for live queries for custom software: something that is told a table's rows as they
change, as the client's own tables are. The design (`docs/design/sync.md` on `review/sync`, round 4, approved 6 of
10 by @design) builds them on what the client already has: windows of a view's rows with the place they were read
at, rows read again by id, and the resumable stream of events. Its card L1 is built here with J1, which tells a
follower that events at or after its place were taken out of the journal.

## Decision

A live query is one table through one of its saved views: `GET /api/live/{project}/{table}?view=&fields=` sends
every row the view shows from one place, then, for every event the catalog says is of a row of that table, the row
as the view shows it now (a row, or gone), in the journal's order, and reads the view again whole where the journal
took events out past its place, where the table, its columns or that view changed, or where what the subscriber may
read changed. Nothing is stored for a subscriber: the ids it was sent live in the stream's memory and go with it.

## Reasons

- What a view shows is already worked out a window at a time and row by row (`studio::window`), with what a reader
  may see asked once of the table; a live view reuses both, so it hands out no more than the rows route does.
- Which events change a row is said where each event is described (`EventSpec::of`, set by the builders of a row's
  events and marked on the table's), and a test fails on any event that names a row or a table and is not marked,
  or is a row's and not kept: a new event of a row is heard the day it is described.
- Reading again whole where it cannot follow (a taking, a change of the table or the view) is what a page does on
  opening, and converges without anything kept per subscriber.

## Alternatives considered

- **Running each subscriber's query again on every write (as Convex does).** A query per subscriber per write; and
  queries over several tables, which nothing here asks for yet.
- **A query engine that keeps each subscriber's result and diffs it incrementally (as Zero does).** State kept per
  subscriber, and a second way of working out what a view shows beside `studio::window`.

## Consequences

- It refuses what it cannot follow, in a sentence: a table whose rows are not kept in the journal (files, a service,
  documents, mockups), whose rows change with no event of a row; and a view held to a day said by a word or a time
  back from now (`windowed::window::filter::moves_with_time`), whose rows leave with nothing said.
- A snapshot is at most 5,000 rows; a wider view is refused, and a narrower one asked for.
- It converges on the rows as they are, but writes are not promised to arrive whole: a diff reads the row as it is
  now. Order is the subscriber's, from the view's sort.
- Every event of a row must be kept, never passed on and not kept: a stream that fell behind reads it back.

## Where it lives

- `crates/api/src/routes/live.rs`, `crates/api/tests/suite/live.rs`.
- `behaviour::events::Of` and `EventSpec::of`; the marks in `crates/studio/src/events.rs` and
  `crates/trash/src/events.rs`.
- `crates/journal/src/events.rs` (`Behind`, `taken`), and `docs/working/journal.md`.
- `mw record list --follow` (`crates/cli/src/records.rs`).
