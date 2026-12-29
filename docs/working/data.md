# Tables, records and migrations

This file covers how a project's tables and records are kept: how the
tables of every database are made and migrated, how a record is found,
numbered and changed, what a field may require of whoever writes it, how a
large table is read a window at a time, and how deleting goes through the
Trash, and how a project's settings files mirror its rows. Read it before
you add a table, a migration step, a field option, a new way of writing a
record, or anything that deletes.

## Migration steps only grow at the end

- Each crate says how its tables are made as a list of steps
  (`Db::migrate`, and `Journal::makes` for a project's own journal file).
  A database that has run a list's first N steps runs only the steps after
  those, by count. So a step that exists stays where it is, word for word,
  and a new one is added after the last, in every list: the journal's own,
  the runner's (`crates/runs/src/schema.rs`), the studio's (`tables.rs` and
  each file's `SCHEMA`), the agents', the hosting's, the search index's and
  a store's.
- Why it matters: a step written in before the last is never run by a
  database that was already past its place; that database runs the last
  step a second time instead. Where the last step is re-runnable
  (`CREATE INDEX IF NOT EXISTS`) nothing fails and the new step is silently
  never run. Tests do not catch this on their own, because a test always
  makes its databases new, and a new database runs any order of steps.
- A step is the exact text handed to the database. A comment in it, or how
  it is laid out, is part of it, so neither is tidied in a step that exists.
- It is checked three ways:
  - **A kept file**, `contract/steps.txt`, records what each step of each
    list results in. A test of the API suite (`crates/api/tests/suite/steps.rs`)
    reads the lists from the databases a node makes (a project's file and a
    store's among them) and fails on a list that differs, saying which step
    and what to do. It also fails on tables made under a name none of those
    databases has, and on a place in the source that calls `.migrate(` or
    `.makes(` without writing the list's name there. Tables made only when
    asked are made by that test (`made` in `steps.rs`).
    `WRITE_STEPS=1 cargo test -p api the_steps` writes a step added last, or
    a new list; commit the file with the step.
  - **The database** (`journal::steps`) keeps what each step it ran results
    in beside the count (`schema_versions.steps`), and refuses a list whose
    first steps differ, before running anything, in a sentence naming the
    tables, the step and what to run instead. A list whose every step was
    run is no write.
  - **A play** of the fault itself, with a last step of each kind (the
    journal suite's `steps.rs`).
- A step changed in place and recorded as meant is written with
  `BREAK_STEPS="why" cargo test -p api the_steps`, which keeps the reason in
  `contract/steps-changed.txt`; that file is built into the program so a
  database that ran the old text is not refused. Never change a step and its
  line by hand. Only a step changed where it stood can be meant: a step
  removed leaves every database that ran it "newer than this build", and
  nothing can fix that.
- A database written by an earlier version keeps the count alone. The first
  time this version opens it, it records the step results it is taken to
  have run (a single cheap read of its own schema) and has nothing to check
  until then.
- A test that makes a database as an earlier version left it sets the count
  back by hand (`UPDATE schema_versions SET version`); the recorded step
  results after it are then not checked.
- `crates/runs/tests/fixtures/before.sql` is the runner's tables as the
  previous version made them, and is never changed: a journal from before is
  made from it and taken up (`before.rs`).
- What a new step of the runner's does to a large journal from an earlier
  version is timed (from disk and in memory) and stated in the release notes.

## Finding, numbering and changing a record

- One record is found by its id without reading the rest
  (`Collections::one`). Which table it belongs to is asked of the tables of
  each project the id may begin with (`Collection::owns`, in
  `Collections::record`), never read from where a dash is: a project's name
  and a table's may each contain dashes. Checked by `records.rs` in the
  studio's suite and the API's.
- A new record is numbered under the collection's lock (`Collections::add`),
  never by reading the last one: two records added together would get one
  number.
- A number is never given twice. `last_number_of` takes the highest among
  the rows, the Trash and, in the same statement, the highest a model's
  keeper took away for good (`studio::retired`, `records.retired` in the
  small state, kept in the write that removes the row, card 905): what is
  kept under a record's id after it goes (its history, written by a
  follower after the events, who looked at it) would otherwise be another
  record's. A number asked for (`record.keep`) at or under that mark is
  refused. Only tables the journal's database keeps have the mark.
- A model that comes to have a field a table has an added column of
  (the pages' `home`, card 905) makes room first (`studio::roomed`): the
  column is called the next free name, with its views, its cells and,
  through `records.renamed`, the cells of rows in the Trash as they come
  back; its label stays as people wrote it.
- A new record is placed after the last by one row of an index
  (`Collections::last_position`, over `records_placed`; `placed_at` says
  whether a place is taken, which a row restored from the Trash calls). The
  studio suite's `records.rs` counts the database's own steps for an add
  beside three rows and three hundred, and holds them equal.
- Anything new that needs one record asks for one; it never reads a table or
  a board whole to find it.
- A record is changed by reading it, working out the new record and writing
  the whole of it back. Whoever does that holds the record's lock
  (`Collections::changing`) from before the read until after the write:
  without it, two changes side by side each write what they read and the
  later undoes the earlier. Anything new that changes a record takes the lock.
- A record is checked whole every time it is written, so
  `Collections::records` returns only what the collection now declares, and
  `Collections::refit` refuses a re-declaration its records would not fit.
  Anything that reads `records.data` another way must leave out what is no
  longer a field.
- `rows.read`'s `count` is how many rows the table has, whatever `saying`
  asked. Whether any row matched is `steps.<id>.out.those[0] == null`.

## What a change's line of history says

- A line of a record's history for a change of its fields says what each
  field changed from and to, in the words the client shows each value in
  (`kernel::became`, worded in `studio::became` as the line is written): a
  person or an agent by name (`history::who`), a record named by what it
  is called (`calls`, else its title), a day as `30 Nov 2026`, nothing as
  `nothing` (`nobody` for a person, `nothing (normal)` for a choice whose
  nothing stands for a word). A list says what came into it and went
  (`added the label ui`, `took away the label board`); a long text (over
  80 characters, more than one line, a document) says only `changed its
  body`. Several fields are one line naming each.
- It is said from what the event carries, never from the record as it is
  when the line is written, which may have changed again since:
  `record.updated` and `board.item.updated` carry `was` and `now` of each
  changed field whose values are both short and which an event may carry
  (not `quiet`, and saying nothing of what giving it a value takes), put
  in the write by `became::carry`. Something new that writes a change of a
  record's fields calls it beside `now_says`. A field the event does not
  carry is said only to have changed, as a line written before this was.
- A table's history may say `{changes}`, `{was}`, `{now}`, `{was.<field>}`
  and `{now.<field>}`, and a field's own words under `<topic>.<field>`, or
  of a list `<topic>.<field>.added` and `.taken` (the board's `after`:
  `now waits on {added}`). The sentence the shipped tables said a change in
  before (`{actor} changed its {changed}`, `became::BEFORE`) is said as
  `{actor} {changes}` wherever the event says which fields changed, so a
  table declared by an earlier version says it too; any other sentence a
  table declares is said as written. A shipped table made by an earlier
  version is given the rules its behaviour now declares and it has none of
  for their event as the daemon starts (`worded` of `collection.grown`,
  below), never one it holds. A line written is never said again.
- What a table's automations did is `automation_acts` (`windowed::acts`, card
  158): a row an acting, written in the write of the row that set it off with
  `automation.due` (the ticket the acting is done by, and what came of it
  once it is), and one for each automation held back in the last hour. It
  is its project's, goes with it when it is forgotten and into a copy, and
  is told apart by its `project`. The tables that keep automations are found
  by a partial index of their own (`collections_automated`), so a write of a
  row of a project with none costs a look that finds none (some ten steps of
  the database in 350); one beside ten automations it does not set off, some
  240 more; each judged by the code a view's filter is
  (`typed::automations`, `studio::automated`).
- The earlier text of a field of words (`text`, `document`) is kept, as a
  wiki's page keeps its revisions: what it held before a change, in a row
  of `record_earlier` written in the write of the change (`studio::earlier`,
  in `save_also` and `put_many_saying`, with the row as it was there),
  under the number of the event that said it, which is the number of the
  line of the record's history. The event names the fields kept
  (`earlier`), so the line does too, and the client offers Earlier text on
  a line naming one it does not say from and to itself. What a field said
  after the change is what the next change kept, or what it says now
  (`typed::earlier`, with its cases in the studio suite), read at a line
  as the record's history is (`GET /api/records/{id}/earlier/{seq}`,
  `views/earlier.tsx`, `mw record earlier <record> <number>`, the number
  `board history` puts before such a line). Nothing is kept of a record made, a field kept for
  itself, or a table kept as files, by a store service or as documents or
  mockups, whose writes are not the journal's. A row goes with its project
  (`forget_project`) and into a copy, as the record's history does. API
  suite `earlier.rs`, client check `earlier.mjs`.
- One person's saves of one thing in one sitting are one line of every
  history the client draws (card 853): a record's own History, Activity's
  History of a workspace or the factory, and a table's Analytics. A line
  that says a field of words changed with no from and to (`changed its
  body`) folds with the others of the same record, somebody and field, each
  no further than ten minutes from the next (as a page's revisions fold a
  sitting), lines of other things between them or not. The folded line
  stands where the newest stood, says `Ada wrote in its body · 8 saves over
  13 min`, and offers Each save, which opens every save under it with its
  time, and What it changed, which shows the field from before the first
  save to after the last (the two earlier texts put together,
  `earlier.ts` `across`). Nothing kept is changed: it is the client that
  folds (`sittings.ts`, with its cases; `views/sitting.tsx`); `mw` and the
  API say each line. Client check `sittings.mjs`.

## A table's whole history, and who looked at it

- A table's Analytics (`analytics`; a board's from Analytics in its head,
  any table's from its Details, `GET /api/collections/{project}/{name}/activity`
  and `…/analytics`, `mw board activity`) reads what history already
  keeps: every line of its records' histories, newest first, a window at
  a time, held to whom a line is credited to, its kind
  (`analytics::kinds`, a function of the line and the same test as SQL,
  with cases holding the two together), a record and a span. Nothing is
  kept for it beside two indexes of `record_history`, made by the
  studio's step after the last: the table a line is of as its record's
  id says it (`analytics::feed::KEPT`: `shop-`, `shop-notes-`,
  `shop-docs:`), then when; and the same with whom it is credited to
  between (`CREDITED`: what a blueprint's step did is the deciding
  agent's, else the bot's, `system`, as `kernel::worded::as_called` says
  it). A statement reads by one of them (`INDEXED BY`), or by the
  history's key for one record. A window cost the same steps beside 2,000
  lines and 20,000 (`costs.rs` in the analytics suite); measured over
  400,000 lines in memory, release build: the indexes made in 0.45 s, a
  window 0.05 to 0.21 ms whole, by who, by kind, over a span or further
  on, who did what over all of it 387 ms and over its last tenth 36 ms
  (counts read every line of their span, which is what counting is).
- A blueprint reads the same of a board with `board.activity`
  (`analytics::actions`, card 1049): the board's changes since a time,
  newest first, each with its card's id and title, its kind, when, who
  (by name and actor) and its sentence; a move with the column it left
  and came to, a card made with the column it was put in, one given with
  whom to, something said with its words. Held to `since`, `until`,
  `kinds` (several at once: the feed's `Held::kinds`, one SQL test of any
  of them), `card` and `by`, 50 at a time where nothing is said and 200
  at most, going on from `next`. It takes `board:read` and a project the
  asker opens, checked as the route checks them (`Collection::may_read`),
  and is read by `Analytics::window`, the one reader the route uses
  too. API suite `boardactivity.rs`.
- The page is tabs (`views/analytics.tsx`, the tab kept with the page's
  tab): Views (who looked, by day), Members (who did what), Card times (a
  board's alone) and History (every line, held as asked).
- Who did what is counted per actor a line is credited to (made, moved,
  finished: moved into the board's last column, changed, commented, all
  lines), in the order of who did anything last, never scored or ranked.
- Who looked is kept, one row a viewer, a page (the table, or one of its
  records) and a half hour (`page_views`, in the journal that keeps the
  project's records, `Told::Says("project")`, carried by a copy), in the
  write that says `collection.viewed`, quietly: heard by whoever may read
  the table, of a private table only by whoever holds its scope
  (`Source::taking`), and told in nobody's inbox. Kept for a person or an
  agent who read the board (`GET /api/board/{project}`) or a record
  (`GET /api/records/{id}`) whole, or whom the client showed a table or a
  record (`POST …/viewed`, from a table's page, a row's form and a card's
  drawer); held in memory for the half hour so a page read again writes
  nothing. Whether views are kept is the factory's (`system.views`, on
  where unsaid, `admin` to change) and each person's own
  (`identity.views`, heard by them alone); both are words of the
  factory's `kv` (`views`), which a copy keeps. A person who says theirs
  are not kept is not kept from then and not shown among who looked.
  API suite `analysed.rs`, CLI suite `analysed.rs`, client check
  `analysed.mjs`.

## Everything's history in one place

- Activity's History (`GET /api/history`, `analytics::history`, `mw
  history`) is every line of every record's history whoever asks may
  read, of every project and of the factory's own pages (topics, at
  `@`), newest first, a window at a time. Record histories are what
  keeps history lines with a `said`: cards, rows, documents, pages,
  settings rows (the fleet's `agents`, a project's flags with what each
  said in each environment), so a thing of each kind is a table
  (`thing_of`, by where the table is, how it keeps its rows and which
  settings file says it). A channel keeps no history lines: what is
  said in one is the channel, read as the channel is.
- **Nothing is kept for it, and nothing is scanned.** For each table the
  reader may read (`Collection::may_read`, a private table's own scope
  among it), the newest lines after where the window begins are read by
  the table's own index of Analytics (`record_history_kept`, or
  `record_history_credited` held to who), at most a window and one more
  each, in the journal that keeps the table's records; the newest of
  all of them are the window. A window costs what the number of tables
  asks, beside a short history or a long one (`everything.rs` in the
  analytics suite counts the steps). A table kept from the reader is
  asked of no journal. Two tables whose records' ids begin the same are
  one walk, each line read as the table that owns its record, told apart
  by the project its event named where both are in one journal.
- A place is when, the event's number, then the record
  (`<ts>.<seq>.<record>`): numbers are the factory's, one giver for
  every journal, so a window goes on from its place whatever was written
  since. Narrowed by projects, the factory's pages are those placed in a
  project of them or in the workspace asked (`workspace`), read by the
  page's row beside the walk.
- Words (`q`) are a check of each line beside the walk (what it says,
  whom it says did it), as a table's search is: each table is walked at
  most `STRETCH` lines a window, and where one was cut there, the window
  ends at the newest place a table was cut at, says `next`, and may be
  short or empty; a request looks through a few such windows before it
  answers. API suite `histories.rs`, CLI suite `histories.rs`, client
  check `everyhistory.mjs`.

## What every row has that nobody writes

- Every record has four things no table declares and nobody writes, as
  Notion gives every database Created time, Created by, Last edited time
  and Last edited by: `created`, `created_by`, `edited` and `edited_by`
  (`kernel::stamped`, `windowed::Record`). Each is a column of the row in
  `records`, kept in the write of what made or changed it, so a window is
  sorted and held to them by an index of the column as by any field's
  (`Column::stamp`, `cell_sql`), and nothing reads the journal to know.
  Measured against what the journal already keeps (a hundred thousand
  rows, four hundred thousand lines of history, in memory): the first
  hundred by the last line of each one's history took 226 ms, a lookup a
  row that grows with the table and that no index orders; by the column's
  index, 0.11 ms. The step that gave the rows from before their columns
  took 0.43 s over the same.
- `edited` and `edited_by` are the last write that is news of the row
  (`whole::edited`, over `history::not_news`): a change of a field its
  history tells, a move, a press, and something said on it, which writes
  both in the comment's own write (`Records::say_on`) and nothing else of
  the row. A change of only what is `quiet`, or of where it sits, leaves
  them. `edited_by` is the actor the event says (`key:<id>` for a key),
  but for the factory's own doing, below.
- A row a pipeline writes (a fill, smart connect's load or a round of a
  file kept in sync), or a blueprint's step writes into a table people do
  not write (`by_hand: false`), is the factory's own doing, never that of
  whoever applied the pipeline or the blueprint (card 824,
  `typed::through`): its event says what it was done for (`credit`: the
  pipeline's name, which `std/fill` says with `record.add` and
  `record.update`, `source.load` and the sync's rounds from their
  contract; else the blueprint's), and the row is stamped as made and last
  edited by `system:<credit>` (`whole::made`, `whole::edited`,
  `kernel::worded::credited`), which the client says as the factory's bot
  with it after (`conductor · Build times`, `stamps.ts`). Its history says
  the same, `conductor (Build times) added it` (`as_called`). An agent that
  decided a step's change is credited with it as before, a row a blueprint
  writes into a table people write is whoever's authority it was written
  with, and who set a pipeline up stays in the pipeline's own row and
  history. Decided as each row is written, and kept in its columns, since
  a window is sorted and held to them in the database: rows written before
  say what they said (nothing is rewritten), and their history lines keep
  the bot with no credit after it. API suite `credited.rs`.
- Nobody else writes such a row (card 785, `typed::kept`,
  `studio::keeping`): a table whose rows are not written by hand refuses
  a row added, changed or taken away but by what keeps it (a step of the
  instance that declared it, of one it started, of another of the same
  blueprint, or of a blueprint that ships, `std/…`), the door of a table
  with a page of its own (`Records::keeping`) and the factory's own doing,
  at `Records::add`, `keep`, `write_also` and `removing`, which every door
  goes through; the sentence names what keeps it and what to do instead.
  A wrong row is mended by hand by somebody who holds `columns`
  (`Records::mending`, `?override=true`, `--override`): its event says
  `mended`, it is stamped as theirs, and its line says so after their
  name. A kept row goes into the Trash only so, and is given back or
  deleted for good only by somebody who could have mended it. Something
  new that writes a row goes through those four. API suite `keptrows.rs`,
  CLI suite `keptrows.rs`.
- A table a pipeline fills (`std/fill`, smart connect), and a table of a
  project's own made from the side panel (`std/table`), keeps of each
  row's history what is written of it and what people do on a row
  besides: something said on it, a file attached or taken away
  (`typed::through::HISTORY`; `std/table`'s text says the same, held to it
  by the API suite's `credited.rs`). One a pipeline made before kept only
  the first three rules and one made from the side panel none, and each
  refused what was said on a row: as the daemon starts it is given the
  rules it lacks (`setup::grown::kept_talked`, through `Collections::grow`
  asked for rules alone, which it gives a table keeping none: only a
  table with no rule for `record.commented` whose declaring instance runs
  `std/fill`, `std/connect` or `std/table`, `typed::through::KEEPING`),
  said once in the project's channel; no row and no rule it has is
  changed. The keeper of histories reads the tables again when somebody
  changes a table's columns (`collection.fields`), so that a change of a
  column added since is said with what it held.
  `updated` stays when the row was last written whatever was, which an ask
  to change it is held to (`approvals::stands`): a comment must not make
  an ask stale, so the two are apart. Writes in one millisecond advance
  the stamp by one each (`whole::changed_at`). A row given back from the
  Trash is moved on by one too, so its old asks stay stale while it is as
  old as it was: a table's keep takes it again the next night.
- A row from before was given, by the step that added the columns, the
  ts and actor of the last line of its history, else `updated` and, where
  that was as it was made, `created_by`. A table kept as files, by a store
  service or as documents says when it was last written, by nobody known.
- Nobody writes them: a field of that name the table does not declare is
  refused in a sentence that says so (`fields::known`, through every door
  that writes cells), and no column somebody adds is called so
  (`added::RESERVED`). A field a table declares under one of the names is
  the table's, and the row's own is not offered there (`stamps_of`).
- A view is filtered by them as by any column (its `filter`,
  `windowed::window::filter`): a time by a day (`today`, `past_week`, an
  exact day, from the moment it begins in the reader's zone) or by how far
  back, `hour`, `day`, `week` or `month` (`since`, `stamped::SINCE`, worked
  out at each reading from the factory's clock as a `Test::Moments`), and
  somebody by who, `me` being whoever reads (the key, read with one). A view
  saved before says `only`, read as those conditions. Which a view shows is its `stamps` (`View::stamps`): unsaid, it was
  made before a view could say and is offered them; `[]`, it said no.
  API suite `stamped.rs`, studio suite `stamped.rs`.

## A date, with its time

- A `date` field keeps a day (`2026-11-30`) or a day with its time as ISO
  8601 writes one (`2026-12-07T18:17`, seconds, a fraction and a zone where
  said; `typed::dated`, card 1093). The words are kept as they came: a
  table's window sorts them as words (a day before its times, one zone's
  times in order; two zones a DST hour apart may sort that hour out of
  order there), a filter and a calendar go by the first ten letters, the
  day where it was said. The client sorts loaded rows by the time itself,
  says the time in the reader's zone (`days.ts` `dayWritten`), places it on
  a chart at that time (`rowcharts.ts`) and on a calendar on the reader's
  day, and its day picker changes the day and keeps the time. `mw measure`
  says its `date` as UTC to the second (`kernel::flags::moment_of`).

## Fields that name records

- A field names one record (`record`) or several of one collection
  (`records`). `Field::named` returns the ids either holds; anything that
  follows what a record names calls it, never `as_str` on the value. In the
  client it is `names` and `idsOf` (the classic client's `src/table.ts`).
- A `record` field is checked when it is written and never when it is read:
  what it names may be gone. Anything that shows or follows one must accept
  an id that names nothing.
- Naming a record requires being able to read it (`Collections::may_name`,
  called before `pointed` wherever a record is added or changed), because
  whatever reads the row follows what it names, and being told whether an id
  is a record of a table is reading that table. It is asked only of the cells
  a write gives or changes, never of what the row already named, and it
  answers in the same words whether or not the record exists. A new path that
  writes a record's fields calls it beside `may_set` (checked by the API
  suite's `scoped.rs` with a key with fewer scopes).
- What a row opens into is the rows of the tables that name it (`namedBy` in
  the classic client's `src/table.ts`, `views/within.tsx`); no table says what is inside
  another. Something new that nests records is a field that names, not a
  second mechanism.
- What names a row is shown on it in two ways (card 851, the owner chose
  both), and neither until somebody turns it on. A relation's column turned
  on to show on the table it names (`shown_on`, its head's Show on Weeks:
  `PATCH …/fields/{field}` with `shown_on`, `studio::added::Change::ShownOn`, `mw table column <project> <table> <field> --show-on on`,
  any relation to a table, declared or added, kept when the table is
  declared again as a chosen label is) shows, on each row it names, the rows
  that name it as a property of theirs: a week its days, in Details of a
  page's tool window after its own properties, and in a row's form. And a
  page's **Linked entries** block, put in from its `/` menu (one line for
  each column of the project's tables that names the row the page is: a
  library's document), is a small table of those rows written as a block of
  code (`linked`: `table`, `by`, `show`), its columns chosen with Columns on
  it and written into its text. Both read `GET /api/records/{id}/named`
  (with `table` and `field` for one relation, turned on or not), which reads
  the rows that name the row as they are (`Collections::naming`, a
  `records` column by `json_each`), of the tables whoever asks may read: so
  nothing is kept for it and it is in step with the rows as they change; the
  client reads it again as rows of the project are written. Not stored as a
  reverse (`typed::depends::reversed`, which pairs two columns of one table
  in the write that changes either): a reverse across tables would write a
  line into the history of every row named. API suite `shownon.rs`, studio
  suite `shownon.rs`, client `namedhere.ts` and check `namedhere.mjs`. The rows that name a row may be
  drawn there as a small chart instead (`shown_chart` of the field, card 886: a view's
  `typed::charted::Chart` of the naming table's columns, checked by `Chart::fits` as it is said,
  kept through a declaration as `shown_on` is, a column taken away taken out of it; a chart said
  turns `shown_on` on); `namedchart.mjs` checks it.

## A field that is pressed

- A field of kind `button` (`typed::button`) holds nothing: `fields::fit` refuses any value but nothing, so a column
  that holds something is not made one (its rows misfit). What a press does is kept on the field (`button`, words and
  an automation's `Step`, never a closed list read strictly), checked against the table's fields as it is said
  (`button::read`: added, changed with `Change::Button`, or declared). A program from before buttons reads such a
  field (serde passes over `button`) and takes it for one that holds nothing; it writes the field back without what a
  press does if it changes the table's columns, and the button then opens its row in the drawer. No table step: it is
  a field in the table's row like any other.

## What a field requires of whoever writes it

- A field may say what giving it a value takes (`takes`, `fields::may_set`),
  or what giving it one of its values takes (`takes: { on: shell }`,
  `Field::takes_of`; choices and flags only). Either is one scope or a list,
  every one of which is required (`takes: [shell, secrets:use]`). It is kept
  as written (`studio::Takes`), and a refusal names every scope required and
  which are missing (`Takes::refused`). A value that can be two things (a
  param that may be a command or a secret's name) requires both.
- It is checked wherever a record is added or changed, for each field with
  its new value. A new path that writes a record's fields calls `may_set`.
- Re-declaring a table so a field requires less takes what was required,
  each scope separately (`fields::still_guarded`).
- `takes: each` (`Field::takes_each`; `holds` of a fleet's `agents`) marks
  a list of scopes that something with more authority then gives to someone
  else. Whoever adds the record, or changes any cell of it, must hold every
  scope the list then says (`kernel::principal::covers`), checked on the
  whole record as it is to be written (so `may_set` is handed the record),
  because other cells (instructions, count, program) change what an agent
  with those scopes does. This matches `Agents::ensure`: an agent never has
  more than whoever changes it. A row made to say no more than its writer
  holds, in the same write, is theirs. What an empty list stands for is the
  table's `unsaid` (`AGENT_SCOPES` for `std/fleet`, checked by a test).
  Removing the word on re-declaration, or narrowing `unsaid`, takes `admin`.
  Something new a row gives that is a list of permissions uses the same
  word, never a Rust check on one table's name (`scoped.rs`).
- `steers` (of a collection, `Collections::steered`; `stages` steers
  `agents`) marks a table whose rows say what is done with what another
  table's rows give. A row of it is added, or changed in any cell, only by
  someone who could write every row of the steered table as it stands
  (`fields::may_set` of each). It is checked at every way a record is written
  (`Collections::add`, `Records::update`, a card's change and move,
  `Board::moved` under the card's lock); removing a row is not. Re-declaring
  so it steers nothing takes `admin`. Checked by `scoped.rs`, the studio
  suite's `steered.rs`, and `snapshots.rs` for copies. A row of a table
  that steers, or is steered (`Collections::steering`), written through
  the record routes, is answered once what hears it has taken it
  (`api::taken`; `fleet.md`).
- A cell that lets an agent's program do more (`permission: full`) says
  what giving that value takes (`takes: { full: shell }`), or the row is a
  way around the agent's own route.
- `stands` (`Field::stands`, beside `takes`; `crates/typed/src/stood.rs`)
  says that what giving a cell its value took is asked again of whoever
  adds the record or changes any cell of it, while it says that value
  (for a `takes` of any value, while it says anything). It is checked in
  `fields::may_set` against the record as it is to be written, so a write
  that also sets the cell to a value that takes nothing is anybody's who
  may write the row. Removing a record is not checked. A field that takes
  nothing cannot stand; with `takes: each` it adds nothing. Declaring a
  field again so that it does not stand takes holding each scope it took
  (`stood::still_standing`). Something new whose cell lets more be done
  with the rest of its row says `stands`, never a Rust check on a table's
  name.
- A cell whose value becomes a param of a blueprint run as whoever applied
  the fleet is guarded at least as the param's own cell would be: `with` of
  `segments` takes `shell` and `secrets:use`, and never sets what a row's own
  cell or its stage sets (`fitted` in `deciding::segments`). An older row is
  checked the next time it is written and refused when its card comes
  (`crates/api/tests/suite/steering.rs`). A cell that only names the
  blueprint a stage runs (`does`, `review`, `proposal`) takes what the row
  takes: a project's own blueprint named there runs only as somebody who
  may load it loaded it.
- `writer_of: <field>` (`fields::stamp`) makes the factory record who last
  wrote another field, as an actor (a key as `key:<id>`, never its maker), in
  every write that sets or changes that field: at `Collections::add_numbered`,
  `Records::checked` and `Board::change`. Nobody writes it: a value given on
  add is overwritten, and a change of it alone is refused. It lets whatever
  acts on the other field with more authority check the writer. Such a field
  is `quiet` and `hidden`. Something new that writes a record's cells goes
  through one of those doors.
- `least` and `most` of a number (`Field::within`, `crates/typed/src/within.rs`)
  are whole numbers it may be at least and at most, and `beyond` what to do
  for more, in words: a write past either is refused by `fields::fit`, so
  from every door that writes a cell (the API and the client, `mw record`, a
  settings file, a row a behaviour lays), saying what it may be and, past
  its most, `beyond`. Something that cannot act on a number past some size
  says so here, where it is written, rather than taking it and failing where
  it acts: the fleet's team says a row's `count` is from 0 to
  `deciding::counted::MOST` (card 511). Declared again with a bound, rows
  that are past it are not read (nothing at declaration reads every
  record); each is refused the next time that cell is written, and whatever
  acts on it meanwhile says what is wrong where it acts.

## Declaring tables again

- A table may hold a million rows and is declared again at every apply of
  its blueprint, so nothing done at declaration reads every record.
  `Collections::records` reads a table whole and is only for handing every
  record out. A declaration queries rows only for a field that is changing,
  one statement each (`studio::held`: `still_chosen`, `refit`, `numbered`
  for what `reworded` writes). While a rewording is under way it is marked on
  the field in the table's row (`Field::rewording`), so a declaration or a
  start finishes what a stop left.
- The row count is kept by the daemon (`Collections::count`,
  `studio::counted`), updated in the same transaction by every write that
  adds or removes a row of `records`. Something new that adds or removes such
  rows does the same. The studio suite's `counted.rs` counts database steps
  of a declaration beside three rows and a hundred thousand.
- A shipped table may be re-declared over rows written by an earlier version:
  what it now says of a field must accept them. A choice that becomes free
  text keeps what was chosen; an option removed from a field that stays a
  choice is refused while a row holds it. Something new said of a fleet's
  table is tried over the table as it was (`staged.rs`).
- A collection that is a model's has the model's fields whatever its
  blueprint wrote: one left out is added when declared and again when read.
- A table a behaviour that ships declares, made by an earlier version, is
  given as the daemon starts each field the behaviour now declares and the
  table's row says nothing of (`Collections::grow`, in `studio::grown`),
  asked by `setup::grown` for the tables `behaviours::tables::declared`
  lists (the fleet's and the board) where the instance that declared the
  table runs that behaviour. Only what is missing by name is added, with
  what the declaration says of it; nothing the table has is changed or
  taken away, and a column somebody added under a name the behaviour came
  to declare stays theirs. So are the rules of its history: each one the
  behaviour declares and the table has none of for that event is added
  (a board's `board.item.updated.after.added`), and a rule the table holds,
  whoever wrote it, stays as written (`worded` of `collection.grown`). A
  rule given speaks from then on: the keeper of histories reads the tables
  again on `collection.grown` and goes back over nothing, and a line
  already written keeps its words. One thing is changed of what it has: words it
  declared that the behaviour now declares a relation (a list as
  `records`, a card's `after` and `fixes`; a text as `record`, a card's
  `part_of`) is made one where every word its rows hold is written as an
  id of what it names, keeping every value and taking what the
  declaration says of being `quiet` (`retyped` of `collection.grown`);
  otherwise it stays as it was and that is said once. Words now declared a `date` are made one
  the same way where every row's words are a date (card 1093; asked by a pipeline set again,
  `Collections::grow_told`, which owes no note). The fields, `collection.grown` and a note owed
  to the project (`studio::grown::OWED`) are one write; the note is said
  in the project's channel and taken away, and a start stopped between the
  two says it at the next. A field newly needed over rows that have none,
  or one that names a table the project lacks, is refused as declaring it
  would be, and said once there. So a field added to a fleet's table
  reaches every project an earlier version made with no apply; a table of
  something new that ships is a line of `declared`
  (`crates/api/tests/suite/upgraded.rs`).
- A table's fields stand in the order its blueprint declares them (card
  1057). `fields` is a map, and a `serde_json` map keeps no order (the
  workspace builds it without `preserve_order`, on purpose: turning that on
  would change every map's order everywhere), so the order travels as a
  list: `collection.ensure`'s `order`, the fields' names, read by
  `Spec::ordered`. A blueprint in JavaScript need not write it: the host's
  driver (`modules::script`) says `order` for any `collection.ensure`
  whose `fields` are written in an order other than by name, in its
  answers and in its cases' answers alike. A declaration with no `order`
  (a Rust behaviour's `json!`, a module's answer) stands by name, as every
  table did before; what is stored is the same list of fields as before,
  so a table from before reads in the order it was kept until it is
  declared again. Columns people add stand after what is declared. A
  type keeps its table's order as its own `order` (`resources::types`).
- A table's columns stand in the order people put them in, where they did
  (card 1138, `typed::placed`). `PATCH …/fields/{field}` with `after` (a
  column's name), `first: true` or `last: true`, and `standing` (the
  columns as the asker sees them, which the move is said of; nothing, for
  the order as kept), and `mw table column … --after | --first | --last`,
  write the table's fields in their new order and keep the whole order by
  name as `order_chosen` in the row's `beside` (`Shown`), one write with
  `collection.fields` saying `placed`. It is how the table is looked at,
  for whoever may save a view, as a label is. The order chosen stands over
  the one declared: a declaration said again is arranged by it in the write
  that keeps it (`studio::added::carry`, `typed::placed::arranged`), what
  it declares since standing just after the field it is declared after;
  a column added or taken away keeps it up to date in the same write
  (`kept_up`). Nothing chosen keeps nothing, and a table stands as it is
  declared. No migration: `beside` is a JSON text that says nothing of it
  where nobody chose. The client keeps the order where it is chosen in place
  of its order by kind (`columns` in the classic client's `src/table.ts`).
- Views of a table are shown in name order, whatever order the blueprint
  wrote them in.
- A view is shared or private (`View::visibility`, `owner`; `typed::whose`);
  every view a behaviour declares is shared, and the views kept from before
  were made shared by the studio's last step of `collections`. A table
  declared again keeps the views people saved (`whose::kept_over`): a shared
  one under a declared name stands in its place, the rest come after, and a
  private one whose name the declaration now takes under a name made free. What
  somebody changed of a shared view and keeps to themselves is not the
  table's: it is a row of the factory's `drafted` (`people::drafted`), under
  their account, the project, the table and the view's name; it follows a
  view renamed and goes with one taken away.
- A view that is sent says only names a view has (`typed::sent`, asked by
  `View::sent`): any other is refused, wherever in it that is. The names are
  `kernel::inside::VIEWS` and what only a sent view says. A view that is
  kept, drafted or declared is never held to them, so that one with a name
  from before is still read. A field added to `View` is added to that list
  and to *What a view says* in `docs/api/routes.md`; the studio suite's
  `sentviews` fails until it is.

## Typed tables

A resource type (card 865, G4; `docs/design/primitives.md`, §7) is a
table with a shape: a name, an icon, what it says, a version, fields as
`collection.ensure` takes them, views, actions (buttons, kept apart and
declared as button fields) and optionally the blueprint that keeps its
table, pinned as `name@version`.

- **Kept** in the factory's small state, namespace `types`
  (`studio::typedrule::KEPT`), by `resources::typekept`. A changed type
  that keeps its version is refused, and so is a lower one: a change of
  meaning is a new version. `type.saved` and `type.removed` are said in
  the write that keeps or forgets it. A copy of the factory takes them.
- **Its file.** Where the factory has its application project, each type
  is also `types/<name>.toml` there, written from the kept type. A file
  written there by hand or by an agent is read back and taken where it
  reads, or refused by its line (`type.refused`, `resources::typefile`).
  The kept type is the truth, and a missing file is written again.
- **Owned by the type.** Use and Update (`resources::used`, the one door
  for `mw type use|update`, the routes and the client) declare a table of
  the type's name in a group with the owner `type:<name>`, made anew,
  written by hand, keeping the history every table people write keeps,
  and stamped with the type and its version (the columns `type` and
  `type_version` of `collections`, set only by `Spec::typed`, which
  nothing `collection.ensure` reads reaches; a `type` argument is
  refused). Then it applies the type's blueprint under the key
  `type.<name>` at the top of the group, or stops what runs there where
  the type names none. A stop between the two is mended by running it
  again.
- **The owner rule** (`Collections::ensure`, `studio::typedrule`): a table
  whose owner begins `type:` is declared only with that same owner. Any
  other is refused, an instance or a Rust caller with none, with `anew` or
  without, in words that say to update the type. So a newer shipped
  behaviour that declares a table of a type's name in that group is
  refused there; `resources::types::RESERVED` keeps every name the
  factory declares from a type, and the resources suite reads every
  `Collections::ensure` in `crates/` and every shipped script against it.
- **A field taken away** by a new version is declared again hidden and
  not needed, so nothing is dropped and a new row is made without it.
  What people added (columns, saved views) is kept as any declaration
  keeps it.
- **Always by hand**: `Collections::written_by` refuses `by_hand: false`
  on a typed table.
- **In the client** an owner that is a type is never asked of the daemon
  as an instance: it is said as "Of the type *name*", opening the type's
  page (`/resource/type:<name>`), and its process is found among the
  group's live ones by its key (the classic client's `src/views/typeused.tsx`).

## Settings files: rows mirrored as TOML

- A project's settings are rows of the tables a kind of file lists
  (`settings::file::KINDS`: `team` says `agents`; `board` the board's
  columns and `stages`, `segments`, `actions`, `tells`, `chain`;
  `pipelines` `triggers`; `hosting` `flags`), each kind a file
  `<brand::ID>/<kinds>/<project>.toml` of the project's folder, as
  `docs/working/behaviours.md` section 4 has them (`docs/settings.md`;
  the board's `segments` are said as `steps`, `file::said_as`).
  The rows are what anything goes by; the file says them. A table that
  says a project's settings is a line of a kind there, and nothing else.
- A row is known by its title (`name` where the table has none), never
  its number; cells that say nothing, and what the factory keeps of a row
  for itself (`quiet`, `hidden`, `writer_of`), are left out
  (`file::said_here`). Rendering is one order, so the same rows are the
  same bytes (`file::render`, its cases in the settings suite). A table
  kept private, or kept outside the journal's database, is never written
  to a file.
- A file applied (`Settings::apply`) is read strictly, a sentence a line
  (`file::read`), and comes to rows added, changed and taken away
  (`file::changes`), checked each as a write of it would be and written as
  one write with `settings.applied` and what is kept of the file
  (`studio::laid`, `Records::lay`: the turn of every row and of every
  table added to, held from the first read to the write; a row taken
  away goes to the Trash in that write). Something new that writes many
  rows of a project together goes through `lay`. The board's columns are
  the board's declaration and are written after the rows by
  `Board::set_columns`.
- What is kept of each file (`settings::NAMESPACE` in the `kv` of the
  journal that keeps the project's records, which a copy keeps) is the
  version, what the file said, and the last versions with what changed at
  each. A row written anywhere has the file looked at (`Settings::look`,
  following `record.*`): written again where only the rows moved, said to
  differ (`settings.differs`) where the file changed too, and applied
  where the project's files are followed (`settings::followed`: as the
  person who turned it on, never with `settings::NEVER`'s scopes). A start
  looks at every file before it says it is up, so a stop between a write
  and its file is put right then. A scenario of the simulation plays an
  apply stopped at each of its places (`simulated/applied.rs`).

## Reading a table a window at a time

- A table is read a window at a time by the daemon (`GET …/rows`,
  `…/rows/counted`). `windowed::window` decides (order and stretches, what a
  view shows, where a reading got to, `plan`, the figures checked against
  `crates/windowed/tests/cases/figurecases.json`, and `window::statements`); `studio::window` runs
  those statements.
- A number is what is held as one. Text that reads as one is text to
  filters, sorts and figures alike (`crates/windowed/tests/cases/numbercases.json`).
- Every statement names the project and table as literals and the index it
  reads by (`INDEXED BY`), so cost never depends on the planner's guess. A
  walk is a range on an index expression (`> -9e999` for "has a value",
  never `IS NOT NULL`, which walks through every empty row), never a row
  value.
- A column's index (`studio::indexes`, `records_by
  <project>/<table>/<field>`) has project and table as its first columns.
  It is made on demand (when a table of `SMALL` rows or more is first sorted
  or filtered by the column, or when a field declared `indexed` is
  declared), emits `collection.indexed` and is measured; never made by a
  migration step. The database's own list of indexes is the only record of
  them.
- Something new that writes a table's rows other than through `whole`, the
  Trash and `reshape` moves its write mark (`Counted::writing`), or stale
  view counts are kept.
- Something new that reads a table for a page reads a window, never
  `Collections::records`. `windowed.rs` (API suite) checks that each way of
  reading costs the same steps beside a hundred rows and a hundred thousand
  (`ROWS=1000000` by hand); the studio suite checks every statement against
  its plan and every window against the in-memory rules.
- One column of a table laid out in columns (a board's) is read a window at a time by
  `windowed::lane`: the column's rows in the order the column shows them (as placed, from where
  rows arrive, newest, priority, due), its places handed out as cursors marked with the column
  and its order, read from the rows of the column alone (`board.md`, *A board read a column's
  window at a time*).
- Search (`find`) is a check per row beside the view's filter
  (`windowed::window::found`, one rule both in memory and as SQL, part of a
  reading's mark). Going to a row by id or number (`around`) counts its rank
  off the index where no row check applies (`Shape::before`,
  `sorted_before`) and reads backward and forward from it (`From::Of`); a row
  the view hides says why (`kept_out`). Something new a view can filter by is
  a case of both `found::shows_sql` and `found::shown`, and goes into the
  mark.

## A row's page

- Every row of a table the journal keeps (`store: local`) has a page, as Notion's database rows are pages (card 1114,
  decision 0022): Markdown kept in the row's data as `page`, a `document` field no table declares
  (`typed::paged`, `Collection::page_field`, `field_or_page`, `fields_and_page`). It is checked as a document is,
  never required, and offered by `fields::known` and kept by `fields::check` and every read that keeps only what a
  table declares (`field_or_page` in `studio::collections`, `column`, `trash`). A window never carries it: a row
  whose page says something is handed with `paged: true` (`studio::window::handed`), and the row read alone
  (`GET /api/records/{id}`) has it.
- Being a field of the row, it is everything the row is: written in the write of its event, a line of its history
  (`changed its page`, never said from and to) with its earlier text (`studio::earlier` over `fields_and_page`), found
  by search as the row's words (`served::indexed::text_of`), into the Trash and back with the row, carried by a copy
  and a move, read and written by whoever may read and write the row. No table step: it is a key of the data.
- Which tables have one is `Paged`: a board's card, a page of a wiki, a library's document, a mockup and a table that
  declares `page` itself are pages already (`Own`); a table kept as files or by a store service has none, and a write
  of one is refused saying so (`Outside`, `paged::refused`); a table only what keeps it writes has its pages read and
  written only by what keeps it (`Kept`, refused at every door as its other fields are). `page` is not reserved: a
  column called so (a flashcard's Page) stands, and its table's rows have no page beside it.
- It is written in place and together as a wiki's page body is, through the same doors by the row's id
  (`topics::rowpage`: `PATCH /api/pages/{id}` with `fields: { page }`, `base`, `sitting`; `…/live`, `…/live/steps`,
  `…/live/here` with `field: page`): a save is a change of the row (`Records::checked`, `write`), put together a line
  at a time with what was written elsewhere meanwhile (`kernel::merged`), and a room's steps are passed on as
  `topic.live.steps` naming the row and its `table`. Any other field of the row is refused there, and changed as any
  row's. API suite `rowpages.rs`.

## Deleting goes through the Trash

- Something new that deletes goes through the Trash. What is deleted is
  kept, left out of everything that reads what it belonged to, can be
  restored where it was, and is gone for good after the configured number of
  days (`trash.kept`: thirty by default, zero for at once, or forever;
  `kernel::trash` for the plain values).
- The writes are `studio::trash`: a record leaves its table and enters the
  Trash in the one write that emits both (`Collections::trash_saying`, called
  by `Records::remove` and `Board::remove`); a file or folder moves from its
  project's folder into `trash/<id>/` of the data folder (`Projects::delete`,
  `trash_path`: where it came from, then the move, then the row, each found
  and finished by a start); a project's row in the write that forgets it
  (`put_project`).
- **Several rows of one table deleted together** (card 1091, `studio::batch`,
  `POST …/records/batch`) are one thing in the Trash: the first row kept as
  its entry, the rest beside it under `with` as the pages under a page are
  (`Collections::trash_many`), called `<first> and N more`, given back
  together by one restore. Every row is checked as one deleted alone is,
  with every row's turn held from the first check to the write (the turn
  its model's keeper arranges under first, as `trash_saying` takes them), and
  none is taken unless every one may be; each row's `record.removed` says the
  entry (`trash`) and how many went together (`batch`). Setting a column of
  several rows is the same: `Records::checked` for each, then one write
  (`put_many_saying`), each `record.updated` saying `batch`. A relation of a
  table to itself with a reverse is refused there, being written in step one
  row at a time (`depended`).
- Reading the Trash, restoring, deleting for good and emptying is the
  `trash` crate (`trash::Trash`, called by `api::trash` and `mw trash`).
  Whoever could read a thing now sees it; whoever could have deleted it
  restores or purges it.
- A restore may be held narrower (`Trash::restore_only`, `trash::Only`): to a
  kind, and to a project kept with a workspace, said as `only` with a channel
  of that workspace's own (`api::trash`). What it does not allow answers as
  not there. The factory's bot sends it for `trash restore` (decision 0051).
  `Trash::found_for` is the same, writing nothing, for a refusal decided
  before the write. What a project's restore leaves behind is kept with it
  (`Trash::left_behind`: `kv` `trash-left`, `trash.left`), never tried again.
- A Trash row is kept where its project's records are (`KEPT_APART`), so a
  project moved apart takes its own, and a copy of the factory takes every
  row, the folder and the setting.
- Anything that deletes on someone's behalf (a route, an action, the client)
  goes through those doors, never `remove_saying` or `Projects::remove`,
  which delete at once and are for internal deletes (a file a blueprint keeps
  a record in, a work place, a copy's tidying).
- A new kind of deletable thing is a `Kind` with what restores it to its
  row, a case of who sees it and who could have deleted it, and its events
  emitted in the write that moves it. The client says "Moved to Trash" with
  Undo where it deletes, never "Delete forever".
- A channel is trashed through `trash::Trash::delete_channel`.
- **Runs deleted** after the days their project keeps them (`Kind::Runs`,
  card 1042) are the one kind not kept in the Trash's table: a night's
  batches of a project are rows of `runs_deleted` in the journal that keeps
  the project's runs, each run whole in a deletions file of its project's
  archive (`runs::archive::deleted`), so every write of deleting, giving
  back and emptying is one file's. `trash::deleted` lists them a night at a
  time (`runs:<project>:<night>`) to the factory's owner alone (`admin`),
  who alone gives them back (those the spans said now would not delete
  again the next night) and deletes them for good; the Trash's emptying
  takes them at its days, and a project deleted for good takes its own.
- **A copy taken off a message** (`Kind::Posted`, card 1067; `talk::unattached`,
  `DELETE /api/messages/{message}/attachments/{id}`, `mw attachment remove`,
  Remove from this message in the client). The attachment's row stays, marked
  as taken off (`removed`, `removed_by`, `removed_name`, `removed_trash`), so
  the message goes on saying what was taken off and by whom; the mark, the
  Trash's row (written by `studio::trash::put_in`, handed in) and
  `channel.attachment.removed` are one write, then its file moves into
  `trash/<id>/kept`. Seen by whoever reads the channel (`would_read`, as a
  channel's row is); given back or deleted for good by whoever may change the
  message (`Channels::may_put_back`); given back, the mark goes in one write
  with `channel.attachment.restored` (`Channels::put_back_posted`). A file of a
  project taken off a message goes nowhere: only the message's naming of it.
- **One of the factory's own emoji** (`Kind::Emoji`, card 1253; `emojis`, `DELETE /api/emoji/{name}`, `mw emoji
  remove`, Remove in the emoji picker). Its row stays, marked (`removed`, `removed_by`, `trash`), its picture in it,
  so its name is held while it is in the Trash; the mark, the Trash's row (`studio::trash::put_in`, handed in) and
  `emoji.removed` are one write. Seen by whoever holds `emoji:read`; given back or deleted for good by whoever added
  it or holds `admin`, with `emoji:write` (`Emojis::may_put_back`): given back, the mark goes in one write with
  `emoji.restored`; deleted for good, its row goes in the write that takes its Trash row out (`emojis::forget_in`).
- **A table, a library or mockups** is removed whole (`Kind::Table`, card 825;
  `trash::tabled`, `DELETE /api/collections/{project}/{name}`, `mw table remove`,
  Remove… in the client). Its own row of `collections` goes into the Trash
  whole, every column as it was, in the one write that takes it out and says
  `collection.removed` (`trash/src/events.rs`); its rows, their histories,
  what was said, asked and attached on each and its views stay where they are,
  and nothing reads them, since every door to a row asks its table first. So
  it is given back whole by its row put back (`collection.restored`), however
  many rows it has. A library's documents, or the folder of mockups or of a
  table kept as files, go into `trash/<id>/` after the write (left where they
  are when they are the whole project's folder), and come back before it.
  While it is there no table is made under its name
  (`projects::trashed::not_trashed`, asked by `Collections::ensure`): its rows
  keep their ids, which a new one's would be. Deleted for good, its rows and
  all kept of each go in one write with its Trash row
  (`tabled::forget_rows`), with its rows that were in the Trash by themselves,
  and its count is let go of (`Collections::let_go`). Refused where something
  keeps it: the board; a table the project's settings are in
  (`settings::file::KINDS`, handed in by the route); a model's; one a pipeline
  that is on fills; one declared `by_hand: false` whose blueprint is still
  live; one another table names, steers or sits beside. It takes
  `projects:write` (as making one does), `records:write` and `columns`. The
  side panel makes a table with `force`, so that one made again under the key
  of one deleted for good runs its steps (API suite `tableremoved.rs`, client
  check `tableremoved.mjs`).

## Comments and replies

- A comment on a record is a `record.commented` event and a line of the
  record's history; nothing of the record changes (`Records::say_on`). A reply
  says what it answers: `parent`, the number that comment was said at in the
  record's project's journal, which is its line's `seq` (`Records::comment_under`,
  `POST /api/records/{id}/comments` with `parent`, `mw record comment
  --reply-to <seq>`; `board history` numbers what was said). It is checked to
  be something said on that record and put under it where it is no deeper
  than replies go, else beside the deepest (`studio::replied`,
  `kernel::topics::placed_under`). A comment from before replies says no
  `parent` and is read as answering nothing; nothing kept was changed.
- Its line says whom it replied to (`kernel::worded::replied`, called from
  `history::line` with the name on the line of what it answers): the usual
  `<who> said: <words>` becomes `<who> replied to <them>: <words>`, a table's
  own words gain `(replying to <them>)`. An agent's answer on a card or in a
  topic is a reply and is said so.
- A reply is read and told as every comment of its record is: a private
  table's replies by whoever holds its `reads`, and nobody else is told of
  one (API suite `replied.rs`).
- What was said on a few words of a document (`anchor`) is resolved, or
  opened again, by a comment of its own on the same words that says
  `resolved` (`true` or `false`; `Saying::resolved`, `records::RESOLVED`,
  `POST /api/records/{id}/comments` with `resolved`, its words then
  optional, `mw record comment --on ... --resolve | --reopen`). The last
  that says either is how they stand: the client marks resolved words no
  more and keeps every comment (`resolvedOf` in the classic client's `src/anchored.ts`,
  `resolvedChains` in the classic client's `src/replies.ts` for a topic's Comments). Nothing
  said before is changed. Saying `resolved` without `anchor` is refused.
- **Edited, redacted, deleted** (`crates/topics/src/comments.rs`, `mw record
  comment edit | redact | delete`). `Comments::change` is the one door, held
  to a person by kind. Its author's edit rewrites the line's words and adds
  to `data.changes` (`edited`), needs what commenting needs and says
  `comment.edited`; the event that said it stays. A person who manages the
  factory, elevated (`elevated:erase`), redacts (other words) or deletes
  anybody's: `changes` says `redacted` or `deleted`, by whom, when and the
  note, and a deleted line has `deleted: true` and an empty `body`. Its
  replies stand under it; it is not counted (`windowed::commented`,
  `Collections::commented`), shown to agents, searched or kept in an inbox.
  Both rewrite the line in the write that says so, whatever ids a moved
  document's lines are kept under. No Trash: it cannot be given back.
- **Reacted to** (`crates/topics/src/reacted.rs`, `mw react <record> <number> <emoji>`, card 1168, decision
  0028). `Comments::react` puts an emoji on the line by whoever may read the record and may say something on it or
  holds `react`, agents too, and takes theirs back: `data.reactions`, each emoji with who put it there in their
  order, read, changed and written again in one write of the journal that keeps the line, under the record's turn,
  saying `comment.reacted` (heard as a comment's change). A deleted comment takes none. The line a comment said a
  moment ago is written first, as an edit's is. `reply_of` hands them with a page's replies.
- `data.as_said` keeps, from the first change on, which agents the comment
  named and whether it told one to stop: what an edit says asks no agent and
  takes back no asking (`agents::carded::Comment`). An agent whoever said it
  is not shown is not among them, since whoever reads the record reads this,
  but where it did something there. A person an edit newly
  names is told once, from what is owed.
- **Removed words are owed** (`comments.owed` in the `kv` of the journal that
  keeps the line, `topics::comments::OWED`), since
  several files cannot be one write. `served::removed` does it, live and at
  every start, each part again being the same: the events elsewhere, inbox
  lines of one deleted, prompts and logs of the conversation's later turns
  (whole, by `topic:<id>:<top>`, or a card's conversations) with the answer of
  the turn that said it, and what runs kept. A run under way, or a turn not
  over, is left until it ends. **A removal carries what it erases**
  (`erase`, `topics::comments::Erase`), since housekeeping may take the
  events before every run is cleared: the words the removing write takes
  (the line's, and the events' where that journal keeps them; where the
  events are another journal's, `served::removed` reads them there and keeps
  them before it clears them), the fields of each number's copies that hold
  them (the comment's `body`, its news's `said`, and what each run found
  said on), and every run found holding them. A second removal of the same
  comment joins what it takes with what the first kept. A run is found by
  the number of what it heard in its event or in what a `wait` gave it, or
  by `"run":"<id>"` of a run found before, and counts where that copy holds
  the words; it is cleared of `erase.words` with what its own copies hold in
  those fields, never by asking the events, so each run is cleared by
  itself, in any order, whether or not its events are still there. Each run
  found, its words and what it said are kept with the removal before it is
  cleared. A removal owed by a program from before has no `erase`: it is
  read as owing the comment's `body` wherever its event was copied, and
  learns the rest from the events still there, as that program did. What a
  run said on is cleared from a table's line only where its event is still
  there (`record_history` keeps no run). A removal found done is owed
  no more (`comment.settled`) once every handler listening for what carried
  the words has done with it (`Engine::handled`, waited for), the agents'
  dispatch has come past the comment, and no run under way as it was removed
  is at a step that may be a `wait`; until then each run and turn that ends
  has it looked at again, and a start settles what a stop left. Before it
  settles, what the journals' pages keep of its words where no row is (a
  page rebuilt as its table grew) is written over (`journal::scrubbed`,
  security.md). The admin is
  told that whatever is still at work with the words is cleared as that work
  ends.
- Left, and said to whoever removes (`topics::comments::STAYS`): copies made
  before, an agent program's own memory, a page already open, a turn already
  asked, files attached, and what was passed on outside those runs: a
  question or an answer on a card (`card.asked`, the card's `question`, the
  told lines), an instance's own params, a channel post, what a lane's run
  kept of `record.said`, a design pin's title (the first words said on it).
- What finds a comment again by its words treats one whose words were removed
  as found (`kernel::talked::removed`: `topical::say_once`,
  `carded::say_on_card_once`, `oncard::say_stopped`, `told::asks`), so an
  answer is not said again after a stop. New code that finds one so does too.
