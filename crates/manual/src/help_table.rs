//! What the command line says of a project's table as a whole: removed
//! into the Trash, and given back whole from there; of one of its
//! columns, said or changed as the client changes it; what it is about
//! (its rows a window at a time, what a view counts, its comments and
//! speakers, what names a row); and of a board's columns and the colour
//! each is drawn in.

/// Help for this topic, or `None` if it is not it.
pub fn topic(name: &str) -> Option<String> {
    let cli = brand::CLI;
    match name {
        "form" | "forms" => Some(format!(
            "{cli} form read <project> <form>
{cli} form send <project> <form> [field=value]...
{cli} form sent <project> <form> [--before <seq>]
{cli} form senders <project> <form> [members|user:<id>|group:<id>]...

A form (`form_…`, its id) is a view of a table that others fill in, each
send one row of it. It is found by its id among its project's tables, and
is read and sent only by a person signed in whom it lets in: whoever may
change its table, or whoever its senders name while whoever said so may
change the table still. Nobody else learns whether it is there, nor its
table's name: each is told there is no such form, or it is not theirs to
send. A key sends none.

`read` says what it asks, each question by its field (`*` where it must be
answered), and how many sends are left where it is limited for each
person. `send` adds the row: each answer `field=value`, a list between
commas. Past how often it may be sent, it says so and when the next is
taken. `sent` says what you sent through it, newest first: when, and
each answer as you sent it, read from what was said to you alone as you
sent it and never from the table, so a row changed since is not shown and
nobody reads anybody else's sends, the factory's owner among them; fifty
at a time, `--before` going on to older ones, as far back as the factory
keeps its events. `senders` says who may send it (`members`, a person by
`user:<id>`, a group by `group:<id>`), by whoever may change the table.

In the client, Add a view makes one, edited where it is drawn; Share
gives it its id, and Copy link its address,
`/form/<project>/<table>/<form>`."
        )),
        "table" | "tables" => Some(format!(
            "{cli} table remove <project> <table>

A table of a project, a library or mockups, removed into the Trash whole:
its rows, the history of each with what was said and attached on it, its
columns and its views. A library's documents, and the folders of mockups
or of a table kept as files, go into the Trash with it, out of the
project's folder; where they are the whole of the project's folder they
stay as they are. Nothing reads it while it is there, and no other table
is called its name. `{cli} trash` lists it, `{cli} trash restore <id>`
gives it back where it was, and it goes for good once it has been there as
long as the factory keeps what is deleted (`{cli} help trash`).

It takes what making a table takes (`projects:write`), and changing its
rows and its columns (`records:write` and `columns`). It is refused, with what to do first, where something
keeps it: the board, which the project's work is given out from; a table
the project's settings are kept in (`{cli} settings`); one whose rows the
program itself reads (pipelines' contracts, automations, saved requests);
one a pipeline that is on fills (pause it, or remove it); one whose
blueprint still runs (`{cli} stop` it); and one another of the project's
tables names in a column, steers or sits beside.

The client offers the same as Remove… on a table's menu in the side panel,
on a library's in the Pages panel and in a table's settings.

{cli} table columns add <project> <table> <label> [--kind <kind>] [--of <a,b>] [--like <column>] [--button <json>]
{cli} table columns remove <project> <table> <column>

A column added, as Add a property adds one: what its head says, what it
holds (`--kind`, text where none is said), what a choice offers or a
relation names (`--of`), the column it is a copy of (`--like`), and of a
button what a press does (`--button`). It is said with the name it is
known by, which `table column` takes. `remove` takes away a column
somebody added, with what the rows held in it; a column the table
declares is its declaration's.

{cli} table rows <project> <table> [--view <view>] [--sort <a,-b>] [--find <words>] [--query <line>] [--fields <a,b>] [--limit <n>] [--after <place>|--before <place>]
{cli} table counted <project> <table> [--view <view>] [--figures <column:figure,...>] [--find <words>] [--query <line>]
{cli} table commented <project> <table>
{cli} table talked <project> <table>
{cli} record named <record> [--table <table> --field <column>]

What a table is about, read as the client reads it beside its rows.
`rows` is a window of the rows a view shows (every row where no view is
said), as you changed the view and have not saved it: sorted by columns
between commas, each greatest first after `-`, held to words searched for
and to a line in the syntax of issue trackers' search, with the fields
asked, a hundred at a time unless --limit says (two hundred at most); the
line after the last says how to read on (--after).

`counted` says how many rows the view shows of how many the table has, how
many are in each band of the column it is gathered by, and its figures, or
those asked (`points:sum,due:filled`). Where it has not counted every row,
it says so and how many it looked through. `commented` says how many
comments each row has, and `talked` who said something on each, people
and agents alike. `record named` says the rows that name a row: of each
relation turned on to show on its table, or of the one said. Analytics,
its history a window at a time, is `table activity` (`{cli} help
analytics`).

{cli} table column <project> <table> <field>
{cli} table column <project> <table> <field> --icon <icon> | --icon declared
{cli} table column <project> <table> <field> --label <words> | --file on|off|declared | --show-on on|off | --show-chart <json>|off
{cli} table column <project> <table> <field> --kind <kind> [--of <a,b>] | --of <a,b> | --rename <option> --to <option>
{cli} table column <project> <table> <field> --colour <option>=<colour>... | --colour declared | --blocked-start <word> | --freed stays|ready | --button <json>
{cli} table column <project> <table> <field> [--description <words>] [--describe <option>=<words>]... [--option-label <option>=<words>]...
{cli} table column <project> <table> <field> --after <column> | --first | --last

One column of a table, said as it is (its name, what it holds, and what
somebody chose of it), or changed one thing at a time, as its menu in the
client changes it:

  --icon          the icon its head is drawn with, by its name
                  (`calendar-days`), or as its table declares it
  --label         what its head says; \"\" for its name again
  --file          whether its words name a file of this machine, opened
                  from where they are shown (a text column), or as its
                  table declares it
  --show-on       of a relation to a table: whether each row it names lists
                  the rows that name it, among its properties (a day's Week:
                  each week lists its days)
  --show-chart    of a relation shown so: the rows that name a row drawn
                  there as a small chart of this table's columns rather
                  than listed, as JSON (`{{\"kind\": \"lines\", \"x\": \"at\",
                  \"y\": [\"cpu\", \"memory\"]}}`: a build's samples over its
                  seconds), which shows them too; off lists them again
  --kind, --of    what a column somebody added holds, and of a choice or a
                  relation what it offers or names; --of alone puts what a
                  choice offers in another order, or changes it
  --rename, --to  one thing a choice offers called something else, in every
                  row that chose it
  --colour        the colour of an option of a choice (`done=green`), or the
                  colours its table declares again
  --description   what the column is for, shown on hovering its head and
                  under its name in a form; \"\" for none, `declared` for
                  as its table declares it
  --describe      of a choice, what an option means (`c=processors 16-23`),
                  shown wherever the option is read: a cell, a filter, a
                  group, a chart's legend, a form; the row keeps the word
  --option-label  of a choice, a longer name of an option (`c=Lane C`),
                  shown beside its word where there is room
  --blocked-start of a table's dependency, what moving a blocked card to
                  where cards are begun does
  --freed         of a board's dependency, what becomes of a card in
                  Backlog once the last card it waits on is done: `stays`
                  (the usual) or `ready`, moved there by the factory's bot
                  within what you may do, asked again each time
  --button        of a button somebody added, what a press does, as JSON;
                  a list of them for several side by side
  --after, --first, --last
                  where it stands among the table's columns: just after
                  another, before them all or after them all; one order
                  for the table, which its properties, a row's form and a
                  view that says no order of its own all follow, and which
                  stands when its table is declared again

What it is called, where it stands, whether it opens a file, whether it
shows on what it names and the order and colours of a choice are how the
table is looked at, for whoever may save a view (`records:write`); what it
holds and offers, of whoever may change the table's columns (`columns`). What it and its options
say of themselves (a description, an option's meaning and longer name) is
said by whoever may change its columns, of a declared table too, and stands
over what its table declares, which is kept beside it."
        )),
        "columns" | "colours" => Some(format!(
            "{cli} board columns <project>
{cli} board columns <project> [<column>...] [--colour <column>=<colour>]...

A board's columns, left to right, and the colour each is drawn in wherever
a card's column is shown as a chip: in a table's Status, a band's head, a
filter and a chart. Given columns, it makes them the board's, in that
order (one that still has cards in it stays). Given `--colour`, it draws
a column in a colour:
one of default, grey, brown, orange, yellow, green, blue, purple, pink
and red; `done=declared` draws it as its board declares again.

The columns that ship are drawn as progress: backlog grey, ready yellow,
doing blue, review purple and done green, as the board's blueprint
declares (`std/board`). A column somebody adds has no colour, and is
drawn in the one its word comes to, until it is given one. A colour
given stands over the one declared, and is kept when the board's
blueprint is applied again; it is the colour of the board's `status`
option the client's menu of an option chooses, and `{cli} table column
<project> board status --colour done=green` the same.

The board's settings file says them, beside its columns (`colours = {{
backlog = \"grey\", done = \"green\" }}`, `{cli} help settings`): applied,
each column is drawn as it says, and one it leaves out as its board
declares. It takes what changing the board's cards (`board:write`) and a
table's columns (`columns`) takes."
        )),
        _ => None,
    }
}
