<!-- public -->

# A project's settings as files

How a project's work goes is said by rows of its tables: who is in its
fleet, what is done with a card in each column, what more is done with
one, what is pressed on one, who is told what, what runs its pipelines,
and its flags. You can change any of them in the client, a cell at a
time. You can also have them as plain TOML files in the project's folder,
read them as one text, change them as text (yourself, or an agent on a
card), see the change as a diff, and apply it.

The rows are what the factory goes by. A file says them, and they say
the file: change either and the other follows.

## The files

Each kind of setting is a file of the project's folder, under
`mythwright/`:

| File | Its rows |
|---|---|
| `mythwright/teams/shop.toml` | `agents`: who works the board, a row so many agents of one role; and `channel`, where its fleet reports, where that is not the project's own |
| `mythwright/boards/shop.toml` | the board's `columns`, `blocked_start` where it is not the usual, and `kinds` (each a `[[kinds]]` row: `title`, `colour`, `icon`); `stages`, `steps` (the table `segments`), `actions`, `tells`, `chain`: how work goes on the board |
| `mythwright/pipelines/shop.toml` | `triggers`: what runs the project's pipelines, and when; and `fills`: the pipelines that fill its tables, each with its contract |
| `mythwright/pages/shop.toml` | `page-visuals`: one row, `Visuals picked as a page is written`, whether a page's writer picks the passages a moving picture would help most as it writes or revises the page (`on`) and how many at most a page (`most`, 0 to 10; on and 3 to begin with). Asking for a visual at will is never limited by it |
| `mythwright/commands/shop.toml` | `command-wall`: what the project's commands are shown behind their wall (`mw help wall`) |
| `mythwright/automations/shop.toml` | `automations`: what is done by itself as a row of a table is added, changes or comes to match ([automations.md](automations.md)) |
| `mythwright/runs/shop.toml` | `runs-kept`: how long the project's runs are kept whole, and when they are packed |
| `mythwright/hosting/shop.toml` | `flags`: the project's feature flags (what one says in an environment is kept there) |

Each is a definition called after the project (`shop` here), and says
so: it begins with `kind`, `name` and `version`. A file that says another
project's `name` is refused.

A file says only the tables the project has. A table kept private is
never written to a file, since a file is read by whoever reads the
project's files.

```toml
kind = "team"
name = "shop"
version = 3

[[agents]]
title = "worker"
count = 2
model = "fast-1"
role = "worker"

[[agents]]
title = "reviewer"
count = 1
permission = "read"
role = "reviewer"
```

- **A row is `[[table]]`**, with a cell to a line after it. It is known
  by its title (a flag by its name), so the file names no record's number
  and can be copied to another project.
- **A cell that says nothing is left out**, and so is what the factory
  keeps of a row for itself (where a card is in its list, who last wrote
  an environment). Its title comes first, and its other cells in the
  order of their names.
- **Every value is what it is.** There is nothing to work out: no
  expressions, no defaults written in the file. A row that leaves a cell
  out has what the table says an empty cell means.
- **`version`** is which version of the rows the file was written from.
  It goes up each time the rows change. `mw settings versions shop
  board` lists what changed at each of the last fifty, and who changed it.
- **`columns`**, in the board's file, are the board's columns, left to
  right. A file that leaves them out leaves them as they are. Changed,
  they are written after the rows, by the board, which keeps a column
  that still has cards.
- **`blocked_start`**, in the board's file, is what moving a card that
  waits on cards not done yet (its **Waits on**) to `doing` does: `allow`,
  the usual, which a file says by leaving it out (the card is moved, and
  its history says what it waits on); `warn` (the client asks whoever moves
  it first; to `mw` and a blueprint it is `allow`); `refuse` (it is not
  moved, by anybody, with a sentence naming what it waits on). It is said
  on the board's dependency (`blocked_start` of the field `after`, `PATCH
  /api/collections/<project>/board/fields/after`, the board's Settings,
  *Dependencies*), so the file says it whatever changed it, and changed in
  the file it is written after the rows. Said of a board with no
  dependencies, the whole file is refused.
- **`freed`**, in the board's file, is what becomes of a card in Backlog
  (or the board's first column where it has none) once the last card it
  waits on, of this board or another, is done: `stays`, the usual, which a
  file says by leaving it out; `ready` (the factory's bot moves it to
  Ready, within what whoever chose that may do, asked again each time: one
  who may no longer leaves it where it is, and its history says why). It is
  said on the board's dependency as `blocked_start` is (`freed` of the
  field `after`, `mw table column <project> board after --freed ready`,
  the board's Settings, *Dependencies*); applied from the file, it is
  chosen as whoever applies it, who has to be able to move cards.
- **`channel`**, in the team's file, is the channel the project's fleet
  reports in, by its name, where it is not the project's own: one several
  projects' fleets share, say (`channel = "self-education"`). Left out, it
  reports in the project's own. Changed, the fleet is applied again with
  it, as whoever applied the file, after the rows: its agents are made
  members there and the move is said in both channels. A channel that is
  not there, private or archived refuses the whole file (`mw help fleet`,
  *Where the fleet reports*). It is the fleet's own setting, so the file
  says it whatever changed it (`mw fleet channel`).
- The file is written by the factory in one order, so the same rows are
  always the same bytes. Comments you add are not kept when it is
  written again.

## Asking for them

```sh
mw settings list shop
mw settings export shop
mw settings show shop board
```

`export` writes each file from the rows. From then on the file is kept
with them: a row changed anywhere (the client, `mw record set`, a
blueprint's decision) has the file written again, at the next version. A
project that never asked has no files written into its folder.

The files are the project's: commit them with the rest of it, and a
change to how work goes is reviewed like a change to the code.

## Changing a file

Edit the file, then apply it:

```sh
mw settings apply shop board
mw settings apply shop team --from shop.toml
```

- **Every row is checked as a write of it would be**: its table, each
  cell's kind, and whether you may write it (a row that lets an agent's
  program do more, such as `permission = "full"` or `wall = "off"`,
  takes what changing that cell in the client takes).
- **All of it, or none.** Every row it changes, adds and takes away is
  written in one write, said in the journal as `settings.applied` beside
  each row's own `record.*`. If anything is wrong nothing is written, and
  you are told each thing, with its line:

  ```text
  mythwright/teams/shop.toml was not applied, and nothing of it was written:
  - line 9, in `agents`: `count` must be a number
  - line 10: `agents` has no column `modle`; did you mean `model`?
  ```

- **A row the file leaves out is taken away**, into the Trash. A title
  changed is a row taken away and another added.
- **A file written from an earlier version** than the rows are at now is
  not applied over what changed since: you are told what version it was
  written from, and what each version since changed and who changed it. `--force` applies it over them.
  Or export again (`mw settings export shop board --force`) and make the
  change there.
- **A file changed and not applied** is never written over: if the rows
  change meanwhile, the factory says the two differ
  (`settings.differs`) and leaves both as they are.

## Following the files as they change

```sh
mw settings follow shop
mw settings follow shop --off
```

With the files followed, a file saved in the project's folder (by an
editor, or a card's work merged there) is applied as it is heard, with
nobody running `apply`. The factory cannot tell who changed a file on the
disk, so it is applied as whoever turned following on, and never with
what lets a program at your device run more (`shell`), uses or names a
secret (`secrets:use`, `environments:secrets`), changes agents
(`agents:write`) or manages the factory (`admin`).

If a row needs one of those permissions, the factory leaves the file and
rows alone and says why in the project's channel. Review the file and
apply it yourself with `mw settings apply`.

A team file always needs an explicit apply by someone with `agents:write`.
The same scope protects changes to the fleet's rows in the board file.

A followed file may name a blueprint by its version (`recipe@2`) where the
project has it itself, the factory keeps it or it ships. Another project's
version reads as one that is not there, whoever follows the files. Apply
such a file yourself, or load that version in this project.

Whoever turns following on vouches for what lands in the folder within
those bounds: anybody whose change is merged there can change how work
goes on the board. Only a person can turn it on, signed in as themselves,
never a key or an agent; what they hold is asked again at every apply.

## Changes take effect live

A file applied is in effect when the command answers, as a row changed in
the client is: the next card goes the new way. A card already under way
keeps what it began with. A card in review is reviewed, and what was laid
after its review is done, as they stood when its review began; a card
being worked goes through its list as it stood when its turn came.

If the daemon is stopped while a file is applied, it comes back with all
of it or none of it, and the file is written again from the rows as it
starts: nothing is half applied, and nothing is lost.

## What is not a file

What the work writes is never in a file: cards, an A/B test of a card,
what a flag says in each environment, secrets' values, and
comparisons under way. A project's environments are not in a file yet:
they are changed as `mw project environment` says.
