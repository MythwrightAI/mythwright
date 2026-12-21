//! `help pipeline`: a project's pipelines, each said by what it does.

pub fn pipeline() -> String {
    let (cli, folder) = (brand::CLI, brand::ID);
    format!(
        "{cli} pipeline list <project>
{cli} pipeline show <project> <name>
{cli} pipeline set <project> <file | ->
{cli} pipeline on <project> <name>
{cli} pipeline pause <project> <name>
{cli} pipeline sync <project> <name>
{cli} pipeline keep <project> <name> <field>
{cli} pipeline remove <project> <name>
{cli} pipeline round <run>
{cli} pipeline rounds <project> <name> [--limit N] [--after <run>]
{cli} pipeline ran <project> <blueprint>... [--since MS]

A pipeline turns something that happened into something kept: what sets it
off, and what it writes or runs. `build.ran → build-times` fills a table from
what a script says happened; `as main moves → gates` runs a blueprint of
the project's own as a row of its `triggers` says (`{cli} record add <project>
triggers pipeline=gates on=branch branch=main`; by hand, as a branch moves,
as a card comes to a column, every so long, or at a time of day). A row of
the clock that comes due and runs nothing is told in the inbox of whoever
started the project's pipelines. `list` lists both, each so, those that
fill a table with their steps; the rest of these are of those that fill.

One that fills a table says where its rows come from, and the factory fills
them: a build wrapper, a CI job or a deploy script says what happened (`{cli}
emit build.ran --from build.sh ...`, with a key that may say it) and the
pipeline makes it a row. Its contract is one TOML text:

  name = \"Build times\"
  fills = \"build-times\"          # the table, made if the project has none

  [source]
  kind = \"event\"
  topic = \"build.ran\"            # who may say it is the key's scope
  items = \"items\"                # optional: the event carries a list of rows by
                                 # this name, each made a row as `[[fields]]` say

  [sync]
  when = \"each\"                  # as each event comes; a file: once, asked (Sync
                                 # now), every 1h, at 02:00 Europe/Zagreb, or watch
  key = \"release\"                # a field a row is known by: said again, the row
                                 # is changed; none, and a row is added each time
  approve = \"shape\"              # a file kept in sync: asked only where its shape
                                 # changes (and past the guard), or every round
  deletes = \"trash\"              # a file kept in sync: rows it has not got go to the
                                 # Trash (guarded), or `keep` them
  history = true                 # each round keeps its diff
  makes = false                  # optional: only changes rows another pipeline
                                 # made, found by the key; makes none

  [keep]                         # optional: a row not written for `days` goes to
  days = 7                       # the Trash on the project's night, and from there
  trash_days = 1                 # for good after `trash_days` (1 unless said)

  [[views]]                      # optional, each a view its table is made with,
  name = \"Latest\"                # listed by their names, and it opens at the first;
  sort = \"took\"                  # sorted by a field (`down` for the largest first),
  down = true                    # and gathered by one (`group`); `all` alone where
                                 # the contract says none. Set again over a table
                                 # its pipeline keeps, they take the place of the
                                 # views it declared before; one saved stays

  [[views]]                      # laid out as a chart (or `list`, `gallery`):
  name = \"Over time\"             # what it draws, as a view's chart says it, a
  layout = \"chart\"               # line for each value of `colour`
  chart = {{ kind = \"lines\", x = \"date\", y = [\"seconds\"], colour = \"result\" }}

  [shape]                        # optional: a blueprint of the project's own,
  blueprint = \"insights-shaping\" # handed what came (`data`) and `with`, gives
  with = {{ shapes = \"build\" }}    # back `data` or `none` (why nothing is written)

  [[fields]]                     # one for each field of a row
  from = \"seconds\"               # what came, by name (`a.b` for one inside another)
  to = \"took\"                    # the table's field
  kind = \"text\"                  # text, number, flag, date, list, choice, record, records
  change = \"duration\"            # optional, one of: trim, duration, waited, hours,
                                 # seconds-from-ms, moment-from-ms, first:<n>, lines,
                                 # split:<sep>, date:<format>, mask, hash

A choice says what it may be (`of = [\"passed\", \"failed\"]`), and may say the
colour each is drawn in where the pipeline declares its table (`colours = {{
passed = \"green\", failed = \"red\" }}`: default, grey, brown, orange, yellow, green,
blue, purple, pink or red). Any field may say what it is for (`description =
\"How the build ended\"`), and a choice what each option means and a longer name
of it (`descriptions = {{ c = \"processors 16-23\" }}`, `labels = {{ c = \"Lane C\" }}`),
shown wherever the option is read while the row keeps its word. A table keeps each choice as lowercase words joined
by dashes, and so is a value that came: `daemon with a page` is kept as
`daemon-with-a-page`, said however it is written; two options a table would
keep as one, or one with no letter or digit, are refused. A record or records
says the table it names (`of = \"board\"`). A field of a pipeline that fills a row
from each event may say `event = \"actor\"` in place of `from`: who said the event,
as the factory recorded it (a person as `user:<id>`, an agent, a key's device), never what
the event carries. A date is a day (`2026-11-30`) or
a day with its time and zone (`2026-12-07T18:17:00+01:00`), which the table
sorts and charts by. A field that the event does not say is
not written, so a later event keeps what an earlier one said. A value that does
not fit its field, or that the table refuses (a choice it does not offer, a
record that is not there), is left out and said with why; the rest of the row
is written, and a round fails only where the row cannot be. A source of another
kind than an event or a file, and a time other than each (for an event) or
once, asked, every, at and watch (for a file), are refused for now (\"not
yet\"), so a contract written today is read the same later.

Set again over a table only its pipelines write, a contract that writes a
field the table lacks has it added, and one of words it now says is a date
makes it a date once every row's words are dates; until then the words stay,
dates are written as words, and setting it says so. Say those rows again, as
dates, and set it again.

An event that says `items` carries many rows at once, as the OpenTelemetry
routes say a project's spans, points and log records ({cli} help otlp): each
item is made a row by the fields, those already kept found by the `key` in one
read, and the round writes what it adds and changes together, as one. An event
carries at most 1,000 items; those past them are refused and counted
(`over`). Such a contract takes no `[shape]`.

Its `[source] where` keeps only the items it picks, every condition to hold:

  where = [
    {{ field = \"service\", in = [\"storefront\"] }},
    {{ field = \"status\", is = \"error\" }},
    {{ field = \"route\", starts = \"/checkout\" }},
  ]

Each says a field of the item (named as `from` names one) and one word: `is`,
`in` (any of a list), `not` (one value or a list), `starts`, `at_least` or
`at_most` (a number, or a log level as trace, debug, info, warn, error or
fatal; a field read into a number column takes a number). An item
that does not pass is counted (`filtered`) and no row is made of it, so two
tables may hear one signal and each keep what it wants of it.

Conditions may be joined by or: a group `{{ any = [...] }}` holds where any
one of its conditions does, `{{ all = [...] }}` where every one does, and a
group may hold groups, three deep at most, twenty conditions in all:

  where = [
    {{ field = \"service\", is = \"storefront\" }},
    {{ any = [{{ field = \"status\", is = \"error\" }}, {{ field = \"ms\", at_least = 2000 }}] }},
  ]

keeps the storefront's spans that failed or took two seconds or more. A
`where` of conditions alone reads as it always did, every one to hold.

A text field may be kept masked in its table (`change = \"mask\"`, every value
`‹masked›`) or, in a contract of items, hashed with the project's telemetry key
(`change = \"hash\"`), as the project's redaction hashes: the same value the
same hash, never the value. An item's attributes are an object, `attributes`,
whose keys may have dots of their own: `from = \"attributes.http.method\"`.

A contract that says `[keep]` keeps its table's rows for so many days after
each was last written (1 to 3,650). Each project's night, once its runs are
packed ({cli} help logs), sends the rows past them to the Trash, a thousand at
a time, each thousand one entry there, given back whole and gone for good after
`trash_days` (0 to 30), or the factory's own keep where that is shorter. A row
written again is young again. A table people write by hand is never trimmed,
nor a row somebody mended by hand: the night says it passed them over.

A pipeline may keep a table to the rows of its last days instead of filling
one. Its contract says its name and `[retain]` alone:

  name = \"Build samples, last 30 days\"

  [retain]
  table = \"build-samples\"        # the table it keeps
  days = 30                      # how many days of rows it keeps, 1 to 3,650
  field = \"date\"                 # optional: a date field a row is aged by; left
                                 # out, each row is aged by when it was made
  when = \"at 03:00 Europe/Zagreb\" # or `every 6h` (a minute at the least)
  deletes = \"trash\"              # or `forever`: let go for good, no Trash entry

Each round sends the rows past its days to the Trash, a thousand at a time,
each thousand one entry there, given back whole. A row dated before the day
so many days ago goes; one whose field says no date stays. A row somebody
mended by hand stays too.

A round is the factory's own doing for the pipeline, never whoever set it:
its entries say so. It may keep a table only pipelines write, or one people
write where you may change its rows. The board, a table the factory reads
(`fills`) and one kept outside the factory are refused. `list` shows each
round's rows removed under Writes; `pause` stops it until `on`.

A file's pipeline is made by smart connect ({cli} help connect): `when =
\"once\"` made its table once, and nothing runs it again; `when = \"asked\"`
keeps the table in sync with the file, by its `key` (one with none only adds
rows, and is read once). `sync` begins a round of it, as you: the file read
again (the same file writes nothing, and says so); a changed shape (a column
new, gone, or of another kind) writes nothing and asks you to approve the
contract's next version; then each row found among the table's by its key,
added or changed (a row somebody changed in the table since the last round
made what the file says, and named); then the rows the file has not got taken
away into the Trash, which waits for you first where they are more than a
fifth of the table or the file has none. A round that waits says so in your
inbox, and is approved or declined with `{cli} connect accept|refuse <id>`.
`keep` keeps one connected once in sync from then on, each row known by
`field`, which no two of its rows may share; `pause` stops `sync` until `on`.

A file kept in sync is also synced by itself where its `when` says so, each
round as Sync now begins one, as whoever last set the pipeline (and asks
them where it waits): `every 1h` (so long after the round its timer last
began, a minute at the least), `at 02:00 Europe/Zagreb` (once a day at that
time in that zone, the days before it where not every day: `mon,thu 09:30
UTC`), or `watch` (as the file changes, once it has been quiet two seconds,
so a file written in bursts is read once). A round due while one is under
way is not begun; a file that changes while one is under way has one more
after it, however often it changed. A time that came while the factory was
stopped is one round as it starts again, and a file that changed meanwhile
too; the round says so. `pause` stops them until `on`; `show` says when the
next one begins.

`set` adds a pipeline, or makes its next version where one of its name is
there; it is refused, a sentence for each thing wrong, where the contract is
wrong or does not fit the table it fills: a field the table lacks or holds
as another kind, a choice that may be what the table's column does not offer
(take those out of the contract, or add them to the column first), or a
column the table needs that no field writes (add a field for it, or make the
column not required). A contract that makes no rows (`makes = false`) has a
key, is not held to the columns a table needs, and writes nothing where no row
of its key is kept, saying so.
Each version is a line of the row's
history, with who made it, its text before kept (Earlier text). Contracts are
rows of the project's `fills`, written in its pipelines settings file beside
its triggers (`{folder}/pipelines/<project>.toml`, `{cli} help settings`).
`pause` fills nothing while it is paused, and `on` fills what was said
meanwhile, in the order it was said, then goes on: what the factory still keeps,
14 days of it and the newest 50,000 events, and past that `on` and the pipeline
say its rows are possibly incomplete; `remove` puts it in the Trash,
its table and rows staying, and set again it fills what is said from then.

`list` shows each that fills with its steps, and what each came to in the last day:
1 Source (the event, who said it, what it called itself with `--from` and on
which device), 2 Reads (how many, and the values refused), 3 Shapes (the
contract's version and fields), 4 Writes (rows added, changed and removed, and
the rounds that failed). A round is one run of the pipeline's `std/fill`:
`round <run>` (or `{cli} run <run>`) shows its rows added with their fields,
changed with each field's was and now, and removed. `rounds` says its rounds,
the latest first, fifty at a time unless --limit says, each with how it went
and what it wrote; the line after the last says how to read on (--after).
`ran` says, of each pipeline a project's triggers run by the blueprint it
runs, when it last began, how often and how many failed since a day ago (or
--since), and its latest runs, as the Pipelines page shows it in a row.

Each process that runs one is called by the pipeline's name (`{cli} processes
--label pipeline`). The Pipelines page of the project shows the same, each
pipeline said by what it does, and a table a pipeline fills names in its
Automations the process that fills it, which opens that process's page: its
runs, its steps laid out, and what each step received and gave."
    )
}

/// `help connect`: smart connect, a file of a project made a table, once or kept in sync.
pub fn connect() -> String {
    let cli = brand::CLI;
    format!(
        "{cli} connect <project> <file> [--sync [--when <when>]] [--names-only] [--agent <name>]
{cli} connect list <project>
{cli} connect show <id>
{cli} connect accept <id> [<contract file | ->]
{cli} connect refuse <id> [<why>]

Makes a file of a project a table, once (or with --sync, kept in sync with
it: read again by its key each time somebody asks, `{cli} pipeline sync`,
its rows the file's; and by itself where --when says so: `every 1h`, `at
02:00 Europe/Zagreb` or `watch`, as it changes): CSV or TSV, JSON (a list of objects,
or an object holding one) or JSON Lines, of 50,000 rows and 16 MB at most,
from the top of the project's folder. Its letters (UTF-8, UTF-16, Latin-1),
what parts a line and whether its first line names the columns are guessed.

1 Read      the file, its columns, and the kind of each guessed from its values
            (a number, a flag, a date and how it is written, a choice of a few
            values, or text)
2 Propose   one of the project's agents (the one --agent names, else whichever
            is free) is asked for a contract, as a pipeline that fills a table
            is written ({cli} help pipeline): shown the column names, their
            kinds and counts and the first 20 rows cut to 200 letters a value;
            with --names-only, or where a table keeps the file private, the
            names alone. Never the file, nor where it is: its program is not
            shown the file where its wall holds. An answer that does not check
            is asked about once more with what was wrong; with no agent, or no
            answer that checks, the factory's own guess is offered, and said so.
3 Approve   you are told in your inbox. `show` prints the contract and what the
            agent changed of the guess; `accept` approves it and makes it (a
            contract file of your own instead, checked as the agent's was,
            refused in a sentence where it is wrong); `refuse` declines it and
            makes nothing. It waits seven days.
4 Make      the table is made, and its rows are yours to change afterwards
            (kept in sync, they are the file's: what is written there is made
            what the file says by the next round, and named in its report).
            Where a table keeps the file private, the new table is kept so too.
5 Load      its rows are laid down 1,000 at a time; a value that does not fit
            its field is left out and said, with its row; a row whose key is
            said by one before it is left out whole. A daemon stopped anywhere
            goes on where it was, and lays no row twice.
6 Report    a line in your inbox; the contract is kept as the pipeline the table
            came from (`{cli} pipeline show <project> <name>`): connected once,
            nothing runs it again; kept in sync, `{cli} pipeline sync` does.

Asking takes blueprints:run, records:write and projects:write, and reading the
file; only whoever asked decides (or an owner), never an agent."
    )
}
