//! What the command line says of a project's table as a whole: removed
//! into the Trash, and given back whole from there; and of one of its
//! columns, said or changed as the client changes it.

/// Help for this topic, or `None` if it is not it.
pub fn topic(name: &str) -> Option<String> {
    let cli = brand::CLI;
    match name {
        "table" | "tables" => Some(format!(
            "{cli} table remove <project> <table>

A table of a resource group, a library or mockups, removed into the Trash whole:
its rows, the history of each with what was said and attached on it, its
columns and its views. A library's documents, and the folders of mockups
or of a table kept as files, go into the Trash with it, out of the
resource group's folder; where they are the whole of the resource group's
folder they stay as they are. Nothing reads it while it is there, and no
other table is called its name. `{cli} trash` lists it, `{cli} trash restore
<id>` gives it back where it was, and it goes for good once it has been
there as long as the factory keeps what is deleted (`{cli} help trash`).

It takes what making a table takes (`projects:write`), and changing its
rows and its columns (`records:write` and `columns`). It is refused, with what to do first, where something
keeps it: the board, which the resource group's work is given out from; a table
the resource group's settings are kept in (`{cli} settings`); one whose rows the
program itself reads (pipelines' contracts, automations, saved requests);
one a pipeline that is on fills (pause it, or remove it); one whose
blueprint still runs (`{cli} stop` it); and one another of the resource group's
tables names in a column, steers or sits beside.

The client offers the same as Remove… on a table's menu in the side panel,
on a library's in the Pages panel and in a table's settings.

{cli} table column <project> <table> <field>
{cli} table column <project> <table> <field> --label <words> | --file on|off|declared | --show-on on|off | --show-chart <json>|off
{cli} table column <project> <table> <field> --kind <kind> [--of <a,b>] | --of <a,b> | --rename <option> --to <option>
{cli} table column <project> <table> <field> --colour <option>=<colour>... | --colour declared | --blocked-start <word> | --button <json>

One column of a table, said as it is (its name, what it holds, and what
somebody chose of it), or changed one thing at a time, as its menu in the
client changes it:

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
  --blocked-start of a table's dependency, what moving a blocked card to
                  where cards are begun does
  --button        of a button somebody added, what a press does, as JSON;
                  a list of them for several side by side

What it is called, whether it opens a file, whether it shows on what it
names and the order and colours of a choice are how the table is looked at,
for whoever may save a view (`records:write`); what it holds and offers, of
whoever may change the table's columns (`columns`)."
        )),
        _ => None,
    }
}
