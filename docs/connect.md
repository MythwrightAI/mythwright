# Connecting a file: a CSV or JSON file made a table

Smart connect makes a file of a project a table, once. An agent of the
project proposes how (what the table and its fields are called, what kind
each column is, how a date is written), you look at what it proposes and
approve it, change it or decline it, and the factory makes the table and
loads the rows. Afterwards the table is yours: you change its rows by hand
like any other.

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
   Choose what the agent is sent: the column names and the first 20 rows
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
   it does not sync. The contract stays as the pipeline the table came from,
   listed with the project's pipelines.

## From a terminal

```sh
mw connect shop data/customers.csv              # or --names-only, --agent scout
mw connect list shop
mw connect show in_…                             # the proposal and what changed
mw connect accept in_…                           # or: accept in_… my-contract.toml
mw connect refuse in_… "the wrong export"
```

`mw help connect` says every part, and `mw help pipeline` what a contract
says.

## Who may

Asking takes running blueprints and writing the project's records and
files, and reading the file. Only whoever asked decides (or an owner), and
never an agent. Where a private table keeps the file, the table made of it
is kept as private.

## What comes later

Syncing again as the file changes, on a timer or by Sync now; deletions to
the Trash; a SQLite file with several tables; a web address. Each is a
later card of the pipelines' design.
