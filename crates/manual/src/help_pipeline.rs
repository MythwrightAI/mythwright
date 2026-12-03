//! `help pipeline`: a project's pipelines that fill a table.

pub fn pipeline() -> String {
    let (cli, folder) = (brand::CLI, brand::ID);
    format!(
        "{cli} pipeline list <project>
{cli} pipeline show <project> <name>
{cli} pipeline set <project> <file | ->
{cli} pipeline on <project> <name>
{cli} pipeline pause <project> <name>
{cli} pipeline remove <project> <name>
{cli} pipeline round <run>

A pipeline that fills a table says where its rows come from, and the
factory fills them: a build wrapper, a CI job or a deploy script says what
happened (`{cli} emit build.ran --from build.sh ...`, with a key that may say
it) and the pipeline makes it a row. Its contract is one TOML text:

  name = \"Build times\"
  fills = \"build-times\"          # the table, made if the project has none

  [source]
  kind = \"event\"
  topic = \"build.ran\"            # who may say it is the key's scope

  [sync]
  when = \"each\"                  # as each event comes
  key = \"release\"                # a field a row is known by: said again, the row
                                 # is changed; none, and a row is added each time
  approve = \"shape\"              # shape | every (from a later version)
  deletes = \"trash\"              # trash | keep (from a later version)
  history = true                 # each round keeps its diff
  makes = false                  # optional: only changes rows another pipeline
                                 # made, found by the key; makes none

  [shape]                        # optional: a blueprint of the project's own,
  blueprint = \"insights-shaping\" # handed what came (`data`) and `with`, gives
  with = {{ shapes = \"build\" }}    # back `data` or `none` (why nothing is written)

  [[fields]]                     # one for each field of a row
  from = \"seconds\"               # what came, by name (`a.b` for one inside another)
  to = \"took\"                    # the table's field
  kind = \"text\"                  # text, number, flag, date, list, choice, record, records
  change = \"duration\"            # optional, one of: trim, duration, waited, hours,
                                 # seconds-from-ms, first:<n>, lines, split:<sep>, date:<format>

A choice says what it may be (`of = [\"passed\", \"failed\"]`), and may say the
colour each is drawn in where the pipeline declares its table (`colours = {{
passed = \"green\", failed = \"red\" }}`: default, grey, brown, orange, yellow, green,
blue, purple, pink or red); a record or records the table it names (`of = \"board\"`). A field that the event does not say is
not written, so a later event keeps what an earlier one said. A value that does
not fit its field, or that the table refuses (a choice it does not offer, a
record that is not there), is left out and said with why; the rest of the row
is written, and a round fails only where the row cannot be. A source of another kind than an event, and a time other than each,
are refused for now (\"not yet\"), so a contract written today is read the same
later.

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
`pause` fills nothing while it is paused, and what is said meanwhile is not
filled after; `remove` puts it in the Trash, its table and rows staying.

`list` shows each with its steps, and what each came to in the last day:
1 Source (the event, who said it, what it called itself with `--from` and on
which device), 2 Reads (how many, and the values refused), 3 Shapes (the
contract's version and fields), 4 Writes (rows added, changed and removed, and
the rounds that failed). A round is one run of the pipeline's `std/fill`:
`round <run>` (or `{cli} run <run>`) shows its rows added with their fields,
changed with each field's was and now, and removed.

The Pipelines page of the project shows the same, beside the pipelines that
run, and a table a pipeline fills says first in its Automations: Fed by."
    )
}
