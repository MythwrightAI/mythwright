# Connecting a file: a CSV or JSON file made a table

Smart connect makes a file of a project a table, once or kept in sync. An
agent of the project proposes how (what the table and its fields are
called, what kind each column is, how a date is written, which field a row
is known by), you look at what it proposes and approve it, change it or
decline it, and the factory makes the table and loads the rows.

- **Once**: afterwards the table is yours, and you change its rows by hand
  like any other.
- **Keep in sync**: the table is the file's. Each time somebody presses
  **Sync now** (or `mw pipeline sync`) the file is read again and the
  table's rows are made what it says, each row found by its key (a field no
  two rows share, an id or an email); and by itself where you say so:
  every so long, every day at a time, or as the file changes. See *Kept
  in sync* and *Synced by itself* below.

## What can be connected

- CSV or TSV (what parts a line, a comma, a semicolon, a tab or a bar, is
  guessed, and so is whether the first line names the columns), JSON (a
  list of objects, or an object holding one; an object inside a row is read
  a level down, as `customer.name`) and JSON Lines (an object a line).
- Letters written as UTF-8, UTF-16 (with the mark that says so) or Latin-1.
- 50,000 rows and 16 MB at most. A bigger file is refused, in a sentence:
  connect a part of it.
- A file of the project's folder. One from your computer is put there first
  (in the client it goes to `imports/`).

## In the client

1. **Smart connect…** in a project's Pipelines page, or in a table's
   Automations, under *How its rows get here*.
2. Choose the file: one of the project's, or one from your computer.
   Choose how the table is kept: **Once**, or **Keep in sync**, and when
   it syncs: when you press Sync now, every so long (`1h`), every day at a
   time (in your clock's zone unless you write another), or when the file
   changes. Choose
   what the agent is sent: the column names and the first 20 rows
   (each value cut to 200 letters), or the names alone. A file a private
   table keeps is sent as its names alone, whatever you choose.
3. The factory reads the file and asks one of the project's agents (the
   one you name, else whichever is free) for a contract. It never sends the
   file or where it is, and the agent's program is not shown the file where
   its wall holds. An answer that does not check is asked about once more;
   with no agent, or none that answers well, the factory's own guess is
   offered, and it says so.
4. A line in your inbox says the proposal waits for you. Open it: the file
   (what it is, how many rows, each column), **What the agent changed** of
   the factory's guess, a sentence each, and the contract as text you can
   change. **Approve** makes it (a change that does not check is refused
   in a sentence, and nothing is made); **Decline** makes nothing. It waits
   seven days, and for one decision: once it is approved or declined, a
   second is refused, even where the factory was stopped before it went on.
5. The table is made and its rows loaded, a thousand at a time. Its
   columns are in the order the contract says them, and its first column,
   which a row is known by, is the file's first where that is text. A value
   that does not fit its field is left out and said, with its row; a row
   whose key a row before it said is left out whole. A line in your inbox
   says what came of it.
6. The table's Automations say **Came from: customers.csv**, connected once:
   it does not sync (or, kept in sync, **Fed by** its pipeline, and what a
   change made there becomes). The contract stays as the pipeline the table
   came from, listed with the project's pipelines.

## Kept in sync

A table kept in sync is filled by its pipeline: its contract says
`[sync] when` (`"asked"`, or when it syncs by itself, below) and the `key`
a row is known by. A contract with no
key only ever adds rows, so it is read once (`when = "once"`); one kept in
sync without a key is refused, in a sentence.

**Sync now** (on the pipeline's row of the Pipelines page, in its drawer,
or `mw pipeline sync shop Customers`) begins a *round*, as you:

1. The file is read again. Where it is the file the last round read (its
   fingerprint the same), nothing is written, and the round says so.
2. Where its shape changed (a column new, gone, or holding another kind of
   thing), nothing is written: the agent is asked for the contract's next
   version (the factory's own guess where none answers), and a line in your
   inbox says it waits for you, as a new connect's proposal does, with
   what changed of the file and what the version changes of the one in
   force. A column gone keeps its field in the table, with what its rows
   say; a column of another kind is written to a new field. Approved, the
   table is given the fields it adds and the round goes on with it;
   declined, nothing is written. A new table or a new field is never made
   without your approval.
3. The file's rows are found among the table's by the key: a row the
   table has not got is added, one that says something else is changed.
   A row somebody changed in the table since the last round is made what
   the file says, and named in what the round wrote.
4. Rows the file has not got go to the Trash. Where that is more than a
   fifth of the table, or the file has no rows at all, the round waits for
   you first: **Take them away**, or **Keep them** (they stay, and the next
   Sync now asks again). `deletes = "keep"` keeps them always.
5. A line in your inbox says what it came to: rows added, changed and
   removed, values left out, rows overwritten.

Each round keeps what it did (`history = true`, the default): its run says
the rows it added with their fields, each changed with what each field was
and is now, and each removed, with where it is in the Trash. In the
pipeline's drawer, **Runs** lists the rounds and **Diff ›** shows one;
**Restore** puts a removed row back. A round says how many rows it read,
how many it wrote and how long it took.

`approve = "every"` in the contract (Edit, in the drawer) asks you before
every round that would write anything, removals and all; `"shape"`, the
default, asks only when the file's shape changes, and past the guard.

**Pause** stops Sync now until **Resume**; a round already going on goes on.

### Synced by itself

A pipeline kept in sync may also be synced by itself, as its contract's
`[sync] when` says:

- `"every 1h"`: so long after the round its timer last began (a minute at
  the least): **Every hour**.
- `"at 02:00 Europe/Zagreb"`: every day at that time in that zone (the days
  before it where not every day: `"at mon,thu 09:30 UTC"`): **At 02:00**.
- `"watch"`: as the file changes, once it has been quiet two seconds, so a
  file written in bursts is read once, whole: **When the file changes**.

Each is a round as Sync now begins one, as whoever last set the pipeline
(connected it, changed when it syncs, or resumed it), who is asked where
the round waits for somebody, and told what it wrote in one line of the
pipeline's, raised each round. A round never begins while another of the
pipeline is under way: one due then is not begun (the round under way
reads the file as it is), and a file that changes then has one more round
after it, however often it changed. Sync now still works whenever you
press it.

A time that came while the factory was stopped is one round as it starts
again, however many came; a file followed that changed while it was
stopped is noticed as it starts (the file is other than the last round
read it), one round. Each says so: *It was due while the factory was
stopped, and began as it started again.*

The pipeline's drawer and the Pipelines table say when it syncs and, on a
timer or at a time of day, when it next does; **Change…** in the drawer
(or Edit, `when = "..."`) changes it, the contract's next version.
**Pause** stops all of it until **Resume**; a timer then counts from the
Resume. A file connected once is kept in sync first (below), and a file
kept in sync stays so: Edit refuses `when = "once"`.

A table connected once is kept in sync from then on with **Keep in sync…**
in its pipeline's drawer (or `mw pipeline keep shop Customers email`),
choosing the field a row is known by, which no two of its rows may share.
Its next Sync now reads the file as it is then.

### What a hand edit becomes

A table kept in sync is the file's: the client writes none of its rows by
hand, and says so in the table's Automations. A row changed some other way
(through the API, by a script or an agent) is made what the file says by
the next round that writes, and named in that round's report; a row added
that the file has not got goes to the Trash with the rest. To change what
the table says, change the file and press Sync now. A round of a file
that has not changed writes nothing, so a change made in the table stays
until the file changes.

## From a terminal

```sh
mw connect shop data/customers.csv              # or --sync, --names-only, --agent scout
mw connect shop data/orders.csv --when "every 1h"   # kept in sync, and synced each hour by itself
mw connect list shop
mw connect show in_…                             # the proposal and what changed
mw connect accept in_…                           # or: accept in_… my-contract.toml
mw connect refuse in_… "the wrong export"
mw pipeline sync shop Customers                  # Sync now: a round, as you
mw pipeline keep shop Customers email            # one connected once, kept in sync by email
mw pipeline pause shop Customers                 # and: mw pipeline on shop Customers
```

A round that waits for you is shown and decided as a proposal is (`mw
connect show`, `accept`, `refuse`), by the id its inbox line names.

`mw help connect` says every part, and `mw help pipeline` what a contract
says.

## Who may

Asking takes running blueprints and writing the project's records and
files, and reading the file; so does Sync now, which only a person
presses. Only whoever asked decides (or an owner), and never an agent. A
round, like the connect, is read whole only by whoever may read the file
and the table. Where a private table keeps the file, the table made of it
is kept as private.

## What comes later

A SQLite file with several tables; a web address; rows a caller pushes.
Each is a later card of the pipelines' design (a `when` of `called` is
refused as not yet).
